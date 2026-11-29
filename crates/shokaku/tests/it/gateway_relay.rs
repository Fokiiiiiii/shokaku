use crate::support;

use shokaku::protocol::{encode_frame, read_frame};
use shokaku_core::wire::{WireField, WireMessage, WireValue};
use std::{
    io::Write,
    net::{TcpListener, TcpStream},
    process::{Command, Stdio},
    thread,
    time::Duration,
};

#[test]
fn relay_forwards_both_requests_and_rewrites_only_gateway() {
    for (id, response_id, ip, port) in [(10800, 10801, 1, 2), (10996, 10997, 5, 6)] {
        let upstream = TcpListener::bind("127.0.0.1:0").unwrap();
        let upstream_addr = upstream.local_addr().unwrap();
        let payload = vec![8, 70, 18, 1, b'0'];
        let expected = encode_frame(id, 321, &payload).unwrap();
        let expected_upstream = expected.clone();
        let mut fields = vec![
            WireField {
                tag: ip,
                value: WireValue::LengthDelimited(b"official".to_vec()),
            },
            WireField {
                tag: port,
                value: WireValue::Varint(80),
            },
            WireField {
                tag: 20,
                value: WireValue::LengthDelimited(b"unknown".to_vec()),
            },
        ];
        if id == 10800 {
            fields.extend(vec![
                WireField {
                    tag: 3,
                    value: WireValue::LengthDelimited(b"https://cdn.example".to_vec()),
                },
                WireField {
                    tag: 4,
                    value: WireValue::LengthDelimited(b"hash-value".to_vec()),
                },
                WireField {
                    tag: 5,
                    value: WireValue::LengthDelimited(b"proxy.example".to_vec()),
                },
                WireField {
                    tag: 6,
                    value: WireValue::Varint(8080),
                },
                WireField {
                    tag: 7,
                    value: WireValue::Varint(0),
                },
                WireField {
                    tag: 8,
                    value: WireValue::Varint(1),
                },
                WireField {
                    tag: 9,
                    value: WireValue::Varint(2),
                },
            ]);
        } else {
            fields.extend((1..=4).map(|tag| WireField {
                tag,
                value: WireValue::Varint(u64::from(tag)),
            }));
            fields.push(WireField {
                tag: 7,
                value: WireValue::LengthDelimited(b"https://store.example".to_vec()),
            });
        }
        let mut expected_fields = fields.clone();
        expected_fields[0].value = WireValue::LengthDelimited(b"127.0.0.2".to_vec());
        expected_fields[1].value = WireValue::Varint(1234);
        let server = support::ServerThread::spawn(move |stop| {
            let Some(mut stream) = support::accept(&upstream, &stop) else {
                return;
            };
            let frame = read_frame(&mut stream).unwrap().unwrap();
            assert_eq!(
                encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap(),
                expected_upstream
            );
            let body = WireMessage { fields }.encode();
            stream
                .write_all(&encode_frame(response_id, 1, &body).unwrap())
                .unwrap();
        });
        let mut child = crate::support::Server(
            Command::new(env!("CARGO_BIN_EXE_shokaku"))
                .arg("127.0.0.1:0")
                .env("SHOKAKU_GATEWAY_RELAY", upstream_addr.to_string())
                .env("SHOKAKU_GATEWAY_RELAY_ADVERTISE", "127.0.0.2:1234")
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let local = support::listening_address(&mut child.0);
        let mut stream = TcpStream::connect(local).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
        stream.write_all(&expected).unwrap();
        let response = read_frame(&mut stream).unwrap().unwrap();
        assert_eq!(
            (response.packet_id, response.packet_index),
            (response_id, 321)
        );
        let body = WireMessage::parse(&response.payload).unwrap();
        assert_eq!(body.length_delimited(ip), Some(&b"127.0.0.2"[..]));
        assert_eq!(body.varint(port), Some(1234));
        assert_eq!(body.fields, expected_fields);
        server.join().unwrap();
        child.0.kill().unwrap();
        child.0.wait().unwrap();
    }
}

fn snapshot_json() -> &'static str {
    r#"{"cohort":{"region":"JP"},"request":{"packet_id":10800,"state":70,"platform":"0"},"decoded_packet":{"gateway_ip":"snapshot.example","gateway_port":80,"url":"https://snapshot.example","versions":["snapshot-hash"],"is_ts":0,"timestamp":1,"monday_0oclock_timestamp":2},"response_versions":["snapshot-hash"]}"#
}

fn version_json() -> &'static str {
    r#"{"region":"JP","version":[1,2,3,4],"gateway_address":"127.0.0.1:8123","store_urls":{"0":"https://snapshot.example"}}"#
}

