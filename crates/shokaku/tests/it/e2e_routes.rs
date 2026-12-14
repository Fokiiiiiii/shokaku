use crate::common;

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
    let player_sync = Sc11003::decode(frame(&frames, 11003)).unwrap();
    assert_eq!(player_sync.name, "Newname");
    assert!(
        player_sync
            .cd_list
            .iter()
            .any(|cd| cd.key == 1 && cd.timestamp > 0)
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
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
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

#[test]
fn snapshot_cooldown_is_enforced_without_document_timestamp() {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as u32;
    let Some(path) = common::rewrite_fixture_custom(30, 1, true, |commander| {
        commander.cd_list.retain(|cd| cd.key != 1);
        commander.cd_list.push(Cooldown {
            key: 1,
            timestamp: now + 3600,
        });
    }) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state, _, mut client) = common::start(&path, &snapshot);
    common::login(&mut client);
    let before = crate::support::state::read(&state).unwrap();
    let req = Cs11007 {
        r#type: 1,
        name: "Newname".into(),
    };
    assert_eq!(
        Sc11008::decode(response(&mut client, 11007, &req.encode_to_vec()).as_slice())
            .unwrap()
            .result,
        1
    );
    assert_eq!(crate::support::state::read(&state).unwrap(), before);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(state).unwrap();
}

#[test]
fn saved_rename_cooldown_overrides_snapshot_on_reconnect() {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as u32;
    let Some(path) = common::rewrite_fixture_custom(30, 1, true, |commander| {
        commander.cd_list.retain(|cd| cd.key != 1);
        commander.cd_list.push(Cooldown {
            key: 1,
            timestamp: now + 3600,
        });
    }) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state, _, client) = common::start(&path, &snapshot);
    drop(client);
    drop(server);
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    doc["commander"] = serde_json::json!({"name": "Oldname", "renamed_at": now - 2_592_001});
    crate::support::state::write(&state, serde_json::to_vec(&doc).unwrap()).unwrap();
    let (_server, _, mut client) = common::launch(&path, &state, None);
    common::login(&mut client);
    let player = Sc11003::decode(frame(&sync(&mut client), 11003)).unwrap();
    assert!(
        player
            .cd_list
            .iter()
            .any(|cd| cd.key == 1 && cd.timestamp < now)
    );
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
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(state).unwrap();
}

#[test]
fn expired_snapshot_cooldown_allows_normal_rename() {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as u32;
    let Some(path) = common::rewrite_fixture_custom(30, 1, true, |commander| {
        commander.cd_list.retain(|cd| cd.key != 1);
        commander.cd_list.push(Cooldown {
            key: 1,
            timestamp: now.saturating_sub(3600),
        });
    }) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state, _, mut client) = common::start(&path, &snapshot);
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
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(state).unwrap();
}

#[test]
fn forced_rename_clears_snapshot_flag_on_reconnect() {
    let Some(path) = common::rewrite_fixture_custom(30, 1, true, |commander| {
        commander.flag_list.push(1_000_010);
    }) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state, _, mut client) = common::start(&path, &snapshot);
    common::login(&mut client);
    for bad_name in [
        "abc",
        "A name that is far too long",
        "Bad\nName",
        " Badname",
    ] {
        let before = crate::support::state::read(&state).unwrap();
        let invalid = Cs11007 {
            r#type: 2,
            name: bad_name.into(),
        };
        assert_eq!(
            Sc11008::decode(response(&mut client, 11007, &invalid.encode_to_vec()).as_slice())
                .unwrap()
                .result,
            1
        );
        assert_eq!(crate::support::state::read(&state).unwrap(), before);
    }
    let req = Cs11007 {
        r#type: 2,
        name: "Forcedname".into(),
    };
    assert_eq!(
        Sc11008::decode(response(&mut client, 11007, &req.encode_to_vec()).as_slice())
            .unwrap()
            .result,
        0
    );
    let mut other = reconnect(&client);
    let frames = sync(&mut other);
    let player_sync = Sc11003::decode(frame(&frames, 11003)).unwrap();
    assert_eq!(player_sync.name, "Forcedname");
    assert!(!player_sync.flag_list.contains(&1_000_010));
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(state).unwrap();
}

