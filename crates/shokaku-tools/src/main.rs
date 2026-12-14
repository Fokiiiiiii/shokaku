#![forbid(unsafe_code)]

use serde::Deserialize;
use shokaku_core::{proto, protocol::read_frame};
use std::env;
use std::fs::File;
use std::io::{self, Cursor, Read, Write};
use std::process::ExitCode;

#[derive(Deserialize)]
struct JsonFrame {
    dir: String,
    peer: String,
    packet_id: u16,
    packet_index: u16,
    payload_hex: String,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1).peekable();
    if args.peek().is_some_and(|arg| arg == "dump-redb") {
        args.next();
        let path = args.next().ok_or("usage: shokaku-trace dump-redb FILE")?;
        if args.next().is_some() {
            return Err("usage: shokaku-trace dump-redb FILE".into());
        }
        let tables = shokaku::player::database::dump_file(std::path::Path::new(&path))?;
        serde_json::to_writer_pretty(io::stdout().lock(), &tables)?;
        println!();
        return Ok(());
    }
    let mut format = "jsonl".to_owned();
    let mut file = None;
    while let Some(arg) = args.next() {
        if arg == "--format" {
            format = args.next().ok_or("missing format")?;
        } else if arg.starts_with('-') {
            return Err(format!("unknown option: {arg}").into());
        } else if file.replace(arg).is_some() {
            return Err("only one input file is allowed".into());
        }
    }
    if format != "jsonl" && format != "stream" {
        return Err(format!("unknown format: {format}").into());
    }
    let mut input = Vec::new();
    match file {
        Some(path) => File::open(path)?.read_to_end(&mut input)?,
        None => io::stdin().read_to_end(&mut input)?,
    };
    if format == "stream" {
        decode_stream(&input)
    } else {
        decode_jsonl(&input)
    }
}

fn emit(dir: &str, id: u16, index: u16, payload: &[u8]) {
    let decoded = proto::describe(id).and_then(|descriptor| {
        (descriptor.decode)(payload).map(|message| format!("{} {message}", descriptor.name))
    });
    match decoded {
        Some(message) => println!("{dir} {id}#{index} {message}"),
        None => println!("{dir} {id}#{index} undecoded {} bytes", payload.len()),
    }
}

fn decode_stream(input: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let mut cursor = Cursor::new(input);
    loop {
        let position = cursor.position() as usize;
        if position == input.len() {
            break;
        }
        match read_frame(&mut cursor) {
            Ok(Some(frame)) => emit("--", frame.packet_id, frame.packet_index, &frame.payload),
            Ok(None) => return Err(format!("byte position {position}: truncated frame").into()),
            Err(error) => return Err(format!("byte position {position}: {error}").into()),
        }
    }
    Ok(())
}

fn decode_jsonl(input: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let text = std::str::from_utf8(input)
        .map_err(|error| format!("byte position {}: invalid UTF-8", error.valid_up_to()))?;
    for (index, line) in text.lines().enumerate() {
        if line.is_empty() {
            continue;
        }
        let line_number = index + 1;
        let frame: JsonFrame =
            serde_json::from_str(line).map_err(|error| format!("line {line_number}: {error}"))?;
        if frame.dir != "in" && frame.dir != "out" {
            return Err(format!("line {line_number}: invalid dir").into());
        }
        let _ = frame.peer;
        let payload = decode_hex(&frame.payload_hex)
            .map_err(|error| format!("line {line_number}: {error}"))?;
        emit(&frame.dir, frame.packet_id, frame.packet_index, &payload);
    }
    Ok(())
}

fn decode_hex(value: &str) -> Result<Vec<u8>, String> {
    if value.len() & 1 == 1 {
        return Err("invalid hex: odd number of digits".to_owned());
    }
    value
        .as_bytes()
        .chunks(2)
        .map(|pair| {
            let digit = |byte: u8| match byte {
                b'0'..=b'9' => Some(byte - b'0'),
                b'a'..=b'f' => Some(byte - b'a' + 10),
                b'A'..=b'F' => Some(byte - b'A' + 10),
                _ => None,
            };
            match (digit(pair[0]), digit(pair[1])) {
                (Some(high), Some(low)) => Ok((high << 4) | low),
                _ => Err("invalid hex digit".to_owned()),
            }
        })
        .collect()
}
