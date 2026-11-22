#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::{Frame, read_frame},
};
use std::{
    net::TcpStream,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

fn sync(stream: &mut TcpStream) -> Vec<Frame> {
    common::send(stream, 11001, 7, &[8, 1]);
    let mut frames = Vec::new();
    loop {
        let frame = read_frame(stream).unwrap().unwrap();
        let done = frame.packet_id == 11002;
        frames.push(frame);
        if done {
            return frames;
        }
    }
}

fn reconnect(stream: &TcpStream) -> TcpStream {
    let mut other = TcpStream::connect(stream.peer_addr().unwrap()).unwrap();
    other
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    common::login(&mut other);
    other
}

fn response(stream: &mut TcpStream, id: u16, bytes: &[u8]) -> Vec<u8> {
    common::send(stream, id, 42, bytes);
    let frame = read_frame(stream).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (id + 1, 42));
    frame.payload
}

fn frame(frames: &[Frame], id: u16) -> &[u8] {
    &frames
        .iter()
        .find(|frame| frame.packet_id == id)
        .unwrap()
        .payload
}

#[test]
fn commander_rename_roundtrip() {
    let Some(path) = common::rewrite_fixture(30, 1, true) else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state, _, mut client) = common::start(&path, &snapshot);
    common::login(&mut client);
    let req = Cs11007 {
        r#type: 1,
        name: "Newname".into(),
    };
    assert_eq!(
        Sc11008::decode(response(&mut client, 11007, &req.encode_to_vec()).as_slice())
            .unwrap()
            .result,
        0
    );
    let mut other = reconnect(&client);
    let frames = sync(&mut other);
    assert_eq!(
        Sc11003::decode(frame(&frames, 11003)).unwrap().name,
        "Newname"
    );
    assert!(
        Sc15001::decode(frame(&frames, 15001))
            .unwrap()
            .item_list
            .iter()
            .all(|i| i.id != 15009 || i.count == 0)
    );
    let second = Cs11007 {
        name: "Another".into(),
        ..req
    };
    assert_eq!(
        Sc11008::decode(response(&mut client, 11007, &second.encode_to_vec()).as_slice())
            .unwrap()
            .result,
        1
    );
    let doc: serde_json::Value = serde_json::from_slice(&std::fs::read(&state).unwrap()).unwrap();
    assert!(doc.get("commander").is_some());
    assert!(doc.get("inventory").is_some());
    drop(client);
    drop(other);
    drop(server);
    let (_server, _, mut restarted) = common::launch(&path, &state, None);
    common::login(&mut restarted);
    let frames = sync(&mut restarted);
    assert_eq!(
        Sc11003::decode(frame(&frames, 11003)).unwrap().name,
        "Newname"
    );
    assert!(
        Sc15001::decode(frame(&frames, 15001))
            .unwrap()
            .item_list
            .iter()
            .all(|i| i.id != 15009 || i.count == 0)
    );
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(state).unwrap();
}

fn reject_rename(level: u32, items: u32, kind: u32, name: &str) {
    let Some(path) = common::rewrite_fixture(level, items, true) else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state, _, mut client) = common::start(&path, &snapshot);
    let before = std::fs::read(&state).unwrap();
    common::login(&mut client);
    let req = Cs11007 {
        r#type: kind,
        name: name.into(),
    };
    assert_eq!(
        Sc11008::decode(response(&mut client, 11007, &req.encode_to_vec()).as_slice())
            .unwrap()
            .result,
        1
    );
    assert_eq!(std::fs::read(&state).unwrap(), before);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(state).unwrap();
}

#[test]
fn commander_level_rejected() {
    reject_rename(10, 1, 1, "Newname");
}
#[test]
fn commander_item_rejected() {
    reject_rename(30, 0, 1, "Newname");
}
#[test]
fn commander_length_rejected() {
    reject_rename(30, 1, 1, "abc");
}
#[test]
fn commander_type_rejected() {
    reject_rename(30, 1, 2, "Newname");
}

