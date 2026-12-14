use crate::support::{self, Server, TCP_READ_TIMEOUT};

use argon2::{Argon2, PasswordHasher, password_hash::SaltString};
use prost::Message;
use shokaku::{
    login::snapshot::Snapshot,
    protocol::{encode_frame, read_frame},
};
use std::{
    fs,
    io::Write,
    net::TcpStream,
    path::{Path, PathBuf},
    process::Stdio,
    sync::atomic::{AtomicUsize, Ordering},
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

pub fn send(stream: &mut TcpStream, id: u16, index: u16, payload: &[u8]) {
    stream
        .write_all(&encode_frame(id, index, payload).unwrap())
        .unwrap();
}

const SILENCE_TIMEOUT: Duration = Duration::from_millis(500);

pub fn rejection_or_silence(stream: &mut TcpStream, id: u16, payload: &[u8]) {
    let silent = matches!(id, 10993 | 11016 | 11029 | 11212 | 15004 | 15300 | 26110);
    stream
        .set_read_timeout(Some(if silent {
            SILENCE_TIMEOUT
        } else {
            TCP_READ_TIMEOUT
        }))
        .unwrap();
    send(stream, id, 1, payload);
    if silent {
        assert!(read_frame(stream).is_err());
    } else {
        let response = read_frame(stream).unwrap().unwrap();
        let response_id = if id == 50102 { 50101 } else { id + 1 };
        let result = matches!(
            id,
            11007
                | 11013
                | 11023
                | 12006
                | 12022
                | 12034
                | 12040
                | 12202
                | 12204
                | 12206
                | 12208
                | 12402
                | 13016
                | 14002
                | 14004
                | 14006
                | 14008
                | 14010
                | 14015
                | 17107
                | 19117
                | 21016
                | 21425
                | 26154
                | 40005
        );
        assert_eq!(
            (response.packet_id, response.packet_index),
            (response_id, 1)
        );
        assert_eq!(response.payload, if result { vec![8, 1] } else { vec![] });
    }
    stream.set_read_timeout(Some(TCP_READ_TIMEOUT)).unwrap();
}

static NEXT: AtomicUsize = AtomicUsize::new(0);

pub fn snapshot_with_activity(source: &Path, activity_id: u32, active: bool) -> PathBuf {
    let bytes = fs::read(source).unwrap();
    let mut input = bytes.as_slice();
    let mut output = Vec::new();
    while let Some(mut frame) = read_frame(&mut input).unwrap() {
        if frame.packet_id == 11200 {
            frame.payload = shokaku::proto::Sc11200 {
                activity_list: vec![shokaku::proto::Activityinfo {
                    id: activity_id,
                    data1: Some(0),
                    stop_time: if active { u32::MAX } else { 1 },
                    ..Default::default()
                }],
                ..Default::default()
            }
            .encode_to_vec();
        }
        output.extend(encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap());
    }
    let path = support::temp_dir().join(format!(
        "shokaku-activity-snapshot-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::write(&path, output).unwrap();
    path
}

pub fn start(snapshot_path: &Path, snapshot: &Snapshot) -> (Server, PathBuf, TcpStream, TcpStream) {
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path = support::temp_dir().join(format!(
        "shokaku-packets-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    crate::support::state::write(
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
    launch_with_grant(snapshot_path, state_path, gamedata, None)
}

pub fn launch_with_grant(
    snapshot_path: &Path,
    state_path: &Path,
    gamedata: Option<&Path>,
    grant: Option<&Path>,
) -> (Server, TcpStream, TcpStream) {
    launch_with_peer_states(snapshot_path, state_path, gamedata, grant, &[])
}

pub fn launch_with_peer_states(
    snapshot_path: &Path,
    state_path: &Path,
    gamedata: Option<&Path>,
    grant: Option<&Path>,
    peer_states: &[PathBuf],
) -> (Server, TcpStream, TcpStream) {
    launch_inputs(
        Some(snapshot_path),
        state_path,
        gamedata,
        grant,
        peer_states,
    )
}
pub fn launch_from_redb(
    state_path: &Path,
    gamedata: Option<&Path>,
    grant: Option<&Path>,
) -> (Server, TcpStream, TcpStream) {
    launch_inputs(None, state_path, gamedata, grant, &[])
}
fn launch_inputs(
    snapshot_path: Option<&Path>,
    state_path: &Path,
    gamedata: Option<&Path>,
    grant: Option<&Path>,
    peer_states: &[PathBuf],
) -> (Server, TcpStream, TcpStream) {
    if let Some(path) = snapshot_path {
        crate::support::state::initial(state_path, path);
    }
    let salt = SaltString::encode_b64(b"ship-packets-test-salt").unwrap();
    let hash = Argon2::default()
        .hash_password(b"test-account-password", &salt)
        .unwrap()
        .to_string();
    let mut command = crate::support::server_command();
    if let Some(path) = snapshot_path {
        command.env("SHOKAKU_LOGIN_SNAPSHOT", path);
    } else {
        command.env_remove("SHOKAKU_LOGIN_SNAPSHOT");
    }
    if let Some(path) = grant {
        command.env("SHOKAKU_GRANT", path);
    }
    if let Some(dir) = gamedata {
        command.env("SHOKAKU_GAMEDATA", dir);
    }
    if !peer_states.is_empty() {
        command.env(
            "SHOKAKU_PEER_PLAYER_STATES",
            std::env::join_paths(peer_states).unwrap(),
        );
    }
    let mut server = Server(
        command
            .arg("127.0.0.1:0")
            .arg("JP")
            .env("SHOKAKU_LOCAL_ACCOUNT", "player")
            .env("SHOKAKU_LOCAL_PASSWORD_HASH", hash)
            .env("SHOKAKU_LOCAL_ACCOUNT_ID", "190001")
            .env("SHOKAKU_PLAYER_STATE", state_path)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let address = support::listening_address(&mut server.0);
    let unauthenticated = TcpStream::connect(address).unwrap();
    let authenticated = TcpStream::connect(address).unwrap();
    for stream in [&unauthenticated, &authenticated] {
        stream.set_read_timeout(Some(TCP_READ_TIMEOUT)).unwrap();
    }
    (server, unauthenticated, authenticated)
}

pub fn login(authenticated: &mut TcpStream) {
    let previous_timeout = authenticated.read_timeout().unwrap();
    authenticated
        .set_read_timeout(Some(support::LOGIN_TIMEOUT))
        .unwrap();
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
    authenticated.set_read_timeout(previous_timeout).unwrap();
}

pub fn rewrite_fixture(level: u32, items: u32, proposed: bool) -> Option<PathBuf> {
    rewrite_fixture_custom(level, items, proposed, |_| {})
}

pub fn rewrite_fixture_custom(
    level: u32,
    items: u32,
    proposed: bool,
    mut change_commander: impl FnMut(&mut shokaku::proto::Sc11003),
) -> Option<PathBuf> {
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
                change_commander(&mut message);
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
    let path = support::temp_dir().join(format!(
        "shokaku-fixture-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::write(&path, output).unwrap();
    Some(path)
}

pub fn gamedata_dir() -> PathBuf {
    let path = support::temp_dir().join(format!(
        "shokaku-data-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let path = support::fresh_dir(&path).unwrap();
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

pub fn gamedata_dir_with_ship_nationality(nationality: u32) -> PathBuf {
    let path = gamedata_dir();
    fs::write(
        path.join("ship_data_statistics.json"),
        format!(
            r#"{{"1001":{{"name":"Test ship","nationality":{nationality},"type":2,"rarity":5}}}}"#
        ),
    )
    .unwrap();
    path
}

pub fn grant_fixture(groups: &[u32]) -> (PathBuf, PathBuf) {
    let dir = gamedata_dir();
    let mut statistics = serde_json::Map::new();
    let mut templates = serde_json::Map::new();
    let mut group_rows = serde_json::Map::new();
    let mut skins = serde_json::Map::new();
    for (index, group) in groups.iter().enumerate() {
        let template = 12000 + group;
        statistics.insert(
            template.to_string(),
            serde_json::json!({"name": format!("Grant {group}"), "nationality": 1}),
        );
        templates.insert(
            template.to_string(),
            serde_json::json!({"group_type": group, "star": 1, "strengthen_id": 1, "energy": 150}),
        );
        group_rows.insert(group.to_string(), serde_json::json!({"group_type": group}));
        skins.insert((12201 + index as u32).to_string(), serde_json::json!({"name": format!("Grant skin {group}"), "ship_group": group, "skin_type": if index == 0 { 0 } else { 1 }}));
    }
    if let Some(group) = groups.first() {
        skins.insert(
            "12203".into(),
            serde_json::json!({"name":"Unowned same-group skin","ship_group":group,"skin_type":0}),
        );
    }
    for (name, value) in [
        (
            "ship_data_statistics",
            serde_json::Value::Object(statistics),
        ),
        ("ship_data_template", serde_json::Value::Object(templates)),
        ("ship_data_group", serde_json::Value::Object(group_rows)),
        ("ship_skin_template", serde_json::Value::Object(skins)),
        ("skill_data_template", serde_json::json!({})),
        (
            "ship_data_strengthen",
            serde_json::json!({"1":{"durability":[0,0,0,0,0],"level_exp":[0,0,0,0,0]}}),
        ),
        ("ship_level", serde_json::json!({"125":{"level":125}})),
        (
            "intimacy_template",
            serde_json::json!({"7":{"upper_bound":20000}}),
        ),
    ] {
        fs::write(dir.join(format!("{name}.json")), value.to_string()).unwrap();
    }
    let config = dir.join("grant.json");
    fs::write(
        &config,
        serde_json::json!({
            "ships": { "mode": "groups", "groups": groups },
            "id_offset": 1200000,
            "skins": { "exclude_ids": [12203] },
            "dock": { "initial_frame_ships": 1, "batch_ships": 150 }
        })
        .to_string(),
    )
    .unwrap();
    (dir, config)
}
