#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use shokaku_core::{
    proto,
    protocol::{self, Frame},
    wire::{WireField, WireMessage, WireValue},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    error::Error,
    fs,
    io::{self, Write},
    net::TcpStream,
    path::Path,
    time::Duration,
};

const SOURCE: &str = include_str!("../../shokaku-core/src/proto/mod.rs");
const WAIT: Duration = Duration::from_millis(250);

#[derive(Clone, Debug)]
struct Field {
    name: String,
    tag: u32,
    kind: String,
    required: bool,
    nested: Option<String>,
}
type Schema = BTreeMap<String, Vec<Field>>;

fn schema() -> Schema {
    let mut result = Schema::new();
    let mut name = String::new();
    let mut attr = String::new();
    for line in SOURCE.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("pub struct ") {
            name = rest.split_whitespace().next().unwrap_or("").to_string();
            result.entry(name.clone()).or_default();
        } else if line.starts_with("#[prost(") {
            attr = line.to_string();
        } else if let Some(rest) = line.strip_prefix("pub ") {
            if !attr.is_empty() && !name.is_empty() {
                if let Some((field_name, ty)) = rest.split_once(": ") {
                    let kind = attr
                        .trim_start_matches("#[prost(")
                        .split(',')
                        .next()
                        .unwrap_or("")
                        .to_string();
                    let tag = attr
                        .split("tag = \"")
                        .nth(1)
                        .and_then(|s| s.split('"').next())
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(0);
                    let typ = ty.trim_end_matches(',').trim();
                    let typ = typ
                        .strip_prefix("Option<")
                        .or_else(|| typ.strip_prefix("Vec<"))
                        .and_then(|s| s.strip_suffix('>'))
                        .unwrap_or(typ);
                    result.entry(name.clone()).or_default().push(Field {
                        name: field_name.to_string(),
                        tag,
                        kind: kind.clone(),
                        required: attr.contains(", required,"),
                        nested: (kind == "message").then(|| typ.to_string()),
                    });
                }
                attr.clear();
            }
        } else if line == "}" {
            name.clear();
            attr.clear();
        }
    }
    result
}

fn packet_name(id: u16) -> Option<String> {
    proto::describe(id).map(|d| d.name.replace('_', "").to_ascii_lowercase())
}
fn struct_name(id: u16) -> Option<String> {
    let name = proto::describe(id)?.name;
    let (direction, number) = name.split_once('_')?;
    Some(format!(
        "{}{}",
        if direction == "CS" { "Cs" } else { "Sc" },
        number
    ))
}
fn request_ids() -> Vec<u16> {
    (0..=u16::MAX)
        .filter(|id| proto::describe(*id).is_some_and(|d| d.name.starts_with("CS_")))
        .collect()
}
fn build_message(
    schema: &Schema,
    name: &str,
    values: &Value,
    depth: usize,
) -> Result<Vec<u8>, String> {
    if depth > 32 {
        return Err(format!("recursive message {name}"));
    }
    let fields = schema
        .get(name)
        .ok_or_else(|| format!("unknown message {name}"))?;
    let object = values.as_object().ok_or("fields must be an object")?;
    for key in object.keys() {
        if !fields
            .iter()
            .any(|f| &f.name == key || f.tag.to_string() == *key)
        {
            return Err(format!("unknown field {name}.{key}"));
        }
    }
    let mut output = Vec::new();
    let empty = json!({});
    for field in fields {
        let value = object
            .get(&field.name)
            .or_else(|| object.get(&field.tag.to_string()));
        if value.is_none() && !field.required {
            continue;
        }
        let default = Value::Null;
        let value = value.unwrap_or(&default);
        let values: Vec<&Value> = match value {
            Value::Array(a) => a.iter().collect(),
            _ => vec![value],
        };
        for value in values {
            let wire = match field.kind.as_str() {
                "message" => WireValue::LengthDelimited(build_message(
                    schema,
                    field.nested.as_deref().unwrap_or(""),
                    if value.is_null() { &empty } else { value },
                    depth + 1,
                )?),
                "string" => WireValue::LengthDelimited(if value.is_null() {
                    Vec::new()
                } else {
                    value.as_str().ok_or("expected string")?.as_bytes().to_vec()
                }),
                "bytes" => {
                    WireValue::LengthDelimited(value.as_str().unwrap_or("").as_bytes().to_vec())
                }
                "fixed32" | "sfixed32" | "float" => {
                    WireValue::Fixed32((value.as_u64().unwrap_or(0) as u32).to_le_bytes())
                }
                "fixed64" | "sfixed64" | "double" => {
                    WireValue::Fixed64(value.as_u64().unwrap_or(0).to_le_bytes())
                }
                _ => WireValue::Varint(if value.is_null() {
                    0
                } else if let Some(b) = value.as_bool() {
                    u64::from(b)
                } else {
                    value
                        .as_u64()
                        .or_else(|| value.as_i64().map(|n| n as u64))
                        .ok_or("expected integer")?
                }),
            };
            output.push(WireField {
                tag: field.tag,
                value: wire,
            });
        }
    }
    Ok(WireMessage { fields: output }.encode())
}

