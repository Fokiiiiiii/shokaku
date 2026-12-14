use crate::support::{self, Server};

use argon2::{Argon2, PasswordHasher, password_hash::SaltString};
use prost::Message;
use shokaku::protocol::{encode_frame, read_frame};
use std::{
    io::Write,
    io::{BufRead, BufReader},
    net::TcpStream,
    process::{Command, Stdio},
    time::Duration,
};

#[derive(Message)]
struct Login {
    #[prost(uint32, optional, tag = "1")]
    kind: Option<u32>,
    #[prost(string, optional, tag = "2")]
    arg1: Option<String>,
    #[prost(string, optional, tag = "3")]
    arg2: Option<String>,
    #[prost(string, optional, tag = "4")]
    arg3: Option<String>,
    #[prost(string, optional, tag = "5")]
    arg4: Option<String>,
    #[prost(string, optional, tag = "6")]
    key: Option<String>,
    #[prost(uint32, optional, tag = "7")]
    device: Option<u32>,
}

#[derive(Message)]
struct LoginReply {
    #[prost(uint32, tag = "1")]
    result: u32,
    #[prost(uint32, tag = "3")]
    account_id: u32,
    #[prost(string, tag = "4")]
    ticket: String,
}

#[derive(Message)]
struct Join {
    #[prost(uint32, optional, tag = "1")]
    account_id: Option<u32>,
    #[prost(string, optional, tag = "2")]
    ticket: Option<String>,
    #[prost(string, optional, tag = "3")]
    platform: Option<String>,
    #[prost(uint32, optional, tag = "4")]
    server_id: Option<u32>,
    #[prost(string, optional, tag = "5")]
    check_key: Option<String>,
    #[prost(string, optional, tag = "6")]
    device: Option<String>,
}

#[derive(Message)]
struct JoinReply {
    #[prost(uint32, tag = "1")]
    result: u32,
    #[prost(uint32, tag = "2")]
    user_id: u32,
}