#[test]
fn closed_upstream_uses_configured_fallback_or_no_response() {
    let snapshot = crate::support::temp_dir().join(format!(
        "shokaku-relay-snapshot-{}.json",
        std::process::id()
    ));
    std::fs::write(&snapshot, snapshot_json()).unwrap();
    for configured in [false, true] {
        for id in [10800, 10996] {
            let upstream = TcpListener::bind("127.0.0.1:0").unwrap();
            let upstream_addr = upstream.local_addr().unwrap();
            let upstream_server = support::ServerThread::spawn(move |stop| {
                let Some(stream) = support::accept(&upstream, &stop) else {
                    return;
                };
                drop(stream);
            });
            let mut command = Command::new(env!("CARGO_BIN_EXE_shokaku"));
            command
                .arg("127.0.0.1:0")
                .env("SHOKAKU_GATEWAY_RELAY", upstream_addr.to_string())
                .env_remove("SHOKAKU_GATEWAY_SNAPSHOT")
                .env_remove("SHOKAKU_VERSION_CHECK")
                .stdout(Stdio::null())
                .stderr(Stdio::piped());
            if configured {
                command
                    .env("SHOKAKU_GATEWAY_SNAPSHOT", &snapshot)
                    .env("SHOKAKU_VERSION_CHECK", version_json());
            }
            let mut child = crate::support::Server(command.spawn().unwrap());
            let local = support::listening_address(&mut child.0);
            let mut stream = TcpStream::connect(local).unwrap();
            stream
                .set_read_timeout(Some(if configured {
                    Duration::from_secs(30)
                } else {
                    Duration::from_millis(500)
                }))
                .unwrap();
            stream
                .write_all(&encode_frame(id, 44, &[8, 70, 18, 1, b'0']).unwrap())
                .unwrap();
            if configured {
                let response = read_frame(&mut stream).unwrap().unwrap();
                assert_eq!((response.packet_id, response.packet_index), (id + 1, 44));
                let body = WireMessage::parse(&response.payload).unwrap();
                assert_eq!(
                    body.length_delimited(if id == 10800 { 1 } else { 7 }),
                    Some(if id == 10800 {
                        &b"snapshot.example"[..]
                    } else {
                        &b"https://snapshot.example"[..]
                    })
                );
            } else {
                let error = read_frame(&mut stream).unwrap_err();
                assert!(matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ));
            }
            upstream_server.join().unwrap();
            child.0.kill().unwrap();
            child.0.wait().unwrap();
        }
    }
    std::fs::remove_file(snapshot).unwrap();
}

#[test]
fn relay_timeout_allows_snapshot_fallback_or_no_response() {
    use shokaku::{
        bootstrap::{relay::Relay, update_check::Gateway, version_check::VersionCheckSettings},
        login::Region,
        protocol::Frame,
    };
    let snapshot = crate::support::temp_dir()
        .join(format!("shokaku-relay-timeout-{}.json", std::process::id()));
    std::fs::write(&snapshot, snapshot_json()).unwrap();
    let gateway = Gateway::load(&snapshot, Region::Jp).unwrap();
    let version: VersionCheckSettings = serde_json::from_str(version_json()).unwrap();
    for id in [10800, 10996] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let relay = Relay::with_timeouts(
            listener.local_addr().unwrap().to_string(),
            "127.0.0.1:1234".parse().unwrap(),
            Duration::from_millis(200),
            Duration::from_millis(100),
        );
        let server = support::ServerThread::spawn(move |stop| {
            thread::scope(|scope| {
                for _ in 0..2 {
                    let Some(mut stream) = support::accept(&listener, &stop) else {
                        return;
                    };
                    read_frame(&mut stream).unwrap().unwrap();
                    scope.spawn(move || {
                        thread::sleep(Duration::from_millis(300));
                        drop(stream);
                    });
                }
            });
        });
        let frame = Frame {
            marker: 0,
            packet_id: id,
            packet_index: 5,
            payload: vec![8, 70, 18, 1, b'0'],
        };
        for configured in [false, true] {
            let start = std::time::Instant::now();
            let fallback = relay.forward_or_fallback(&frame, || {
                if !configured {
                    return None;
                }
                if id == 10800 {
                    gateway.respond(&frame)
                } else {
                    version
                        .respond(&frame)
                        .and_then(|f| encode_frame(f.packet_id, f.packet_index, &f.payload))
                }
            });
            assert!(start.elapsed() < Duration::from_secs(2));
            assert_eq!(fallback.is_some(), configured);
            if let Some(bytes) = fallback {
                assert_eq!(
                    read_frame(&mut bytes.as_slice())
                        .unwrap()
                        .unwrap()
                        .packet_id,
                    id + 1
                );
            }
        }
        server.join().unwrap();
    }
    std::fs::remove_file(snapshot).unwrap();
}

#[test]
fn invalid_relay_configuration_fails_at_startup() {
    for (address, upstream, reason) in [
        ("127.0.0.1:0", "localhost", "SHOKAKU_GATEWAY_RELAY"),
        ("127.0.0.1:0", "localhost:65536", "SHOKAKU_GATEWAY_RELAY"),
        ("127.0.0.1:0", "", "SHOKAKU_GATEWAY_RELAY"),
        ("0.0.0.0:0", "127.0.0.1:1234", "advertised address"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_shokaku"))
            .arg(address)
            .env("SHOKAKU_GATEWAY_RELAY", upstream)
            .env_remove("SHOKAKU_ADVERTISE")
            .env_remove("SHOKAKU_GATEWAY_RELAY_ADVERTISE")
            .env_remove("SHOKAKU_GATEWAY_SNAPSHOT")
            .env_remove("SHOKAKU_VERSION_CHECK")
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(reason),
            "{:?}",
            output
        );
    }
}