#[test]
fn ship_rename_roundtrip() {
    let Some(path) = common::rewrite_fixture(30, 1, true) else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = *snapshot.owned_ship_ids().iter().next().unwrap();
    let (_server, state, _, mut client) = common::start(&path, &snapshot);
    common::login(&mut client);
    let before = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let req = Cs12034 {
        ship_id: id,
        name: "Aoba".into(),
    };
    assert_eq!(
        Sc12035::decode(response(&mut client, 12034, &req.encode_to_vec()).as_slice())
            .unwrap()
            .result,
        0
    );
    let mut other = reconnect(&client);
    let frames = sync(&mut other);
    let ships = frames
        .iter()
        .filter(|f| matches!(f.packet_id, 12001 | 12010))
        .flat_map(|f| {
            let message = shokaku_core::wire::WireMessage::parse(&f.payload).unwrap();
            message
                .fields
                .into_iter()
                .filter_map(|f| {
                    if f.tag == 1 {
                        f.value
                            .as_bytes()
                            .map(|b| shokaku_core::wire::WireMessage::parse(b).unwrap())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let ship = ships
        .iter()
        .find(|s| s.last_varint(1) == Some(u64::from(id)))
        .unwrap();
    assert_eq!(ship.length_delimited(17), Some(&b"Aoba"[..]));
    assert!((before..=before + 10).contains(&ship.last_varint(18).unwrap()));
    assert_eq!(
        Sc12035::decode(response(&mut client, 12034, &req.encode_to_vec()).as_slice())
            .unwrap()
            .result,
        4
    );
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(state).unwrap();
}

#[test]
fn unmarried_ship_is_rejected() {
    let Some(path) = common::rewrite_fixture(30, 1, false) else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = *snapshot.owned_ship_ids().iter().next().unwrap();
    let (_server, state, _, mut client) = common::start(&path, &snapshot);
    common::login(&mut client);
    let req = Cs12034 {
        ship_id: id,
        name: "Aoba".into(),
    };
    assert_eq!(
        Sc12035::decode(response(&mut client, 12034, &req.encode_to_vec()).as_slice())
            .unwrap()
            .result,
        1
    );
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(state).unwrap();
}

#[test]
fn ship_settings_and_counts_roundtrip() {
    use shokaku_core::wire::WireMessage;
    let Some(path) = common::rewrite_fixture(30, 1, true) else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = *snapshot.owned_ship_ids().iter().next().unwrap();
    let (_server, state, _, mut client) = common::start(&path, &snapshot);
    common::login(&mut client);
    let frames = sync(&mut client);
    let ships: Vec<_> = frames
        .iter()
        .filter(|f| matches!(f.packet_id, 12001 | 12010))
        .flat_map(|f| {
            WireMessage::parse(&f.payload)
                .unwrap()
                .fields
                .into_iter()
                .filter_map(|f| {
                    if f.tag == 1 {
                        f.value.as_bytes().map(|b| WireMessage::parse(b).unwrap())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        })
        .collect();
    let template = ships
        .iter()
        .find(|s| s.last_varint(1) == Some(u64::from(id)))
        .unwrap()
        .last_varint(2)
        .unwrap() as u32;
    let expected = ships
        .iter()
        .filter(|s| s.last_varint(2) == Some(u64::from(template)))
        .count() as u32;
    assert_eq!(
        Sc11801::decode(
            response(&mut client, 11800, &Cs11800 { r#type: 0 }.encode_to_vec()).as_slice()
        )
        .unwrap()
        .ship_count as usize,
        ships.len()
    );
    let counts = Sc12213::decode(
        response(
            &mut client,
            12212,
            &Cs12212 {
                ship_id_list: vec![template],
            }
            .encode_to_vec(),
        )
        .as_slice(),
    )
    .unwrap();
    assert_eq!(
        (
            counts.ship_count_list[0].key,
            counts.ship_count_list[0].value
        ),
        (template, expected)
    );
    assert_eq!(
        Sc12023::decode(
            response(
                &mut client,
                12022,
                &Cs12022 {
                    ship_id_list: vec![id],
                    is_locked: 1
                }
                .encode_to_vec()
            )
            .as_slice()
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        Sc12041::decode(
            response(
                &mut client,
                12040,
                &Cs12040 {
                    ship_id: id,
                    flag: 1
                }
                .encode_to_vec()
            )
            .as_slice()
        )
        .unwrap()
        .result,
        0
    );
    let mut other = reconnect(&client);
    let frames = sync(&mut other);
    let ship = frames
        .iter()
        .filter(|f| matches!(f.packet_id, 12001 | 12010))
        .flat_map(|f| {
            WireMessage::parse(&f.payload)
                .unwrap()
                .fields
                .into_iter()
                .filter_map(|f| {
                    if f.tag == 1 {
                        f.value.as_bytes().map(|b| WireMessage::parse(b).unwrap())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        })
        .find(|s| s.last_varint(1) == Some(u64::from(id)))
        .unwrap();
    assert_eq!(ship.last_varint(8), Some(1));
    assert_eq!(ship.last_varint(20), Some(1));
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(state).unwrap();
}

#[test]
fn skins_require_ownership_and_matching_group() {
    let Some(path) = common::rewrite_fixture(30, 1, true) else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let data = common::gamedata_dir();
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = *snapshot.owned_ship_ids().iter().next().unwrap();
    let (initial, state, _, _) = common::start(&path, &snapshot);
    drop(initial);
    let (server, _, mut client) = common::launch(&path, &state, Some(&data));
    common::login(&mut client);
    for (skin, expected) in [(2003, 1), (2002, 1), (2001, 0)] {
        let req = Cs12202 {
            ship_id: id,
            skin_id: skin,
            skin_shadow: 0,
        };
        assert_eq!(
            Sc12203::decode(response(&mut client, 12202, &req.encode_to_vec()).as_slice())
                .unwrap()
                .result,
            expected
        );
    }
    let mut other = reconnect(&client);
    let frames = sync(&mut other);
    let found = frames
        .iter()
        .filter(|f| matches!(f.packet_id, 12001 | 12010))
        .flat_map(|f| {
            shokaku_core::wire::WireMessage::parse(&f.payload)
                .unwrap()
                .fields
                .into_iter()
                .filter_map(|f| {
                    if f.tag == 1 {
                        f.value
                            .as_bytes()
                            .map(|b| shokaku_core::wire::WireMessage::parse(b).unwrap())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        })
        .find(|s| s.last_varint(1) == Some(u64::from(id)))
        .unwrap();
    assert_eq!(found.last_varint(15), Some(2001));
    drop(client);
    drop(other);
    drop(server);
    let (_server, _, mut client) = common::launch(&path, &state, None);
    common::login(&mut client);
    for (skin, expected) in [(2001, 1), (0, 0)] {
        let req = Cs12202 {
            ship_id: id,
            skin_id: skin,
            skin_shadow: 0,
        };
        assert_eq!(
            Sc12203::decode(response(&mut client, 12202, &req.encode_to_vec()).as_slice())
                .unwrap()
                .result,
            expected
        );
    }
    std::fs::remove_dir_all(data).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(state).unwrap();
}

#[test]
fn random_flagship_and_like_are_saved() {
    use shokaku_core::wire::WireMessage;
    let Some(path) = common::rewrite_fixture(30, 1, true) else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = *snapshot.owned_ship_ids().iter().next().unwrap();
    let (_server, state, _, mut client) = common::start(&path, &snapshot);
    common::login(&mut client);
    let group = 987654;
    assert_eq!(
        Sc12205::decode(
            response(&mut client, 12204, &Cs12204 { flag: 1 }.encode_to_vec()).as_slice()
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        Sc12207::decode(
            response(&mut client, 12206, &Cs12206 { flag: 1 }.encode_to_vec()).as_slice()
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        Sc12209::decode(
            response(
                &mut client,
                12208,
                &Cs12208 {
                    ship_shadow_list: vec![Kvdata2 {
                        key: id,
                        value1: 0,
                        value2: 1
                    }]
                }
                .encode_to_vec()
            )
            .as_slice()
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        Sc17108::decode(
            response(
                &mut client,
                17107,
                &Cs17107 {
                    ship_group_id: group
                }
                .encode_to_vec()
            )
            .as_slice()
        )
        .unwrap()
        .result,
        0
    );
    let doc: serde_json::Value = serde_json::from_slice(&std::fs::read(&state).unwrap()).unwrap();
    assert_eq!(doc["random_flagship"]["ships"][0]["ship_id"], id);
    assert_eq!(doc["ship_likes"][0], group);
    let mut other = reconnect(&client);
    let frames = sync(&mut other);
    assert_eq!(
        WireMessage::parse(frame(&frames, 11003))
            .unwrap()
            .last_varint(41),
        Some(1)
    );
    let collection = WireMessage::parse(frame(&frames, 17001)).unwrap();
    let ship = collection
        .repeated(3)
        .filter_map(|v| v.as_bytes())
        .filter_map(WireMessage::parse)
        .find(|s| s.last_varint(1) == Some(u64::from(group)))
        .unwrap();
    assert_eq!(ship.last_varint(3), Some(1));
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(state).unwrap();
}