fn command(address: &str) -> Command {
    let mut command = crate::support::server_command();
    command
        .arg(address)
        .arg("JP")
        .env_remove("SHOKAKU_SDK_ACCOUNT")
        .env_remove("SHOKAKU_LOCAL_ACCOUNT")
        .env_remove("SHOKAKU_LOCAL_PASSWORD_HASH")
        .env_remove("SHOKAKU_LOCAL_ACCOUNT_ID")
        .env_remove("SHOKAKU_LOCAL_REGISTER_ID")
        .env_remove("SHOKAKU_LOGIN_SNAPSHOT")
        .env_remove("SHOKAKU_PLAYER_STATE")
        .env_remove("SHOKAKU_ALLOW_STATELESS")
        .env_remove("SHOKAKU_ADVERTISE")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

fn send(stream: &mut TcpStream, id: u16, index: u16, payload: &[u8]) {
    stream
        .write_all(&encode_frame(id, index, payload).unwrap())
        .unwrap();
}

#[test]
fn sdk_login_runs_through_binary_login_and_join() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let mut child = command("127.0.0.1:0");
    child
        .env("SHOKAKU_SDK_ACCOUNT", "yostarjp:36981240015:190001")
        .env("SHOKAKU_LOGIN_SNAPSHOT", snapshot_path)
        .env("SHOKAKU_ALLOW_STATELESS", "1");
    child.stderr(Stdio::piped());
    let mut server = Server(child.spawn().unwrap());
    let address = support::listening_address(&mut server.0);
    let mut stream = TcpStream::connect(address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(30)))
        .unwrap();
    let login = Login {
        kind: Some(1),
        arg1: Some("yostarjp".into()),
        arg2: Some("36981240015".into()),
        arg3: Some("unverified-test-token".into()),
        arg4: Some("0".into()),
        key: Some("9e43e85be71808575ebf1212a87a88a1".into()),
        device: Some(11),
    };
    send(&mut stream, 10_020, 1, &login.encode_to_vec());
    let reply =
        LoginReply::decode(read_frame(&mut stream).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((reply.result, reply.account_id), (0, 190001));
    send(
        &mut stream,
        10_022,
        2,
        &Join {
            account_id: Some(reply.account_id),
            ticket: Some(reply.ticket),
            platform: Some("0".into()),
            server_id: Some(1),
            check_key: Some(String::new()),
            device: Some("sdk-test".into()),
        }
        .encode_to_vec(),
    );
    let joined =
        JoinReply::decode(read_frame(&mut stream).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((joined.result, joined.user_id), (0, 190001));
    drop(server);
}

fn assert_startup_error(child: &mut Command) {
    let output = child.output().unwrap();
    assert!(!output.status.success());
}

#[test]
fn sdk_startup_rejects_invalid_configuration_and_snapshot() {
    for value in [
        "bad-channel!:36981240015:190001",
        "yostarjp:abc:190001",
        "yostarjp:123456789012345678901:190001",
        "yostarjp:36981240015:0",
        "yostarjp:36981240015:+190001",
        "yostarjp:36981240015:4294967296",
    ] {
        assert_startup_error(command("127.0.0.1:0").env("SHOKAKU_SDK_ACCOUNT", value));
    }
    assert_startup_error(
        command("127.0.0.1:0").env("SHOKAKU_SDK_ACCOUNT", "yostarjp:36981240015:190001"),
    );
    let salt = SaltString::encode_b64(b"sdk-conflict-test").unwrap();
    let hash = Argon2::default()
        .hash_password(b"password", &salt)
        .unwrap()
        .to_string();
    assert_startup_error(
        command("127.0.0.1:0")
            .env("SHOKAKU_SDK_ACCOUNT", "yostarjp:36981240015:190001")
            .env("SHOKAKU_LOCAL_ACCOUNT", "player")
            .env("SHOKAKU_LOCAL_PASSWORD_HASH", hash)
            .env("SHOKAKU_LOCAL_ACCOUNT_ID", "190001"),
    );
}

#[test]
fn sdk_can_listen_on_unspecified_address_with_advertise() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let mut child = command("0.0.0.0:0");
    child
        .env("SHOKAKU_SDK_ACCOUNT", "yostarjp:36981240015:190001")
        .env("SHOKAKU_LOGIN_SNAPSHOT", snapshot_path)
        .env("SHOKAKU_ALLOW_STATELESS", "1")
        .env("SHOKAKU_ADVERTISE", "127.0.0.1:10000")
        .stderr(Stdio::piped());
    let mut server = Server(child.spawn().unwrap());
    let mut lines = BufReader::new(server.0.stderr.take().unwrap()).lines();
    let listening = lines
        .by_ref()
        .find_map(|line| {
            let line = line.unwrap();
            line.starts_with("listening on ").then_some(line)
        })
        .unwrap();
    assert!(listening.contains("0.0.0.0:"));
    let config = lines
        .find_map(|line| {
            let line = line.unwrap();
            line.starts_with("config: region=").then_some(line)
        })
        .unwrap();
    assert!(config.contains("sdk_login=unverified-token channel=yostarjp"));
    assert!(!config.contains("36981240015"));
    assert!(server.0.try_wait().unwrap().is_none());
}

