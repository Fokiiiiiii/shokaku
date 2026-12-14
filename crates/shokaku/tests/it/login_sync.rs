use crate::common::send;
use crate::support::{self, Server};

use argon2::{Argon2, PasswordHasher, password_hash::SaltString};
use prost::Message;
use shokaku::{
    login::Region,
    login::snapshot::Snapshot,
    protocol::{encode_frame, read_frame},
};
use std::{fs, io::Read, net::TcpStream, process::Stdio, time::Duration};

#[derive(Message)]
struct SnapshotTime {
    #[prost(uint64, optional, tag = "1")]
    timestamp: Option<u64>,
    #[prost(uint64, optional, tag = "2")]
    anchor: Option<u64>,
    #[prost(uint64, optional, tag = "3")]
    ships: Option<u64>,
}
#[derive(Message)]
struct TimeField {
    #[prost(uint64, optional, tag = "1")]
    value: Option<u64>,
}
#[derive(Message)]
struct CommanderSearchRequest {
    #[prost(uint32, optional, tag = "1")]
    account_id: Option<u32>,
}
#[derive(Message)]
struct CommanderSearchResponse {
    #[prost(uint32, optional, tag = "1")]
    commander_id: Option<u32>,
    #[prost(uint32, optional, tag = "2")]
    level: Option<u32>,
}
#[derive(Message)]
struct SnapshotCommander {
    #[prost(uint32, optional, tag = "1")]
    commander_id: Option<u32>,
    #[prost(uint32, optional, tag = "3")]
    level: Option<u32>,
}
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
#[test]
fn kr_tw_load_snapshot_anchor_from_fixture() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let input = fs::read(&path).unwrap();
    let mut source = input.as_slice();
    let mut frames = Vec::new();
    let mut timestamp = None;
    let mut ships = None;
    while let Some(frame) = read_frame(&mut source).unwrap() {
        if frame.packet_id == 11000 {
            timestamp = TimeField::decode(frame.payload.as_slice()).unwrap().value;
        }
        if frame.packet_id == 11002 {
            let time = SnapshotTime::decode(frame.payload.as_slice()).unwrap();
            ships = time.ships;
        }
        frames.push(frame);
    }
    let timestamp = timestamp.unwrap();
    let ships = ships.unwrap();
    let file = crate::support::temp_dir().join(format!("shokaku-anchor-{}", std::process::id()));
    let synthetic = |anchor: Option<u64>| {
        let mut encoded = Vec::new();
        for frame in &frames {
            let payload = if frame.packet_id == 11002 {
                SnapshotTime {
                    timestamp: Some(timestamp),
                    anchor,
                    ships: Some(ships),
                }
                .encode_to_vec()
            } else {
                frame.payload.clone()
            };
            encoded.extend(encode_frame(frame.packet_id, frame.packet_index, &payload).unwrap());
        }
        fs::write(&file, encoded).unwrap();
    };
    for (region, anchor) in [(Region::Kr, 1606057200), (Region::Tw, 1606060800)] {
        synthetic(Some(anchor));
        let snapshot = Snapshot::load(&file, region, 190001).unwrap();
        let request = shokaku::protocol::Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 17,
            payload: vec![8, 1],
        };
        let response = snapshot.respond(190001, &request).unwrap();
        let mut response = response.as_slice();
        while let Some(frame) = read_frame(&mut response).unwrap() {
            if frame.packet_id == 11002 {
                assert_eq!(
                    SnapshotTime::decode(frame.payload.as_slice())
                        .unwrap()
                        .anchor,
                    Some(anchor)
                );
            }
        }
    }
    for anchor in [None, Some(0), Some(u64::from(u32::MAX) + 1)] {
        synthetic(anchor);
        for region in [Region::Kr, Region::Tw] {
            assert!(Snapshot::load(&file, region, 190001).is_err());
        }
    }
    fs::remove_file(file).unwrap();
}

#[test]
fn kr_tw_reject_snapshot_with_other_zone_anchor() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let input = fs::read(path).unwrap();
    let mut source = input.as_slice();
    let mut frames = Vec::new();
    while let Some(frame) = read_frame(&mut source).unwrap() {
        frames.push(frame);
    }
    let file =
        crate::support::temp_dir().join(format!("shokaku-wrong-zone-{}", std::process::id()));
    for (region, other_anchor) in [(Region::Kr, 1606060800), (Region::Tw, 1606057200)] {
        let mut encoded = Vec::new();
        for frame in &frames {
            let payload = if frame.packet_id == 11002 {
                let mut time = SnapshotTime::decode(frame.payload.as_slice()).unwrap();
                time.anchor = Some(other_anchor);
                time.encode_to_vec()
            } else {
                frame.payload.clone()
            };
            encoded.extend(encode_frame(frame.packet_id, frame.packet_index, &payload).unwrap());
        }
        fs::write(&file, encoded).unwrap();
        assert!(Snapshot::load(&file, region, 190001).is_err());
    }
    fs::remove_file(file).unwrap();
}

