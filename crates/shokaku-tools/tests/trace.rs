use shokaku_core::protocol::encode_frame;
use std::io::Write;
use std::process::{Command, Stdio};

fn run(args: &[&str], input: &[u8]) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_shokaku-trace"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn decodes_known_stream_and_jsonl_frames() {
    let payload = [0x08, 0x07, 0x12, 0x03, b'a', b'b', b'c'];
    let stream = encode_frame(12034, 9, &payload).unwrap();
    let output = run(&["--format", "stream"], &stream);
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("-- 12034#9 CS_12034")
    );
    let output = run(&["--format", "jsonl"], br#"{"dir":"in","peer":"127.0.0.1:1","packet_id":12034,"packet_index":9,"payload_hex":"08071203616263"}"#);
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("in 12034#9 CS_12034")
    );
}

#[test]
fn reports_unknown_ids_and_invalid_inputs() {
    let unknown = encode_frame(1, 2, &[1, 2]).unwrap();
    let output = run(&["--format", "stream"], &unknown);
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("undecoded 2 bytes")
    );
    for (args, input) in [
        (
            &["--format", "jsonl"][..],
            br#"{"dir":"in","peer":"p","packet_id":1,"packet_index":0,"payload_hex":"xz"}"#
                as &[u8],
        ),
        (&["--format", "jsonl"][..], b"{"),
        (&["--format", "stream"][..], &[0, 7, 0][..]),
    ] {
        let output = run(args, input);
        assert!(!output.status.success());
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn dumps_all_player_tables_without_writing_the_database() {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };
    let path = std::env::temp_dir().join(format!(
        "shokaku-dump-{}-{}.redb",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let args = ["dump-redb", path.to_str().unwrap()];
    assert!(!run(&args, &[]).status.success());
    assert!(!path.exists());
    shokaku::player::store::initialize(
        &path,
        &serde_json::json!({
            "chat_room_id":37,
            "inventory":{"current":{"resources":{},"items":{"51":7}}}
        }),
    )
    .unwrap();
    let before = fs::read(&path).unwrap();
    let output = run(&args, &[]);
    assert!(output.status.success());
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap(),
        serde_json::json!({
            "db_meta":{"format":1},"resources_current":{},"items_current":{"51":7},"chat_room_id":{"value":37}
        })
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    fs::remove_file(path).unwrap();
}
