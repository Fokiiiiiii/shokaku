use argon2::{Argon2, PasswordHasher, password_hash::SaltString};
use prost::Message;
use shokaku::{
    login::snapshot::Snapshot,
    protocol::{encode_frame, read_frame},
};
use std::{
    fs,
    io::Write,
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
    thread,
    time::Duration,
};
#[derive(Message)]
struct Login {
    #[prost(uint32, optional, tag = "1")]
    kind: Option<u32>,
    #[prost(string, optional, tag = "2")]
    name: Option<String>,
    #[prost(string, optional, tag = "3")]
    password: Option<String>,
    #[prost(string, optional, tag = "6")]
    key: Option<String>,
}

#[derive(Message)]
struct LoginReply {
    #[prost(uint32, tag = "1")]
    result: u32,
    #[prost(uint32, tag = "3")]
    id: u32,
    #[prost(string, tag = "4")]
    ticket: String,
}

#[derive(Message)]
struct Join {
    #[prost(uint32, optional, tag = "1")]
    id: Option<u32>,
    #[prost(string, optional, tag = "2")]
    ticket: Option<String>,
    #[prost(string, optional, tag = "3")]
    platform: Option<String>,
    #[prost(uint32, optional, tag = "4")]
    server: Option<u32>,
    #[prost(string, optional, tag = "5")]
    key: Option<String>,
    #[prost(string, optional, tag = "6")]
    device: Option<String>,
}

pub struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub fn send(stream: &mut TcpStream, id: u16, index: u16, payload: &[u8]) {
    stream
        .write_all(&encode_frame(id, index, payload).unwrap())
        .unwrap();
}

const READ_TIMEOUT: Duration = Duration::from_secs(10);
const SILENCE_TIMEOUT: Duration = Duration::from_millis(500);

pub fn no_response(stream: &mut TcpStream, id: u16, payload: &[u8]) {
    stream.set_read_timeout(Some(SILENCE_TIMEOUT)).unwrap();
    send(stream, id, 1, payload);
    assert!(read_frame(stream).is_err());
    stream.set_read_timeout(Some(READ_TIMEOUT)).unwrap();
}

static NEXT: AtomicUsize = AtomicUsize::new(0);