#[test]
fn real_snapshot_over_tcp() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    assert!(snapshot.owned_ship_ids().contains(&1));
    let commander_bytes = fs::read(&path).unwrap();
    let mut commander_frames = commander_bytes.as_slice();
    let commander = loop {
        let frame = read_frame(&mut commander_frames).unwrap().unwrap();
        if frame.packet_id == 11003 {
            break SnapshotCommander::decode(frame.payload.as_slice()).unwrap();
        }
    };
    let expected_commander_id = commander.commander_id.unwrap();
    let expected_level = commander.level.unwrap();
    let request = shokaku::protocol::Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 42,
        payload: vec![8, 1],
    };
    assert!(snapshot.respond(190002, &request).is_none());
    assert!(
        snapshot
            .respond(
                190001,
                &shokaku::protocol::Frame {
                    marker: 1,
                    ..request
                }
            )
            .is_none()
    );
    let request = shokaku::protocol::Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 42,
        payload: Vec::new(),
    };
    assert!(snapshot.respond(190001, &request).is_none());
    let en = path.with_file_name("go-loginsync-648bcfcc-EN-secretary.frames");
    let cn = path.with_file_name("go-loginsync-648bcfcc-CN-secretary.frames");
    assert!(Snapshot::load(&en, Region::En, 190001).is_ok());
    assert!(Snapshot::load(&cn, Region::Cn, 190001).is_ok());
    assert!(Snapshot::load(&en, Region::Jp, 190001).is_err());
    assert!(Snapshot::load(&cn, Region::Jp, 190001).is_err());
    assert!(Snapshot::load(&path, Region::En, 190001).is_err());
    assert!(Snapshot::load(&path, Region::Jp, 190002).is_err());
    let mut bytes = fs::read(&path).unwrap();
    let mut original = bytes.as_slice();
    let request = shokaku::protocol::Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 42,
        payload: vec![8, 1],
    };
    let captured = TimeField::decode(snapshot.payload(11000).unwrap())
        .unwrap()
        .value
        .unwrap();
    let at_capture = shokaku::login::projection::project(
        &snapshot,
        190001,
        &request,
        &Default::default(),
        captured.try_into().unwrap(),
    )
    .unwrap();
    let mut at_capture = at_capture.as_slice();
    let response = snapshot.respond(190001, &request).unwrap();
    let mut response = response.as_slice();
    while let Some(expected) = read_frame(&mut original).unwrap() {
        let replay = read_frame(&mut at_capture).unwrap().unwrap();
        assert_eq!(replay.packet_id, expected.packet_id);
        if !matches!(expected.packet_id, 11000 | 11002) {
            assert_eq!(replay.payload, expected.payload);
        }
        let actual = read_frame(&mut response).unwrap().unwrap();
        if expected.packet_id == 11000 || expected.packet_id == 11002 {
            let timestamp = TimeField::decode(actual.payload.as_slice())
                .unwrap()
                .value
                .unwrap();
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();
            assert!(now.abs_diff(timestamp) < 10);
        } else if expected.packet_id == 16200 {
            let current = shokaku::proto::Sc16200::decode(actual.payload.as_slice()).unwrap();
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as u32;
            let month = shokaku::minigame::game_room_settlement::month(now, "JP") % 12 + 1;
            let mut expected =
                shokaku::proto::Sc16200::decode(expected.payload.as_slice()).unwrap();
            if expected.month != month {
                expected.month = month;
                expected.core_shop_list.clear();
                expected.blue_shop_list.clear();
            }
            assert_eq!(current, expected);
        } else {
            assert_eq!(actual.payload, expected.payload);
        }
    }
    assert!(read_frame(&mut response).unwrap().is_none());
    bytes.pop();
    let truncated =
        crate::support::temp_dir().join(format!("shokaku-snapshot-{}", std::process::id()));
    fs::write(&truncated, &bytes).unwrap();
    assert!(Snapshot::load(&truncated, Region::Jp, 190001).is_err());
    let mut source = fs::read(&path).unwrap().as_slice().to_vec();
    source[3] ^= 1;
    fs::write(&truncated, &source).unwrap();
    assert!(Snapshot::load(&truncated, Region::Jp, 190001).is_err());
    let source = fs::read(&path).unwrap();
    let mut input = source.as_slice();
    let mut frames = Vec::new();
    while let Some(frame) = read_frame(&mut input).unwrap() {
        frames.push(encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap());
    }
    fs::write(&truncated, frames[..frames.len() - 1].concat()).unwrap();
    assert!(Snapshot::load(&truncated, Region::Jp, 190001).is_err());
    frames.insert(13, frames[12].clone());
    fs::write(&truncated, frames.concat()).unwrap();
    assert!(Snapshot::load(&truncated, Region::Jp, 190001).is_ok());
    fs::remove_file(truncated).unwrap();

    let salt = SaltString::encode_b64(b"shokaku-test-salt").unwrap();
    let hash = Argon2::default()
        .hash_password(b"test-account-password", &salt)
        .unwrap()
        .to_string();
    let mut server = Server(
        crate::support::server_command()
            .arg("127.0.0.1:0")
            .arg("JP")
            .env("SHOKAKU_LOCAL_ACCOUNT", "player")
            .env("SHOKAKU_LOCAL_PASSWORD_HASH", hash)
            .env("SHOKAKU_LOCAL_ACCOUNT_ID", "190001")
            .env("SHOKAKU_LOGIN_SNAPSHOT", path)
            .env("SHOKAKU_ALLOW_STATELESS", "1")
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let address = support::listening_address(&mut server.0);
    let mut client = TcpStream::connect(address).unwrap();
    let mut other = TcpStream::connect(address).unwrap();
    for stream in [&client, &other] {
        stream
            .set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
    }
    other
        .set_read_timeout(Some(Duration::from_millis(500)))
        .unwrap();
    send(&mut other, 11001, 3, &[8, 1]);
    assert!(other.read(&mut [0]).is_err());
    other
        .set_read_timeout(Some(Duration::from_secs(30)))
        .unwrap();
    let login = Login {
        kind: Some(2),
        name: Some("player".into()),
        password: Some("test-account-password".into()),
        key: Some(String::new()),
    };
    send(&mut client, 10020, 1, &login.encode_to_vec());
    let reply = read_frame(&mut client).unwrap().unwrap();
    let reply = LoginReply::decode(reply.payload.as_slice()).unwrap();
    assert_eq!((reply.result, reply.id), (0, 190001));
    let join = Join {
        id: Some(reply.id),
        ticket: Some(reply.ticket),
        platform: Some("0".into()),
        server: Some(1),
        key: Some(String::new()),
        device: Some("test".into()),
    };
    send(&mut client, 10022, 2, &join.encode_to_vec());
    assert_eq!(read_frame(&mut client).unwrap().unwrap().packet_id, 10023);
    send(
        &mut other,
        10026,
        7,
        &CommanderSearchRequest {
            account_id: Some(190001),
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut other).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (10027, 7));
    let response = CommanderSearchResponse::decode(response.payload.as_slice()).unwrap();
    assert_eq!(
        (response.commander_id, response.level),
        (Some(expected_commander_id), Some(expected_level))
    );
    send(
        &mut other,
        10026,
        9,
        &CommanderSearchRequest {
            account_id: Some(190002),
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut other).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (10027, 9));
    let response = CommanderSearchResponse::decode(response.payload.as_slice()).unwrap();
    assert_eq!((response.commander_id, response.level), (Some(0), Some(0)));
    send(
        &mut client,
        10026,
        8,
        &CommanderSearchRequest {
            account_id: Some(190001),
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut client).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (10027, 8));
    let response = CommanderSearchResponse::decode(response.payload.as_slice()).unwrap();
    assert_eq!(
        (response.commander_id, response.level),
        (Some(expected_commander_id), Some(expected_level))
    );
    other
        .set_read_timeout(Some(Duration::from_millis(500)))
        .unwrap();
    send(&mut other, 11001, 4, &[8, 1]);
    assert!(other.read(&mut [0]).is_err());
    send(&mut client, 11001, 0xabcd, &[8, 1]);
    let ids = [
        11000, 11003, 22300, 11015, 63315, 11752, 22001, 26120, 25001, 17001, 12024, 12001, 12010,
        12101, 12201, 63000, 63100, 64000, 13001, 13002, 13201, 16200, 33114, 13000, 14001, 14101,
        15001, 20001, 20101, 11200, 20201, 20202, 20203, 20204, 19001, 28000, 12031, 30001, 30101,
        50000, 11210, 11300, 11002,
    ];
    for id in ids {
        let frame = read_frame(&mut client).unwrap().unwrap();
        assert_eq!((frame.packet_id, frame.packet_index), (id, 0xabcd));
    }
}
