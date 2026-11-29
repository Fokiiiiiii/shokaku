use argon2::{Argon2, PasswordHasher, password_hash::SaltString};
use shokaku::protocol::encode_frame;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::process::{Command, Stdio};
use std::time::Duration;

#[test]
fn binary_serves_two_ephemeral_listeners() {
    let mut child = crate::support::Server(
        Command::new(env!("CARGO_BIN_EXE_shokaku"))
            .arg("127.0.0.1:0,127.0.0.1:0")
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let stderr = child.0.stderr.take().unwrap();
    let mut lines = BufReader::new(stderr).lines();
    let addresses = (0..2)
        .map(|_| {
            let line = lines.next().unwrap().unwrap();
            line.strip_prefix("listening on ")
                .unwrap_or_else(|| panic!("unexpected startup line: {line:?}"))
                .parse::<SocketAddr>()
                .unwrap()
        })
        .collect::<Vec<_>>();
    let mut clients = addresses
        .iter()
        .map(|address| {
            let mut client = connect_retry(*address);
            let request = encode_frame(10_100, 41, &[]).unwrap();
            client.write_all(&request).unwrap();
            let mut response = [0; 9];
            client
                .read_exact(&mut response)
                .unwrap_or_else(|error| panic!("heartbeat response from {address}: {error}"));
            assert_eq!(
                response.as_slice(),
                encode_frame(10_101, 41, &[0x08, 0]).unwrap()
            );
            client
        })
        .collect::<Vec<_>>();
    child.0.kill().unwrap();
    let _ = child.0.wait();
    for client in &mut clients {
        client
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut byte = [0];
        let _ = client.read(&mut byte);
    }
}

#[test]
fn binary_rejects_local_account_with_non_loopback_listener() {
    let salt = SaltString::encode_b64(b"shokaku-test-salt").unwrap();
    let hash = Argon2::default()
        .hash_password(b"test-account-password", &salt)
        .unwrap()
        .to_string();
    let output = Command::new(env!("CARGO_BIN_EXE_shokaku"))
        .arg("0.0.0.0:0,127.0.0.1:0")
        .env("SHOKAKU_LOCAL_ACCOUNT", "player")
        .env("SHOKAKU_LOCAL_PASSWORD_HASH", hash)
        .env("SHOKAKU_LOCAL_ACCOUNT_ID", "190001")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("local authentication requires a loopback listener")
    );
}

fn connect_retry(address: SocketAddr) -> TcpStream {
    for _ in 0..100 {
        if let Ok(stream) = TcpStream::connect(address) {
            stream
                .set_read_timeout(Some(Duration::from_secs(10)))
                .unwrap();
            return stream;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("server did not accept connections at {address}");
}

#[test]
fn wildcard_listener_requires_advertised_address() {
    let output = Command::new(env!("CARGO_BIN_EXE_shokaku"))
        .arg("0.0.0.0:0")
        .env_remove("SHOKAKU_ADVERTISE")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("advertised address is required"));
}

#[test]
fn configured_advertised_address_is_reported() {
    let mut child = crate::support::Server(
        Command::new(env!("CARGO_BIN_EXE_shokaku"))
            .arg("0.0.0.0:0")
            .env("SHOKAKU_ADVERTISE", "127.0.0.1:18100")
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut lines = BufReader::new(child.0.stderr.take().unwrap()).lines();
    assert!(lines.next().unwrap().unwrap().starts_with("listening on "));
    assert!(
        lines
            .next()
            .unwrap()
            .unwrap()
            .contains("advertise=127.0.0.1:18100")
    );
    child.0.kill().unwrap();
    child.0.wait().unwrap();
}