#[derive(Deserialize)]
struct Scenario {
    packet_id: u16,
    #[serde(default = "empty_object")]
    fields: Value,
}
fn empty_object() -> Value {
    json!({})
}
#[derive(Serialize, Clone)]
struct Record {
    marker: u8,
    packet_id: u16,
    packet_index: u16,
    payload_hex: String,
    fields: Value,
    result: Option<u64>,
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn record(frame: Frame, schemas: &Schema) -> Record {
    let message = WireMessage::parse(&frame.payload);
    let fields = message
        .as_ref()
        .map(|m| wire_json(m, schemas, struct_name(frame.packet_id).as_deref(), 0))
        .unwrap_or_else(|| json!({"invalid_hex": hex(&frame.payload)}));
    let result_tag = struct_name(frame.packet_id)
        .and_then(|n| schemas.get(&n))
        .and_then(|f| f.iter().find(|f| f.name == "result"))
        .map(|f| f.tag);
    let result = result_tag.and_then(|t| message.as_ref()?.varint(t));
    Record {
        marker: frame.marker,
        packet_id: frame.packet_id,
        packet_index: frame.packet_index,
        payload_hex: hex(&frame.payload),
        fields,
        result,
    }
}
fn wire_json(m: &WireMessage, schemas: &Schema, name: Option<&str>, depth: usize) -> Value {
    let mut map = serde_json::Map::new();
    for f in &m.fields {
        let meta = name
            .and_then(|n| schemas.get(n))
            .and_then(|s| s.iter().find(|x| x.tag == f.tag));
        let (kind, value) = match &f.value {
            WireValue::Varint(n) => ("varint", json!(n)),
            WireValue::Fixed32(n) => ("fixed32", json!(hex(n))),
            WireValue::Fixed64(n) => ("fixed64", json!(hex(n))),
            WireValue::LengthDelimited(b)
                if depth < 32 && meta.is_some_and(|x| x.kind == "message") =>
            {
                (
                    "message",
                    WireMessage::parse(b)
                        .map(|m| {
                            wire_json(
                                &m,
                                schemas,
                                meta.and_then(|x| x.nested.as_deref()),
                                depth + 1,
                            )
                        })
                        .unwrap_or_else(|| json!({"invalid_hex":hex(b)})),
                )
            }
            WireValue::LengthDelimited(b) => ("bytes", json!(hex(b))),
        };
        let key = format!("{}:{}", f.tag, kind);
        map.entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(value);
    }
    Value::Object(map)
}
fn shape(v: &Value) -> Value {
    match v {
        Value::Object(m) => Value::Object(m.iter().map(|(k, v)| (k.clone(), shape(v))).collect()),
        Value::Array(a) => Value::Array(a.iter().map(shape).collect()),
        _ => Value::Null,
    }
}
#[derive(Serialize)]
struct Comparison {
    packet_id: u16,
    request_index: u16,
    request_payload_hex: String,
    missing_response: bool,
    result_diff: bool,
    structure_diff: bool,
    push_diff: bool,
    value_diff: bool,
    a: Exchange,
    b: Exchange,
}
#[derive(Serialize, Default)]
struct Exchange {
    response: Option<Record>,
    pushes: Vec<Record>,
}
fn compare(id: u16, index: u16, payload: &[u8], a: Exchange, b: Exchange) -> Comparison {
    let missing_response = a.response.is_some() != b.response.is_some();
    let (result_diff, structure_diff, value_diff) = match (&a.response, &b.response) {
        (Some(a), Some(b)) => (
            a.result != b.result,
            a.packet_id != b.packet_id || shape(&a.fields) != shape(&b.fields),
            a.fields != b.fields,
        ),
        _ => (false, false, false),
    };
    let push_diff = a.pushes.iter().map(|p| p.packet_id).collect::<Vec<_>>()
        != b.pushes.iter().map(|p| p.packet_id).collect::<Vec<_>>();
    Comparison {
        packet_id: id,
        request_index: index,
        request_payload_hex: hex(payload),
        missing_response,
        result_diff,
        structure_diff,
        push_diff,
        value_diff,
        a,
        b,
    }
}
fn send(stream: &mut TcpStream, id: u16, index: u16, payload: &[u8]) -> io::Result<()> {
    stream.write_all(
        &protocol::encode_frame(id, index, payload)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "frame too large"))?,
    )
}
fn read_until(stream: &mut TcpStream, id: u16) -> Result<Frame, Box<dyn Error>> {
    loop {
        let frame = protocol::read_frame(stream)?.ok_or("connection closed")?;
        if frame.packet_id == id {
            return Ok(frame);
        }
    }
}
fn login(addr: &str, login: &str, schemas: &Schema) -> Result<TcpStream, Box<dyn Error>> {
    let mut parts = login.splitn(3, ':');
    let mode = parts.next().ok_or("missing login mode")?;
    let first = parts.next().ok_or("missing login identity")?;
    let second = parts.next().ok_or("missing login secret or uid")?;
    let fields = match mode {
        "sdk" => {
            json!({"login_type":1,"arg1":first,"arg2":second,"arg3":"test-token","arg4":"0","check_key":"9e43e85be71808575ebf1212a87a88a1","device":11})
        }
        "local" => json!({"login_type":2,"arg1":first,"arg2":second,"check_key":""}),
        _ => return Err("login must be sdk:<channel>:<uid> or local:<name>:<password>".into()),
    };
    let mut stream = TcpStream::connect(addr)?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    send(
        &mut stream,
        10020,
        1,
        &build_message(schemas, "Cs10020", &fields, 0)?,
    )?;
    let response = read_until(&mut stream, 10021)?;
    let m = WireMessage::parse(&response.payload).ok_or("invalid login reply")?;
    if m.varint(1) != Some(0) {
        return Err(format!("login failed: {:?}", m.varint(1)).into());
    }
    let id = m.varint(3).ok_or("missing account id")?;
    let ticket = std::str::from_utf8(m.length_delimited(4).ok_or("missing ticket")?)?;
    let join = json!({"account_id":id,"server_ticket":ticket,"platform":"0","serverid":1,"check_key":"","device_id":"shokaku-diff"});
    send(
        &mut stream,
        10022,
        2,
        &build_message(schemas, "Cs10022", &join, 0)?,
    )?;
    let joined = read_until(&mut stream, 10023)?;
    if WireMessage::parse(&joined.payload).and_then(|m| m.varint(1)) != Some(0) {
        return Err("join failed".into());
    }
    send(&mut stream, 11001, 3, &[8, 1])?;
    read_until(&mut stream, 11002)?;
    stream.set_read_timeout(Some(WAIT))?;
    Ok(stream)
}
fn exchange(
    stream: &mut TcpStream,
    id: u16,
    index: u16,
    payload: &[u8],
    schemas: &Schema,
) -> Result<Exchange, Box<dyn Error>> {
    send(stream, id, index, payload)?;
    let mut result = Exchange::default();
    loop {
        match protocol::read_frame(stream) {
            Ok(Some(frame)) => {
                if frame.packet_index == index && result.response.is_none() {
                    result.response = Some(record(frame, schemas));
                } else {
                    result.pushes.push(record(frame, schemas));
                }
            }
            Ok(None) => break,
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) =>
            {
                break;
            }
            Err(e) => return Err(e.into()),
        }
    }
    Ok(result)
}
fn report(path: &Path, rows: &[Comparison], show_values: bool) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(path)?;
    fs::write(
        path.join("shokaku-diff-report.json"),
        serde_json::to_vec_pretty(rows)?,
    )?;
    let mut md = String::from(
        "| Packet | Missing response | Result | Structure | Pushes | Values |\n|---|---|---|---|---|---|\n",
    );
    for r in rows {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            r.packet_id,
            r.missing_response,
            r.result_diff,
            r.structure_diff,
            r.push_diff,
            if show_values {
                r.value_diff.to_string()
            } else {
                "ignored".into()
            }
        ));
    }
    fs::write(path.join("shokaku-diff-report.md"), md)?;
    Ok(())
}
fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let mut opts = BTreeMap::new();
    let mut show_values = false;
    while let Some(arg) = args.next() {
        if arg == "--show-values" {
            show_values = true;
        } else if ["--a", "--b", "--login", "--packets", "--scenario", "--out"]
            .contains(&arg.as_str())
        {
            opts.insert(arg, args.next().ok_or("missing option value")?);
        } else {
            return Err(format!("unknown option {arg}").into());
        }
    }
    let required = |key: &str| {
        opts.get(key)
            .map(String::as_str)
            .ok_or_else(|| format!("missing {key}"))
    };
    let schemas = schema();
    let scenarios: Vec<Scenario> = if let Some(path) = opts.get("--scenario") {
        serde_json::from_slice(&fs::read(path)?)?
    } else {
        Vec::new()
    };
    let overrides: BTreeMap<u16, Value> = scenarios
        .into_iter()
        .map(|s| (s.packet_id, s.fields))
        .collect();
    let ids: Vec<u16> = if let Some(ids) = opts.get("--packets") {
        ids.split(',').map(str::parse).collect::<Result<_, _>>()?
    } else {
        request_ids()
    };
    let mut seen = BTreeSet::new();
    for id in &ids {
        if !seen.insert(*id) || packet_name(*id).is_none_or(|n| !n.starts_with("cs")) {
            return Err(format!("invalid or duplicate request {id}").into());
        }
    }
    let mut a = login(required("--a")?, required("--login")?, &schemas)?;
    let mut b = login(required("--b")?, required("--login")?, &schemas)?;
    let mut rows = Vec::new();
    for (i, id) in ids.iter().enumerate() {
        let fields = overrides.get(id).cloned().unwrap_or_else(empty_object);
        let payload = build_message(
            &schemas,
            &struct_name(*id).ok_or("missing descriptor")?,
            &fields,
            0,
        )?;
        let index = u16::try_from(i + 4)?;
        let left = exchange(&mut a, *id, index, &payload, &schemas)?;
        let right = exchange(&mut b, *id, index, &payload, &schemas)?;
        rows.push(compare(*id, index, &payload, left, right));
    }
    report(Path::new(required("--out")?), &rows, show_values)?;
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{net::TcpListener, thread};

    #[test]
    fn minimal_requests_have_required_fields() {
        let s = schema();
        for id in request_ids() {
            let name = struct_name(id).unwrap();
            let bytes = build_message(&s, &name, &json!({}), 0).unwrap();
            let fields = s.get(&name).unwrap();
            assert!(
                shokaku_core::wire::has_fields(
                    &bytes,
                    &fields
                        .iter()
                        .filter(|f| f.required)
                        .map(|f| f.tag)
                        .collect::<Vec<_>>()
                ),
                "{id}"
            );
            assert!(
                (proto::describe(id).unwrap().decode)(&bytes).is_some(),
                "{id}"
            );
        }
    }

    fn stub(alternate: bool) -> (String, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let thread = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            for step in 0..7 {
                let request = protocol::read_frame(&mut stream).unwrap().unwrap();
                match step {
                    0 => send(
                        &mut stream,
                        10021,
                        request.packet_index,
                        &[8, 0, 24, 1, 34, 1, 116],
                    )
                    .unwrap(),
                    1 => send(
                        &mut stream,
                        10023,
                        request.packet_index,
                        &[8, 0, 16, 1, 26, 1, 116],
                    )
                    .unwrap(),
                    2 => send(&mut stream, 11002, request.packet_index, &[]).unwrap(),
                    3 if alternate => {}
                    3 => send(&mut stream, 12023, request.packet_index, &[8, 0]).unwrap(),
                    4 => send(
                        &mut stream,
                        12023,
                        request.packet_index,
                        &[8, u8::from(alternate)],
                    )
                    .unwrap(),
                    5 => send(
                        &mut stream,
                        12023,
                        request.packet_index,
                        if alternate { &[8, 0, 16, 1] } else { &[8, 0] },
                    )
                    .unwrap(),
                    6 => {
                        send(&mut stream, 12023, request.packet_index, &[8, 0]).unwrap();
                        if alternate {
                            send(&mut stream, 12001, 0, &[]).unwrap();
                        }
                    }
                    _ => unreachable!(),
                }
            }
        });
        (address, thread)
    }

    #[test]
    fn tcp_stubs_classify_and_write_reports() {
        let (a, ta) = stub(false);
        let (b, tb) = stub(true);
        let schemas = schema();
        let mut a = login(&a, "sdk:yostarjp:123", &schemas).unwrap();
        let mut b = login(&b, "sdk:yostarjp:123", &schemas).unwrap();
        let rows: Vec<_> = (4..8)
            .map(|index| {
                compare(
                    12022,
                    index,
                    &[],
                    exchange(&mut a, 12022, index, &[], &schemas).unwrap(),
                    exchange(&mut b, 12022, index, &[], &schemas).unwrap(),
                )
            })
            .collect();
        assert!(rows[0].missing_response);
        assert!(rows[1].result_diff);
        assert!(rows[2].structure_diff);
        assert!(rows[3].push_diff);
        let path = std::env::temp_dir().join(format!("shokaku-diff-test-{}", std::process::id()));
        report(&path, &rows, true).unwrap();
        let json: Value =
            serde_json::from_slice(&fs::read(path.join("shokaku-diff-report.json")).unwrap())
                .unwrap();
        assert_eq!(json.as_array().unwrap().len(), 4);
        assert!(
            fs::read_to_string(path.join("shokaku-diff-report.md"))
                .unwrap()
                .contains("| 12022 | true")
        );
        fs::remove_dir_all(path).unwrap();
        ta.join().unwrap();
        tb.join().unwrap();
    }
}
