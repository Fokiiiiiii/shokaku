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