pub fn start(snapshot_path: &Path, snapshot: &Snapshot) -> (Server, PathBuf, TcpStream, TcpStream) {
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path = std::env::temp_dir().join(format!(
        "shokaku-packets-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::write(
        &state_path,
        serde_json::json!({
            "region": "JP",
            "account_id": 190001,
            "commander_id": profile.commander_id,
            "exercise": {
                "score": 0, "rank": 0, "fight_count": 5, "fight_count_reset_time": 0,
                "flash_target_count": 3, "vanguard_ship_id_list": [], "main_ship_id_list": [], "target_list": []
            },
            "guild_membership": "not_joined"
        }).to_string(),
    )
    .unwrap();

    let (server, unauthenticated, authenticated) = launch(snapshot_path, &state_path, None);
    (server, state_path, unauthenticated, authenticated)
}

pub fn launch(
    snapshot_path: &Path,
    state_path: &Path,
    gamedata: Option<&Path>,
) -> (Server, TcpStream, TcpStream) {
    let address = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let salt = SaltString::encode_b64(b"ship-packets-test-salt").unwrap();
    let hash = Argon2::default()
        .hash_password(b"test-account-password", &salt)
        .unwrap()
        .to_string();
    let mut command = Command::new(env!("CARGO_BIN_EXE_shokaku"));
    if let Some(dir) = gamedata {
        command.env("SHOKAKU_GAMEDATA", dir);
    }
    let server = Server(
        command
            .arg(address.to_string())
            .arg("JP")
            .env("SHOKAKU_LOCAL_ACCOUNT", "player")
            .env("SHOKAKU_LOCAL_PASSWORD_HASH", hash)
            .env("SHOKAKU_LOCAL_ACCOUNT_ID", "190001")
            .env("SHOKAKU_LOGIN_SNAPSHOT", snapshot_path)
            .env("SHOKAKU_PLAYER_STATE", state_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let unauthenticated = (0..100)
        .find_map(|_| match TcpStream::connect(address) {
            Ok(stream) => Some(stream),
            Err(_) => {
                thread::sleep(Duration::from_millis(20));
                None
            }
        })
        .unwrap();
    let authenticated = TcpStream::connect(address).unwrap();
    for stream in [&unauthenticated, &authenticated] {
        stream.set_read_timeout(Some(READ_TIMEOUT)).unwrap();
    }
    (server, unauthenticated, authenticated)
}

pub fn login(authenticated: &mut TcpStream) {
    send(
        authenticated,
        10020,
        1,
        &Login {
            kind: Some(2),
            name: Some("player".into()),
            password: Some("test-account-password".into()),
            key: Some(String::new()),
        }
        .encode_to_vec(),
    );
    let reply = LoginReply::decode(
        read_frame(authenticated)
            .unwrap()
            .unwrap()
            .payload
            .as_slice(),
    )
    .unwrap();
    assert_eq!((reply.result, reply.id), (0, 190001));
    send(
        authenticated,
        10022,
        2,
        &Join {
            id: Some(reply.id),
            ticket: Some(reply.ticket),
            platform: Some("0".into()),
            server: Some(1),
            key: Some(String::new()),
            device: Some("test".into()),
        }
        .encode_to_vec(),
    );
    assert_eq!(read_frame(authenticated).unwrap().unwrap().packet_id, 10023);
}

#[allow(dead_code)]
pub fn rewrite_fixture(level: u32, items: u32, proposed: bool) -> Option<PathBuf> {
    use shokaku::proto::{
        Idtimeinfo, Iteminfo, Sc11003, Sc12201, Sc15001, Sc17001, ShipStatisticsInfo,
    };
    let path = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE")?;
    let bytes = fs::read(path).unwrap();
    let mut input = bytes.as_slice();
    let mut output = Vec::new();
    while let Some(mut frame) = read_frame(&mut input).unwrap() {
        frame.payload = match frame.packet_id {
            11003 => {
                let mut message = Sc11003::decode(frame.payload.as_slice()).unwrap();
                message.level = level;
                message.encode_to_vec()
            }
            12001 | 12010 => {
                use shokaku_core::wire::{WireMessage, WireValue};
                let mut message = WireMessage::parse(&frame.payload).unwrap();
                for field in &mut message.fields {
                    if let (1, WireValue::LengthDelimited(bytes)) = (field.tag, &mut field.value) {
                        let mut ship = WireMessage::parse(bytes).unwrap();
                        ship.set_varint(2, 1001);
                        ship.set_varint(16, u64::from(proposed));
                        ship.set_varint(18, 0);
                        *bytes = ship.encode();
                    }
                }
                message.encode()
            }
            12201 => {
                let mut message = Sc12201::decode(frame.payload.as_slice()).unwrap();
                message.skin_list.extend([
                    Idtimeinfo { id: 2001, time: 0 },
                    Idtimeinfo { id: 2002, time: 0 },
                ]);
                message.encode_to_vec()
            }
            17001 => {
                let mut message = Sc17001::decode(frame.payload.as_slice()).unwrap();
                message.ship_info_list.push(ShipStatisticsInfo {
                    id: 987654,
                    star: 0,
                    heart_flag: 0,
                    heart_count: 0,
                    marry_flag: 0,
                    intimacy_max: 0,
                    lv_max: 0,
                });
                message.encode_to_vec()
            }
            15001 => {
                let mut message = Sc15001::decode(frame.payload.as_slice()).unwrap();
                message.item_list.retain(|item| item.id != 15009);
                if items > 0 {
                    message.item_list.push(Iteminfo {
                        id: 15009,
                        count: items,
                    });
                }
                message.encode_to_vec()
            }
            _ => frame.payload,
        };
        output.extend(encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap());
    }
    let path = std::env::temp_dir().join(format!(
        "shokaku-fixture-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::write(&path, output).unwrap();
    Some(path)
}

#[allow(dead_code)]
pub fn gamedata_dir() -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "shokaku-data-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&path).unwrap();
    for (file, contents) in [
        ("gameset.json", "{}"),
        ("ship_data_statistics.json", "{}"),
        ("item_data_statistics.json", "{}"),
        ("ship_data_template.json", r#"{"1001":{"group_type":10}}"#),
        (
            "ship_skin_template.json",
            r#"{"2001":{"name":"Skin","ship_group":10},"2002":{"name":"Other","ship_group":11},"2003":{"name":"Unowned","ship_group":10}}"#,
        ),
    ] {
        fs::write(path.join(file), contents).unwrap();
    }
    path
}
