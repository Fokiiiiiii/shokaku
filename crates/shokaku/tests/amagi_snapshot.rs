#[path = "support/mod.rs"]
mod support;

use prost::Message;

use shokaku::{
    login::{Region, snapshot::Snapshot},
    protocol::read_frame,
};
use std::{
    collections::HashMap,
    fs,
    io::Write,
    net::TcpStream,
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::Duration,
};

fn send(stream: &mut TcpStream, id: u16, index: u16, payload: &[u8]) {
    stream
        .write_all(&shokaku::protocol::encode_frame(id, index, payload).unwrap())
        .unwrap();
}

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn amagi_session_replay() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_AMAGI_SNAPSHOT") else {
        eprintln!("skipped: SHOKAKU_TEST_AMAGI_SNAPSHOT is not set");
        return;
    };
    let path = PathBuf::from(path);
    let data = std::env::var_os("SHOKAKU_TEST_AMAGI_GAMEDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/amagi-data/repo/JP"));
    let log = std::env::var_os("SHOKAKU_TEST_AMAGI_SESSION")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/out/amagi-session-frames.log"));
    let entries: Vec<serde_json::Value> = fs::read_to_string(log)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let recorded = |id: u64| -> Vec<u8> {
        let hex = entries
            .iter()
            .find(|v| v["dir"] == "in" && v["packet_id"] == id)
            .unwrap()["payload_hex"]
            .as_str()
            .unwrap();
        hex.as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
            .collect()
    };
    let login = shokaku::proto::Cs10020::decode(recorded(10020).as_slice()).unwrap();
    let mut join = shokaku::proto::Cs10022::decode(recorded(10022).as_slice()).unwrap();
    let account_id = join.account_id;
    let sdk_account = format!(
        "{}:{}:{}",
        login.arg1,
        login.arg2.as_ref().unwrap(),
        account_id
    );
    let snapshot = Snapshot::load(&path, Region::Jp, account_id).unwrap();
    let profile = snapshot.authenticated_profile(account_id).unwrap();
    let state =
        std::env::temp_dir().join(format!("shokaku-amagi-replay-{}.json", std::process::id()));
    fs::write(&state, serde_json::json!({"region":"JP", "account_id":account_id, "commander_id":profile.commander_id, "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]}, "guild_membership":"not_joined"}).to_string()).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_shokaku"))
        .arg("127.0.0.1:0")
        .arg("JP")
        .env("SHOKAKU_SDK_ACCOUNT", sdk_account)
        .env("SHOKAKU_LOGIN_SNAPSHOT", &path)
        .env("SHOKAKU_PLAYER_STATE", &state)
        .env("SHOKAKU_GAMEDATA", &data)
        .env("SHOKAKU_ADVERTISE", "127.0.0.1:18080")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let address = support::listening_address(&mut child);
    let _server = Server(child);
    let mut stream = TcpStream::connect(address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    send(&mut stream, 10020, 0, &recorded(10020));
    let reply = shokaku::proto::Sc10021::decode(
        read_frame(&mut stream).unwrap().unwrap().payload.as_slice(),
    )
    .unwrap();
    assert_eq!(reply.result, 0);
    join.server_ticket = reply.server_ticket;
    send(&mut stream, 10022, 0, &join.encode_to_vec());
    assert_eq!(read_frame(&mut stream).unwrap().unwrap().packet_id, 10023);
    send(&mut stream, 11001, 1, &recorded(11001));
    loop {
        if read_frame(&mut stream).unwrap().unwrap().packet_id == 11002 {
            break;
        }
    }
    let responses: HashMap<u64, u64> = entries
        .iter()
        .filter(|v| v["dir"] == "out" && v["packet_index"].as_u64().unwrap_or(0) > 1)
        .map(|v| {
            (
                v["packet_index"].as_u64().unwrap(),
                v["packet_id"].as_u64().unwrap(),
            )
        })
        .collect();
    let proto = include_str!("../../shokaku-core/src/proto/mod.rs");
    let mut failures = Vec::new();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    for entry in entries.iter().filter(|v| v["dir"] == "in") {
        let id = entry["packet_id"].as_u64().unwrap() as u16;
        let index = entry["packet_index"].as_u64().unwrap() as u16;
        if matches!(id, 10800 | 10018 | 10020 | 10022 | 11001) {
            continue;
        }
        let hex = entry["payload_hex"].as_str().unwrap();
        let payload: Vec<u8> = hex
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
            .collect();
        send(&mut stream, id, index, &payload);
        let Some(&expected) = responses.get(&u64::from(index)).filter(|_| index != 0) else {
            continue;
        };
        let response = loop {
            match read_frame(&mut stream) {
                Ok(Some(frame))
                    if frame.packet_index == index && u64::from(frame.packet_id) == expected =>
                {
                    break Some(frame);
                }
                Ok(Some(_)) => continue,
                _ => break None,
            }
        };
        if let Some(frame) = response {
            if expected == 11723 {
                let reply = shokaku::proto::Sc11723::decode(frame.payload.as_slice()).unwrap();
                for result in reply.result_list {
                    eprintln!("{id} -> {expected}: result={result}");
                    if result != 0 {
                        failures.push(format!("{id} -> {expected}: result={result}"));
                    }
                }
            }
            let declaration = format!("pub struct Sc{expected} {{\n");
            let has_result = proto
                .split_once(&declaration)
                .and_then(|(_, body)| body.split_once("\n}"))
                .is_some_and(|(body, _)| {
                    body.lines().collect::<Vec<_>>().windows(2).any(|lines| {
                        lines[0].contains("tag = \"1\"")
                            && lines[1].trim_start().starts_with("pub result:")
                    })
                });
            if has_result {
                let result = shokaku_core::wire::WireMessage::parse(&frame.payload)
                    .and_then(|m| m.varint(1))
                    .unwrap_or(0);
                eprintln!("{id} -> {expected}: result={result}");
                if result != 0 {
                    failures.push(format!("{id} -> {expected}: result={result}"));
                }
            }
        } else {
            failures.push(format!("{id} -> {expected}: no response"));
        }
    }
    let _ = fs::remove_file(&state);
    let _ = fs::remove_file(state.with_extension("json.lock"));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