#[test]
fn sdk_real_gamedata_grant_login_sync() {
    let Some(gamedata) = std::env::var_os("SHOKAKU_TEST_GAMEDATA") else {
        eprintln!("skipped: SHOKAKU_TEST_GAMEDATA is not set");
        return;
    };
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot = shokaku::login::snapshot::Snapshot::load(
        &snapshot_path,
        shokaku::login::Region::Jp,
        190001,
    )
    .unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let base = crate::support::temp_dir().join(format!("shokaku-real-sdk-{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    let state = base.join("state.json");
    let grant = base.join("grant.json");
    crate::support::state::write(&state, serde_json::json!({
        "region":"JP", "account_id":190001, "commander_id":profile.commander_id,
        "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},
        "guild_membership":"not_joined"
    }).to_string()).unwrap();
    std::fs::write(
        &grant,
        r#"{"ships":{"mode":"all_groups"},"skins":{"mode":"all"}}"#,
    )
    .unwrap();
    let mut child = command("127.0.0.1:0");
    child
        .env("SHOKAKU_SDK_ACCOUNT", "yostarjp:1234567890:190001")
        .env("SHOKAKU_LOGIN_SNAPSHOT", snapshot_path)
        .env("SHOKAKU_PLAYER_STATE", &state)
        .env("SHOKAKU_GAMEDATA", gamedata)
        .env("SHOKAKU_GRANT", &grant)
        .stderr(Stdio::piped());
    let start = std::time::Instant::now();
    let mut server = Server(child.spawn().unwrap());
    let address = support::listening_address(&mut server.0);
    eprintln!("real gamedata startup_ms={}", start.elapsed().as_millis());
    let mut stream = TcpStream::connect(address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(30)))
        .unwrap();
    let login = Login {
        kind: Some(1),
        arg1: Some("yostarjp".into()),
        arg2: Some("1234567890".into()),
        arg3: Some("test-token".into()),
        arg4: Some("0".into()),
        key: Some("9e43e85be71808575ebf1212a87a88a1".into()),
        device: Some(11),
    };
    send(&mut stream, 10020, 1, &login.encode_to_vec());
    let frame = read_frame(&mut stream).unwrap().unwrap();
    assert_eq!(frame.packet_id, 10021);
    let reply = LoginReply::decode(frame.payload.as_slice()).unwrap();
    assert_eq!((reply.result, reply.account_id), (0, 190001));
    send(
        &mut stream,
        10022,
        2,
        &Join {
            account_id: Some(reply.account_id),
            ticket: Some(reply.ticket),
            platform: Some("0".into()),
            server_id: Some(1),
            check_key: Some(String::new()),
            device: Some("sdk-test".into()),
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut stream).unwrap().unwrap();
    assert_eq!(frame.packet_id, 10023);
    let joined = JoinReply::decode(frame.payload.as_slice()).unwrap();
    assert_eq!((joined.result, joined.user_id), (0, 190001));
    send(&mut stream, 11001, 3, &[8, 1]);
    let mut ships = 0;
    let mut skins = 0;
    loop {
        let frame = read_frame(&mut stream).unwrap().unwrap();
        match frame.packet_id {
            12001 => {
                ships += shokaku::proto::Sc12001::decode(frame.payload.as_slice())
                    .unwrap()
                    .shiplist
                    .len()
            }
            12010 => {
                ships += shokaku::proto::Sc12010::decode(frame.payload.as_slice())
                    .unwrap()
                    .ship_list
                    .len()
            }
            12201 => {
                skins += shokaku::proto::Sc12201::decode(frame.payload.as_slice())
                    .unwrap()
                    .skin_list
                    .len()
            }
            11002 => break,
            _ => {}
        }
    }
    assert_eq!((ships, skins), (906, 1498));
    drop(stream);
    drop(server);
    std::fs::remove_dir_all(base).unwrap();
}

#[derive(Message)]
struct CreateRequest {
    #[prost(string, required, tag = "1")]
    name: String,
    #[prost(uint32, required, tag = "2")]
    ship: u32,
    #[prost(string, required, tag = "3")]
    device: String,
}

#[derive(Message)]
struct CreateReply {
    #[prost(uint32, required, tag = "1")]
    result: u32,
    #[prost(uint32, required, tag = "2")]
    user_id: u32,
}

#[derive(Message)]
struct Register {
    #[prost(string, required, tag = "1")]
    name: String,
    #[prost(string, required, tag = "2")]
    password: String,
    #[prost(string, required, tag = "3")]
    mail_box: String,
}

#[derive(Message)]
struct RegisterReply {
    #[prost(uint32, required, tag = "1")]
    result: u32,
}

#[test]
fn local_registration_accepts_jp_form_and_survives_restart() {
    let path = support::temp_dir().join("local-registration.json");
    let start = || {
        let mut server = Server(
            command("127.0.0.1:0")
                .env_remove("SHOKAKU_GAMEDATA")
                .env("SHOKAKU_LOCAL_REGISTER_ID", "190001")
                .env("SHOKAKU_PLAYER_STATE", &path)
                .stderr(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let address = support::listening_address(&mut server.0);
        (server, address)
    };
    let connect = |address| {
        let stream = TcpStream::connect(address).unwrap();
        stream
            .set_read_timeout(Some(support::LOGIN_TIMEOUT))
            .unwrap();
        stream
    };
    let register = |address, name: &str| {
        let mut stream = connect(address);
        send(
            &mut stream,
            10001,
            1,
            &Register {
                name: name.into(),
                password: String::new(),
                mail_box: String::new(),
            }
            .encode_to_vec(),
        );
        let frame = read_frame(&mut stream).unwrap().unwrap();
        assert_eq!((frame.packet_id, frame.packet_index), (10002, 1));
        RegisterReply::decode(frame.payload.as_slice())
            .unwrap()
            .result
    };
    let login = |address, password: &str| {
        let mut stream = connect(address);
        send(
            &mut stream,
            10020,
            1,
            &Login {
                kind: Some(2),
                arg1: Some("local-player".into()),
                arg2: Some(password.into()),
                arg3: Some(String::new()),
                arg4: Some("0".into()),
                key: Some("test".into()),
                device: Some(11),
            }
            .encode_to_vec(),
        );
        let frame = read_frame(&mut stream).unwrap().unwrap();
        assert_eq!(frame.packet_id, 10021);
        LoginReply::decode(frame.payload.as_slice()).unwrap()
    };

    let (server, address) = start();
    assert_ne!(register(address, ""), 0);
    assert_eq!(register(address, "local-player"), 0);
    assert_eq!(login(address, "").result, 0);
    drop(server);

    let (_server, address) = start();
    assert_ne!(register(address, "other-player"), 0);
    assert_ne!(login(address, "wrong").result, 0);
    let reply = login(address, "");
    assert_eq!((reply.result, reply.account_id), (0, 190001));
    let mut stream = connect(address);
    send(
        &mut stream,
        10022,
        2,
        &Join {
            account_id: Some(reply.account_id),
            ticket: Some(reply.ticket),
            platform: Some("0".into()),
            server_id: Some(1),
            check_key: Some(String::new()),
            device: Some("test".into()),
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut stream).unwrap().unwrap();
    assert_eq!(frame.packet_id, 10023);
    let reply = JoinReply::decode(frame.payload.as_slice()).unwrap();
    assert_eq!((reply.result, reply.user_id), (0, 0));
    send(
        &mut stream,
        10024,
        3,
        &CreateRequest {
            name: "Captain".into(),
            ship: 101171,
            device: "test".into(),
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut stream).unwrap().unwrap();
    assert_eq!(frame.packet_id, 10025);
    let reply = CreateReply::decode(frame.payload.as_slice()).unwrap();
    assert_eq!((reply.result, reply.user_id), (0, 190001));
}

const NEW_SDK_UID: &str = "1234567890";

fn new_sdk_join(address: std::net::SocketAddr, expected: u32) -> TcpStream {
    let mut stream = TcpStream::connect(address).unwrap();
    stream
        .set_read_timeout(Some(support::LOGIN_TIMEOUT))
        .unwrap();
    let login = Login {
        kind: Some(1),
        arg1: Some("yostarjp".into()),
        arg2: Some(NEW_SDK_UID.into()),
        arg3: Some("token".into()),
        arg4: None,
        key: Some("9e43e85be71808575ebf1212a87a88a1".into()),
        device: Some(11),
    };
    send(&mut stream, 10020, 1, &login.encode_to_vec());
    let reply =
        LoginReply::decode(read_frame(&mut stream).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((reply.result, reply.account_id), (0, expected));
    let join = Join {
        account_id: Some(reply.account_id),
        ticket: Some(reply.ticket),
        platform: Some("0".into()),
        server_id: Some(1),
        check_key: Some(String::new()),
        device: Some("test".into()),
    };
    send(&mut stream, 10022, 2, &join.encode_to_vec());
    let reply =
        JoinReply::decode(read_frame(&mut stream).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((reply.result, reply.user_id), (0, expected));
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    stream
}

#[test]
fn sdk_new_account_creation_persists_across_restart() {
    let dir = crate::support::temp_dir().join(format!("shokaku-create-{}", std::process::id()));
    let dir = support::fresh_dir(&dir).unwrap();
    let path = dir.join("player.json");
    let mut child = command("127.0.0.1:0");
    child
        .env(
            "SHOKAKU_SDK_ACCOUNT",
            format!("yostarjp:{NEW_SDK_UID}:190001"),
        )
        .env("SHOKAKU_PLAYER_STATE", &path)
        .stderr(Stdio::piped());
    let mut server = Server(child.spawn().unwrap());
    let address = support::listening_address(&mut server.0);
    let mut unauthenticated = TcpStream::connect(address).unwrap();
    unauthenticated
        .set_read_timeout(Some(Duration::from_millis(1500)))
        .unwrap();
    let request = CreateRequest {
        name: "ValidName".into(),
        ship: 101171,
        device: "test".into(),
    };
    send(&mut unauthenticated, 10024, 1, &request.encode_to_vec());
    if let Ok(Some(frame)) = read_frame(&mut unauthenticated) {
        assert_eq!(frame.packet_id, 10025);
        assert_eq!(frame.payload.get(..2), Some(&[8, 1][..]));
    }
    drop(unauthenticated);
    let mut stream = new_sdk_join(address, 0);
    for (name, ship) in [
        ("abc", 101171),
        ("ValidName", 401231),
        ("レイプ禁止", 101171),
    ] {
        let request = CreateRequest {
            name: name.into(),
            ship,
            device: "test".into(),
        };
        send(&mut stream, 10024, 3, &request.encode_to_vec());
        let reply =
            CreateReply::decode(read_frame(&mut stream).unwrap().unwrap().payload.as_slice())
                .unwrap();
        assert_ne!(reply.result, 0);
    }
    let request = CreateRequest {
        name: "ValidName".into(),
        ship: 301051,
        device: "test".into(),
    };
    send(&mut stream, 10024, 4, &request.encode_to_vec());
    let reply =
        CreateReply::decode(read_frame(&mut stream).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((reply.result, reply.user_id), (0, 190001));
    send(&mut stream, 10024, 5, &request.encode_to_vec());
    let reply =
        CreateReply::decode(read_frame(&mut stream).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_ne!(reply.result, 0);
    drop(new_sdk_join(address, 190001));
    drop(stream);
    drop(server);
    let mut server = Server(child.spawn().unwrap());
    let address = support::listening_address(&mut server.0);
    drop(new_sdk_join(address, 190001));
    drop(server);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn sdk_startup_rejects_unprojectable_created_account() {
    let dir =
        crate::support::temp_dir().join(format!("shokaku-create-invalid-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("player.json");
    std::fs::write(&path, serde_json::json!({
        "region": "JP", "account_id": 190001, "commander_id": 190001,
        "account_creation": {"id": 190001, "name": "Player", "ship_id": 401231, "created_at": 1700000000}
    }).to_string()).unwrap();
    assert_startup_error(
        command("127.0.0.1:0")
            .env("SHOKAKU_SDK_ACCOUNT", "yostarjp:36981240015:190001")
            .env("SHOKAKU_PLAYER_STATE", &path),
    );
    std::fs::remove_dir_all(dir).unwrap();
}

fn check<T: shokaku::packet::Required>(payload: &[u8]) {
    assert!(shokaku::wire::has_fields(payload, T::REQUIRED));
}

fn verify_new_sync(stream: &mut TcpStream, locked: u32) {
    use shokaku::proto::*;
    send(stream, 11001, 3, &[8, 1]);
    let expected = [
        11000, 11003, 22300, 11015, 63315, 11752, 22001, 26120, 25001, 17001, 12024, 12001, 12010,
        12101, 12201, 63000, 63100, 64000, 13001, 13002, 13201, 16200, 33114, 13000, 14001, 14101,
        15001, 20001, 20101, 11200, 20201, 20202, 20203, 20204, 19001, 28000, 12031, 30001, 30101,
        50000, 11210, 11300, 11002,
    ];
    for id in expected {
        let frame = read_frame(stream).unwrap().unwrap();
        assert_eq!(frame.packet_id, id);
        match frame.packet_id {
            11000 => check::<Sc11000>(&frame.payload),
            11003 => check::<Sc11003>(&frame.payload),
            22300 => check::<Sc22300>(&frame.payload),
            11015 => check::<Sc11015>(&frame.payload),
            63315 => check::<Sc63315>(&frame.payload),
            11752 => check::<Sc11752>(&frame.payload),
            22001 => check::<Sc22001>(&frame.payload),
            26120 => check::<Sc26120>(&frame.payload),
            25001 => check::<Sc25001>(&frame.payload),
            17001 => check::<Sc17001>(&frame.payload),
            12024 => check::<Sc12024>(&frame.payload),
            12001 => check::<Sc12001>(&frame.payload),
            12010 => check::<Sc12010>(&frame.payload),
            12101 => check::<Sc12101>(&frame.payload),
            12201 => check::<Sc12201>(&frame.payload),
            63000 => check::<Sc63000>(&frame.payload),
            63100 => check::<Sc63100>(&frame.payload),
            64000 => check::<Sc64000>(&frame.payload),
            13001 => check::<Sc13001>(&frame.payload),
            13002 => check::<Sc13002>(&frame.payload),
            13201 => check::<Sc13201>(&frame.payload),
            16200 => check::<Sc16200>(&frame.payload),
            33114 => check::<Sc33114>(&frame.payload),
            13000 => check::<Sc13000>(&frame.payload),
            14001 => check::<Sc14001>(&frame.payload),
            14101 => check::<Sc14101>(&frame.payload),
            15001 => check::<Sc15001>(&frame.payload),
            20001 => check::<Sc20001>(&frame.payload),
            20101 => check::<Sc20101>(&frame.payload),
            11200 => check::<Sc11200>(&frame.payload),
            20201 => check::<Sc20201>(&frame.payload),
            20202 => check::<Sc20202>(&frame.payload),
            20203 => check::<Sc20203>(&frame.payload),
            20204 => check::<Sc20204>(&frame.payload),
            19001 => check::<Sc19001>(&frame.payload),
            28000 => check::<Sc28000>(&frame.payload),
            12031 => check::<Sc12031>(&frame.payload),
            30001 => check::<Sc30001>(&frame.payload),
            30101 => check::<Sc30101>(&frame.payload),
            50000 => check::<Sc50000>(&frame.payload),
            11210 => check::<Sc11210>(&frame.payload),
            11300 => check::<Sc11300>(&frame.payload),
            11002 => check::<Sc11002>(&frame.payload),
            _ => panic!("unexpected packet"),
        }
        if id == 11003 {
            let player = Sc11003::decode(frame.payload.as_slice()).unwrap();
            assert_eq!(
                (
                    player.id,
                    player.name.as_str(),
                    player.level,
                    player.ship_count
                ),
                (190001, "ValidName", 1, 3)
            );
            assert!(player.register_time > 0);
        }
        if id == 12001 {
            let ships = Sc12001::decode(frame.payload.as_slice()).unwrap().shiplist;
            assert_eq!(
                ships
                    .iter()
                    .map(|s| (s.id, s.template_id))
                    .collect::<Vec<_>>(),
                [(1, 301051), (2, 106011), (3, 307054)]
            );
            assert_eq!(ships[0].is_locked, locked);
            let wire = shokaku::wire::WireMessage::parse(&frame.payload).unwrap();
            for ship in wire.repeated(1) {
                check::<Shipinfo>(ship.as_bytes().unwrap());
            }
        }
    }
}

fn new_account_sync(gamedata: Option<std::ffi::OsString>) {
    let dir = crate::support::temp_dir().join(format!(
        "shokaku-new-sync-{}-{}",
        std::process::id(),
        gamedata.is_some()
    ));
    let dir = support::fresh_dir(&dir).unwrap();
    let path = dir.join("player.json");
    let mut child = command("127.0.0.1:0");
    child
        .env_remove("SHOKAKU_GAMEDATA")
        .env(
            "SHOKAKU_SDK_ACCOUNT",
            format!("yostarjp:{NEW_SDK_UID}:190001"),
        )
        .env("SHOKAKU_PLAYER_STATE", &path)
        .stderr(Stdio::piped());
    if let Some(data) = gamedata {
        child.env("SHOKAKU_GAMEDATA", data);
    }
    let start = std::time::Instant::now();
    let mut server = Server(child.spawn().unwrap());
    let address = support::listening_address(&mut server.0);
    assert!(shokaku::player::database::path(&path).is_file());
    eprintln!("new account startup_ms={}", start.elapsed().as_millis());
    let mut stream = new_sdk_join(address, 0);
    stream
        .set_read_timeout(Some(Duration::from_millis(150)))
        .unwrap();
    send(&mut stream, 11001, 3, &[8, 1]);
    assert!(read_frame(&mut stream).is_err());
    drop(stream);
    let mut stream = new_sdk_join(address, 0);
    let request = CreateRequest {
        name: "ValidName".into(),
        ship: 301051,
        device: "test".into(),
    };
    send(&mut stream, 10024, 3, &request.encode_to_vec());
    let reply =
        CreateReply::decode(read_frame(&mut stream).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((reply.result, reply.user_id), (0, 190001));
    drop(stream);
    let mut stream = new_sdk_join(address, 190001);
    verify_new_sync(&mut stream, 0);
    send(&mut stream, 12022, 4, &[8, 1, 16, 1]);
    let locked = read_frame(&mut stream).unwrap().unwrap();
    assert_eq!(
        (locked.packet_id, locked.payload.as_slice()),
        (12023, &[8, 0][..])
    );
    drop(stream);
    drop(server);
    let start = std::time::Instant::now();
    let mut server = Server(child.spawn().unwrap());
    let address = support::listening_address(&mut server.0);
    eprintln!("new account restart_ms={}", start.elapsed().as_millis());
    let mut stream = new_sdk_join(address, 190001);
    verify_new_sync(&mut stream, 1);
    drop(stream);
    drop(server);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn sdk_new_account_sync_without_gamedata() {
    new_account_sync(None);
}

#[test]
fn fresh_test_directory_preserves_existing_state() {
    use std::fs;

    let dir =
        crate::support::temp_dir().join(format!("shokaku-dir-collision-{}", std::process::id()));
    let root = support::fresh_dir(&dir).unwrap();
    let previous = root.join("state");
    fs::create_dir(&previous).unwrap();
    fs::write(previous.join("player.json"), "previous run").unwrap();

    let next = support::fresh_dir(&previous).unwrap();

    assert_ne!(previous, next);
    assert_eq!(fs::read_dir(&next).unwrap().count(), 0);
    assert_eq!(
        fs::read_to_string(previous.join("player.json")).unwrap(),
        "previous run"
    );
    fs::remove_file(previous.join("player.json")).unwrap();
    fs::remove_dir(previous).unwrap();
    fs::remove_dir(next).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn sdk_new_account_sync_with_real_gamedata() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_GAMEDATA") else {
        eprintln!("skipped: SHOKAKU_TEST_GAMEDATA is not set");
        return;
    };
    new_account_sync(Some(path));
}