#[test]
fn paid_rename_preserves_cleared_forced_rename_flag() {
    let Some(path) = common::rewrite_fixture_custom(30, 1, true, |commander| {
        commander.flag_list.push(1_000_010);
    }) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state, _, mut client) = common::start(&path, &snapshot);
    common::login(&mut client);
    for (kind, name) in [(2, "Forcedname"), (1, "Paidname")] {
        let req = Cs11007 {
            r#type: kind,
            name: name.into(),
        };
        assert_eq!(
            Sc11008::decode(response(&mut client, 11007, &req.encode_to_vec()).as_slice())
                .unwrap()
                .result,
            0
        );
    }
    let mut other = reconnect(&client);
    let frames = sync(&mut other);
    let player = Sc11003::decode(frame(&frames, 11003)).unwrap();
    assert_eq!(player.name, "Paidname");
    assert!(!player.flag_list.contains(&1_000_010));
    let req = Cs11007 {
        r#type: 2,
        name: "Anothername".into(),
    };
    assert_eq!(
        Sc11008::decode(response(&mut other, 11007, &req.encode_to_vec()).as_slice())
            .unwrap()
            .result,
        1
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
    let before = crate::support::state::read(&state).unwrap();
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
    assert_eq!(crate::support::state::read(&state).unwrap(), before);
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
fn idol_link_ship_rename_is_rejected_only_when_gamedata_identifies_nationality_107() {
    let Some(path) = common::rewrite_fixture(30, 1, true) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = *snapshot.owned_ship_ids().iter().next().unwrap();
    let data = common::gamedata_dir_with_ship_nationality(107);
    let (first, state, _, client) = common::start(&path, &snapshot);
    drop(client);
    drop(first);
    let (second, _, mut client) = common::launch(&path, &state, Some(&data));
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
    drop(client);
    drop(second);
    let (_server, _, mut client) = common::launch(&path, &state, None);
    common::login(&mut client);
    assert_eq!(
        Sc12035::decode(response(&mut client, 12034, &req.encode_to_vec()).as_slice())
            .unwrap()
            .result,
        0
    );
    std::fs::remove_dir_all(data).unwrap();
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
    assert!(counts.ship_count_list.is_empty());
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
fn empty_ship_lock_request_succeeds_without_creating_lock_state() {
    let Some(path) = common::rewrite_fixture(30, 1, true) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state, _, mut client) = common::start(&path, &snapshot);
    common::login(&mut client);
    let req = Cs12022 {
        ship_id_list: vec![],
        is_locked: 1,
    };
    assert_eq!(
        Sc12023::decode(response(&mut client, 12022, &req.encode_to_vec()).as_slice())
            .unwrap()
            .result,
        0
    );
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    assert!(doc.get("ship_locks").is_none());
    common::rejection_or_silence(
        &mut client,
        12022,
        &Cs12022 {
            ship_id_list: vec![0],
            is_locked: 1,
        }
        .encode_to_vec(),
    );
    common::rejection_or_silence(
        &mut client,
        12022,
        &Cs12022 {
            ship_id_list: vec![],
            is_locked: 2,
        }
        .encode_to_vec(),
    );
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
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    assert_eq!(doc["random_flagship"]["ships"][0]["ship_id"], id);
    let row: Vec<u8> =
        serde_json::from_value(doc["collection_groups"][group.to_string()]["bytes"].clone())
            .unwrap();
    let liked = WireMessage::parse(&row).unwrap();
    assert_eq!(liked.last_varint(1), Some(u64::from(group)));
    assert_eq!(liked.last_varint(3), Some(1));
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

#[test]
fn random_flagship_remove_repairs_stale_entries_and_unowned_add_is_rejected() {
    let Some(path) = common::rewrite_fixture(30, 1, true) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state, _, mut client) = common::start(&path, &snapshot);
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    doc["random_flagship"] = serde_json::json!({
        "enabled": false,
        "mode": 1,
        "ships": [{"ship_id": 999999, "shadow": 0}]
    });
    crate::support::state::write(&state, serde_json::to_vec(&doc).unwrap()).unwrap();
    common::login(&mut client);
    let remove = Cs12208 {
        ship_shadow_list: vec![Kvdata2 {
            key: 999998,
            value1: 0,
            value2: 0,
        }],
    };
    assert_eq!(
        Sc12209::decode(response(&mut client, 12208, &remove.encode_to_vec()).as_slice())
            .unwrap()
            .result,
        0
    );
    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    assert!(
        saved["random_flagship"]["ships"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let add = Cs12208 {
        ship_shadow_list: vec![Kvdata2 {
            key: 999999,
            value1: 0,
            value2: 1,
        }],
    };
    assert_eq!(
        Sc12209::decode(response(&mut client, 12208, &add.encode_to_vec()).as_slice())
            .unwrap()
            .result,
        1
    );
    let after: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    assert!(
        after["random_flagship"]["ships"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(state).unwrap();
}

#[test]
fn audit_s60_trophy_unlocks_next_rank_and_survives_restart() {
    let Some(path) = common::rewrite_fixture(30, 1, false) else {
        return;
    };
    let bytes = std::fs::read(&path).unwrap();
    let mut input = bytes.as_slice();
    let mut output = Vec::new();
    let id = 10031;
    let next_id = 10032;
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("medal_template.json"),
        r#"{
            "10031":{"target_type":141,"target_id":"5","target_num":1,"count_inherit":10032,"next":10032},
            "10032":{"target_type":141,"target_id":"5","target_num":3,"count_inherit":0,"next":0}
        }"#,
    ).unwrap();
    while let Some(mut frame) = read_frame(&mut input).unwrap() {
        if frame.packet_id == 17001 {
            let mut collection = Sc17001::decode(frame.payload.as_slice()).unwrap();
            collection.finish_list.retain(|entry| *entry != id);
            collection
                .progress_list
                .retain(|entry| ![id, next_id].contains(&entry.id));
            collection.progress_list.push(AchievementInfo {
                id,
                progress: 2,
                timestamp: 0,
            });
            frame.payload = collection.encode_to_vec();
        }
        output.extend(
            shokaku::protocol::encode_frame(frame.packet_id, frame.packet_index, &frame.payload)
                .unwrap(),
        );
    }
    std::fs::write(&path, output).unwrap();
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state, _, _) = common::start(&path, &snapshot);
    drop(server);
    let (server, _, mut client) = common::launch(&path, &state, Some(&data));
    common::login(&mut client);
    let request = Cs17301 { id }.encode_to_vec();
    let claimed = Sc17302::decode(response(&mut client, 17301, &request).as_slice()).unwrap();
    assert_eq!(claimed.result, 0);
    let timestamp = claimed.timestamp.unwrap();
    let next = AchievementInfo {
        id: next_id,
        progress: 2,
        timestamp: 0,
    };
    assert_eq!(claimed.next, vec![next.clone()]);
    drop((client, server));

    let (server, _, mut client) = common::launch(&path, &state, Some(&data));
    common::login(&mut client);
    let frames = sync(&mut client);
    let collection = Sc17001::decode(frame(&frames, 17001)).unwrap();
    assert_eq!(
        collection.progress_list.iter().find(|medal| medal.id == id),
        Some(&AchievementInfo {
            id,
            progress: 2,
            timestamp
        })
    );
    assert!(collection.progress_list.contains(&next));
    assert_ne!(
        Sc17302::decode(
            response(&mut client, 17301, &Cs17301 { id: next_id }.encode_to_vec()).as_slice()
        )
        .unwrap()
        .result,
        0
    );
    assert_ne!(
        Sc17302::decode(response(&mut client, 17301, &request).as_slice())
            .unwrap()
            .result,
        0
    );
    drop((client, server));
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(&state).unwrap();
    std::fs::remove_file(state.with_extension("redb.lock")).unwrap();
}

#[test]
fn like_push_reconnect_and_unknown_group() {
    let Some(path) = common::rewrite_fixture(30, 1, true) else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let initial = Sc17001::decode(snapshot.payload(17001).unwrap()).unwrap();
    let original = initial
        .ship_info_list
        .iter()
        .find(|g| g.id == 987654)
        .unwrap();
    let (server, state, _, mut client) = common::start(&path, &snapshot);
    common::login(&mut client);
    for _ in 0..2 {
        let payload = response(
            &mut client,
            17107,
            &Cs17107 {
                ship_group_id: original.id,
            }
            .encode_to_vec(),
        );
        assert_eq!(Sc17108::decode(payload.as_slice()).unwrap().result, 0);
        let push = read_frame(&mut client).unwrap().unwrap();
        assert_eq!((push.packet_id, push.packet_index), (17004, 0));
        let info = Sc17004::decode(push.payload.as_slice()).unwrap().ship_info;
        assert_eq!(info.heart_flag, 1);
        assert_eq!(
            info.heart_count,
            original.heart_count + u32::from(original.heart_flag == 0)
        );
    }
    let before = crate::support::state::read(&state).unwrap();
    let payload = response(
        &mut client,
        17107,
        &Cs17107 {
            ship_group_id: u32::MAX,
        }
        .encode_to_vec(),
    );
    assert_eq!(Sc17108::decode(payload.as_slice()).unwrap().result, 1);
    assert_eq!(crate::support::state::read(&state).unwrap(), before);
    client
        .set_read_timeout(Some(Duration::from_millis(150)))
        .unwrap();
    assert!(read_frame(&mut client).is_err());
    drop(client);
    drop(server);
    let (_server, _, mut client) = common::launch(&path, &state, None);
    common::login(&mut client);
    let frames = sync(&mut client);
    let collection = Sc17001::decode(frame(&frames, 17001)).unwrap();
    assert_eq!(
        collection
            .ship_info_list
            .iter()
            .find(|g| g.id == original.id)
            .unwrap()
            .heart_flag,
        1
    );
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(state).unwrap();
}
