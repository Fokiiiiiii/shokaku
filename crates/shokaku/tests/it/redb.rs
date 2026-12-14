use crate::{common, support};
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    protocol::{Frame, read_frame},
    wire::WireMessage,
};
use std::{fs, net::TcpStream};

#[test]
#[ignore = "requires an external legacy state, snapshot and login trace"]
fn real_legacy_login_matches_after_redb_restart() {
    use shokaku::{
        network::router::{Ctx, FixedClock},
        player::{
            document::PlayerDocument, gamedata::GameData, rename::RenameRules, state::PlayerState,
        },
    };
    use std::io::{BufRead, BufReader};

    #[derive(serde::Deserialize)]
    struct Trace {
        dir: String,
        peer: String,
        packet_id: u16,
        packet_index: u16,
        payload_hex: String,
    }
    let input = |name: &str| std::env::var_os(name).unwrap_or_else(|| panic!("{name} is required"));
    let decode_hex = |hex: &str| {
        assert!(hex.len().is_multiple_of(2), "invalid trace payload");
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("invalid trace payload"))
            .collect()
    };
    let legacy = input("SHOKAKU_REAL_LEGACY");
    let original: PlayerDocument = serde_json::from_reader(fs::File::open(&legacy).unwrap())
        .unwrap_or_else(|_| panic!("invalid legacy state"));
    let id = original.account_id;
    let region = Region::parse(&original.region).unwrap();
    let snapshot = Snapshot::load(input("SHOKAKU_REAL_SNAPSHOT"), region, id).unwrap();
    let mut last = None;
    let mut pending: Option<(Trace, Vec<Frame>)> = None;
    for line in BufReader::new(fs::File::open(input("SHOKAKU_REAL_TRACE")).unwrap()).lines() {
        let row: Trace = serde_json::from_str(&line.unwrap()).expect("invalid trace record");
        if row.dir == "in" && row.packet_id == 11001 {
            pending = Some((row, Vec::new()));
        } else if let Some((req, frames)) = &mut pending
            && row.dir == "out"
            && row.peer == req.peer
            && row.packet_index == req.packet_index
        {
            let done = row.packet_id == 11002;
            frames.push(Frame {
                packet_id: row.packet_id,
                packet_index: row.packet_index,
                marker: 0,
                payload: decode_hex(&row.payload_hex),
            });
            if done {
                last = pending.take();
            }
        }
    }
    let (request, expected) = last.expect("no complete legacy login in trace");
    let request = Frame {
        packet_id: 11001,
        packet_index: request.packet_index,
        marker: 0,
        payload: decode_hex(&request.payload_hex),
    };
    let now = WireMessage::parse(&expected[0].payload)
        .unwrap()
        .last_varint(1)
        .unwrap() as u32;
    let data = GameData::load(input("SHOKAKU_TEST_GAMEDATA")).unwrap();
    let data = Some(&data);
    let dir = support::temp_dir();
    let path = dir.join("legacy.json");
    fs::copy(legacy, &path).unwrap();
    let open = |seed: Option<&Snapshot>| {
        PlayerState::load_prepared(
            &path,
            region,
            snapshot.authenticated_profile(id).unwrap(),
            snapshot.owned_ship_ids(),
            snapshot.fleet_groups().as_deref(),
            seed,
            |doc| doc.configure_account(None, data),
        )
        .unwrap()
    };
    drop(open(Some(&snapshot)));
    fs::remove_file(&path).unwrap();
    let state = open(None);
    let shokaku::login::tables::Source::Saved(mut snapshot) = state.login_source(region).unwrap()
    else {
        panic!("missing redb login source");
    };
    snapshot.set_gm(std::env::var_os("SHOKAKU_GM").is_none_or(|value| value != "0"));
    let ctx = Ctx {
        snapshot: Some(&snapshot),
        player_state: Some(&state),
        gamedata: data,
        grant: None,
        clock: &FixedClock(now),
    };
    shokaku::shop::charge::deliver_month_rewards(&ctx, id);
    shokaku::operations::commission_run::refresh_for_login(&ctx, id).unwrap();
    shokaku::backyard::pop::seed_for_login(&ctx, id).unwrap();
    let actual = state
        .read(Some(id), |doc| {
            shokaku::login::projection::sync(
                &snapshot,
                id,
                &request,
                doc,
                now,
                None,
                &RenameRules::from_gamedata(data),
                data,
            )
        })
        .flatten()
        .expect("could not project redb login");
    let mut reader = actual.as_slice();
    let mut failures = Vec::new();
    for old in &expected {
        let Some(new) = read_frame(&mut reader).unwrap() else {
            panic!("redb login ended before packet {}", old.packet_id);
        };
        assert_eq!(
            (new.packet_id, new.packet_index),
            (old.packet_id, old.packet_index)
        );
        if new.payload != old.payload {
            failures.push((old.packet_id, old.payload.len(), new.payload.len()));
        }
    }
    assert!(reader.is_empty(), "redb login has additional frames");
    assert!(
        failures.is_empty(),
        "packet ID and legacy/redb payload sizes: {failures:?}"
    );
}

fn sync(client: &mut TcpStream) -> Vec<Frame> {
    common::send(client, 11001, 5, &[8, 1]);
    let mut result = Vec::new();
    loop {
        let frame = read_frame(client).unwrap().unwrap();
        let last = frame.packet_id == 11002;
        assert_eq!(frame.packet_index, 5);
        result.push(frame);
        if last {
            return result;
        }
    }
}

#[test]
fn changed_ship_and_login_order_survive_without_either_import_file() {
    restart_case(false);
}

#[test]
fn retired_ship_in_extra_frame_and_weekly_tasks_survive_restart() {
    restart_case(true);
}

fn restart_case(split: bool) {
    let Some(input) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = support::temp_dir().join("captured.frames");
    let captured = fs::read(input).unwrap();
    let mut reader = captured.as_slice();
    let mut original = Vec::new();
    while let Some(mut frame) = read_frame(&mut reader).unwrap() {
        if split && frame.packet_id == 12010 {
            original.extend(
                shokaku::protocol::encode_frame(12010, frame.packet_index, &frame.payload).unwrap(),
            );
            let mut ships = WireMessage::default();
            let mut retired = WireMessage::default();
            retired.set_varint(1, 999980);
            retired.set_varint(2, 101011);
            ships.fields.push(shokaku::wire::WireField {
                tag: 1,
                value: shokaku::wire::WireValue::LengthDelimited(retired.encode()),
            });
            frame.payload = ships.encode();
        }
        if split && frame.packet_id == 11002 {
            let mut end = WireMessage::parse(&frame.payload).unwrap();
            end.set_varint(3, end.last_varint(3).unwrap() + 1);
            frame.payload = end.encode();
        }
        if split && frame.packet_id == 20101 {
            use shokaku::proto::{Sc20101, WeeklyInfo, WeeklyTask};
            frame.payload = Sc20101 {
                info: WeeklyInfo {
                    task: vec![
                        WeeklyTask {
                            id: 92,
                            progress: 3,
                        },
                        WeeklyTask {
                            id: 71,
                            progress: 5,
                        },
                    ],
                    pt: 33,
                    reward_lv: 2,
                },
            }
            .encode_to_vec();
        }
        if frame.packet_id == 20201 {
            use shokaku::proto::{ActTask, ActTaskInitList, Sc20201};
            frame.payload = Sc20201 {
                info: vec![ActTaskInitList {
                    act_id: 712,
                    tasks: vec![
                        ActTask {
                            id: 94,
                            progress: 2,
                        },
                        ActTask {
                            id: 11,
                            progress: 1,
                        },
                    ],
                    finish_ids: vec![73],
                }],
            }
            .encode_to_vec();
        }
        if frame.packet_id == 14001 {
            let mut bag = shokaku::proto::Sc14001::decode(frame.payload.as_slice()).unwrap();
            bag.spweapon_list.push(shokaku::proto::Spweaponinfo {
                id: 981001,
                template_id: 1010100,
                ..Default::default()
            });
            frame.payload = bag.encode_to_vec();
        }
        original.extend(
            shokaku::protocol::encode_frame(frame.packet_id, frame.packet_index, &frame.payload)
                .unwrap(),
        );
    }
    fs::write(&path, &original).unwrap();
    let mut snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    snapshot.set_gm(std::env::var_os("SHOKAKU_GM").is_none_or(|value| value != "0"));
    let id = snapshot.authenticated_profile(190001).unwrap().commander_id;
    let state = support::temp_dir().join("player.json");
    let mut legacy = serde_json::to_value(shokaku::player::document::PlayerDocument {
        region: "JP".into(),
        account_id: 190001,
        commander_id: id,
        ..Default::default()
    })
    .unwrap();
    legacy["inventory"] = serde_json::json!({"deltas":[{"kind":"Item","id":51001,"amount":7}]});
    let skin = 999991;
    let base_count = shokaku::proto::Sc14101::decode(snapshot.payload(14101).unwrap())
        .unwrap()
        .equip_skin_list
        .into_iter()
        .find(|row| row.id == skin)
        .map_or(0, |row| row.count);
    legacy["commander"] = serde_json::json!({"name":"RedbCaptain","renamed_at":0});
    legacy["equipment_skin_deltas"] = serde_json::json!({skin.to_string():3});
    legacy["equipment_inventory_deltas"] = serde_json::json!({"999981":4,"999982":3});
    legacy["chapter_auto_records"] = serde_json::json!({"999984":41});
    legacy["equipment"] = serde_json::json!({"counts":{"999982":2}});
    legacy["activity_task_progress"] =
        serde_json::json!({"entries":{"712":{"11":7}}, "finished":{"712":[94]}});
    if !split {
        let ship = shokaku::proto::Shipinfo {
            id: 999979,
            template_id: 101011,
            ..Default::default()
        };
        legacy["regular_build_exchange_ships"] =
            serde_json::json!({"999979": ship.encode_to_vec()});
        let mut extra = ship;
        extra.id = 999978;
        legacy["support_shop"] = serde_json::json!({"ships":{"999978":extra.encode_to_vec()}});
        extra.id = 999977;
        legacy["technology_research"] = serde_json::json!({"tech_id":0,"refresh_id":0,"finish_time":0,"unlocked_blueprint_ships":{"10101":extra.encode_to_vec()}});
    }
    if split {
        legacy["retired_ships"] = serde_json::json!([999980]);
        legacy["collection_awards"] = serde_json::json!({"999985":3});
        legacy["ship_collection"] = serde_json::json!({"awards":{"999986":3}});
    }
    legacy["tasks"] =
        serde_json::json!({"entries":{"999983":{"progress":3,"accept_time":11,"submit_time":0}}});
    fs::write(&state, serde_json::to_vec(&legacy).unwrap()).unwrap();
    let (server, unauth, mut client) = common::launch(&path, &state, None);
    let old = fs::read(&state).unwrap();
    common::login(&mut client);
    common::send(&mut client, 12022, 3, &[8, 1, 16, 1]);
    assert_eq!(read_frame(&mut client).unwrap().unwrap().payload, [8, 0]);
    common::send(&mut client, 11401, 4, &[8, 37]);
    let room = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(room.packet_id, 11402);
    assert_eq!(
        shokaku::proto::Sc11402::decode(room.payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let before = sync(&mut client);
    let mut old_doc: shokaku::player::document::PlayerDocument =
        serde_json::from_value(legacy).unwrap();
    old_doc.ship_locks.insert(1, true);
    old_doc.chat_room_id = Some(37);
    let request = Frame {
        packet_id: 11001,
        marker: 0,
        packet_index: 5,
        payload: vec![8, 1],
    };
    let now = WireMessage::parse(&before[0].payload)
        .unwrap()
        .last_varint(1)
        .unwrap() as u32;
    let expected =
        shokaku::login::projection::project(&snapshot, 190001, &request, &old_doc, now).unwrap();
    let mut expected = expected.as_slice();
    for actual in &before {
        let frame = read_frame(&mut expected).unwrap().unwrap();
        assert_eq!(frame.packet_id, actual.packet_id);
        assert_eq!(actual.payload, frame.payload, "legacy {}", actual.packet_id);
    }
    assert!(expected.is_empty());
    assert_eq!(
        WireMessage::parse(
            &before
                .iter()
                .find(|f| f.packet_id == 12001)
                .unwrap()
                .payload
        )
        .unwrap()
        .repeated(1)
        .map(|v| WireMessage::parse(v.as_bytes().unwrap()).unwrap())
        .find(|ship| ship.last_varint(1) == Some(1))
        .unwrap()
        .last_varint(8),
        Some(1)
    );
    drop((server, unauth, client));
    let tables = shokaku::player::database::dump_file(&state.with_extension("redb")).unwrap();
    let retained: Vec<_> = tables["login_order"]["frames"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| !p["fields"].as_array().unwrap().is_empty())
        .map(|p| p["id"].as_u64().unwrap())
        .filter(|id| !matches!(id, 11015 | 63315 | 11752 | 12031 | 11300 | 20202..=20204))
        .collect();
    assert!(
        retained.is_empty(),
        "mutable login inputs still stored: {retained:?}"
    );
    assert_eq!(tables["chapter_best_times"]["999984"], 41);
    assert!(!tables.contains_key("login_items"));
    assert!(!tables.contains_key("login_collection"));
    assert!(!tables.contains_key("login_equipment"));
    assert!(!tables.contains_key("equipment_inventory_deltas"));
    assert!(!tables.contains_key("equipment"));
    assert_eq!(tables["equipment_current"]["999981"], 4);
    assert_eq!(tables["equipment_current"]["999982"], 2);
    assert_eq!(tables["tasks_current"]["999983"]["progress"], 3);
    assert!(!tables.contains_key("spweapons"));
    assert_eq!(tables["spweapon_owners"]["981001"], 0);
    let body: Vec<u8> =
        serde_json::from_value(tables["spweapons_current"]["981001"].clone()).unwrap();
    assert_eq!(
        shokaku::proto::Spweaponinfo::decode(body.as_slice())
            .unwrap()
            .template_id,
        1010100
    );
    assert!(
        tables["login_packets"]
            .as_object()
            .unwrap()
            .keys()
            .all(|k| !k.starts_with("20001:"))
    );
    let bag = shokaku::proto::Sc14001::decode(
        before
            .iter()
            .find(|f| f.packet_id == 14001)
            .unwrap()
            .payload
            .as_slice(),
    )
    .unwrap();
    for (id, count) in [(999981, 4), (999982, 2)] {
        assert_eq!(
            bag.equip_list.iter().find(|v| v.id == id).unwrap().count,
            count
        );
    }
    let tasks = shokaku::proto::Sc20001::decode(
        before
            .iter()
            .find(|f| f.packet_id == 20001)
            .unwrap()
            .payload
            .as_slice(),
    )
    .unwrap();
    assert_eq!(
        tasks.info.iter().find(|v| v.id == 999983).unwrap().progress,
        3
    );
    assert!(!tables.contains_key("login_ships"));
    if !split {
        assert_eq!(tables["ships_current"]["999979"]["origin"], "Build");
        assert_eq!(tables["ships_current"]["999978"]["origin"], "Reward");
        assert_eq!(tables["ships_current"]["999977"]["origin"], "Research");
        let first = before.iter().find(|f| f.packet_id == 12001).unwrap();
        let ids: Vec<_> = WireMessage::parse(&first.payload)
            .unwrap()
            .repeated(1)
            .map(|v| {
                WireMessage::parse(v.as_bytes().unwrap())
                    .unwrap()
                    .last_varint(1)
                    .unwrap()
            })
            .collect();
        assert!(ids.ends_with(&[999977, 999979, 999978]));
        assert!(!tables.contains_key("regular_build_exchange_ships"));
    }
    assert_eq!(
        tables["activity_task_progress"]["value"]["entries"]["712"]["11"],
        7
    );
    assert_eq!(
        tables["activity_task_progress"]["value"]["finished"]["712"],
        serde_json::json!([73, 94])
    );
    assert!(
        tables["login_packets"]
            .as_object()
            .unwrap()
            .keys()
            .all(|key| !key.starts_with("20201:") && !key.starts_with("13000:"))
    );
    assert!(!tables.contains_key("ship_locks"));
    assert!(!tables.contains_key("collection_awards"));
    if split {
        let award_bytes: Vec<u8> =
            serde_json::from_value(tables["collection_awards_current"]["999985"]["bytes"].clone())
                .unwrap();
        let award = shokaku::proto::ShipStatisticsAward::decode(award_bytes.as_slice()).unwrap();
        assert_eq!((award.id, award.award_index), (999985, vec![1, 2, 3]));
        let extra: Vec<u8> =
            serde_json::from_value(tables["collection_awards_current"]["999986"]["bytes"].clone())
                .unwrap();
        assert_eq!(
            shokaku::proto::ShipStatisticsAward::decode(extra.as_slice())
                .unwrap()
                .award_index,
            [3]
        );
        assert!(tables["ship_collection"]["value"].get("awards").is_none());
        assert!(tables["ships_current"].get("999980").is_none());
        assert_eq!(tables["tasks"]["value"]["weekly"]["tasks"]["92"], 3);
        assert!(
            tables["login_packets"]
                .as_object()
                .unwrap()
                .keys()
                .all(|k| !k.starts_with("20101:"))
        );
    }
    let ship: Vec<u8> =
        serde_json::from_value(tables["ships_current"]["1"]["body"].clone()).unwrap();
    assert_eq!(WireMessage::parse(&ship).unwrap().last_varint(8), Some(1));
    assert_eq!(tables["items_current"]["51001"], 7);
    assert_eq!(tables["commander"]["value"]["name"], "RedbCaptain");
    assert_eq!(tables["chat_room_id"]["value"], 37);
    let profile = WireMessage::parse(
        &before
            .iter()
            .find(|f| f.packet_id == 11003)
            .unwrap()
            .payload,
    )
    .unwrap();
    assert_eq!(profile.length_delimited(2), Some("RedbCaptain".as_bytes()));
    assert_eq!(profile.last_varint(19), Some(37));
    assert!(!tables.contains_key("inventory"));
    assert!(!tables.contains_key("equipment_skin_deltas"));
    assert!(
        tables["login_packets"]
            .as_object()
            .unwrap()
            .keys()
            .all(|key| !key.starts_with("14101:"))
    );
    let row: Vec<u8> =
        serde_json::from_value(tables["equipment_skins_current"][skin.to_string()].clone())
            .unwrap();
    assert_eq!(
        shokaku::proto::Equipskininfo::decode(row.as_slice())
            .unwrap()
            .count,
        base_count + 3
    );
    let skins = shokaku::proto::Sc14101::decode(
        before
            .iter()
            .find(|f| f.packet_id == 14101)
            .unwrap()
            .payload
            .as_slice(),
    )
    .unwrap();
    assert_eq!(
        skins
            .equip_skin_list
            .iter()
            .find(|row| row.id == skin)
            .unwrap()
            .count,
        base_count + 3
    );
    let bag = shokaku::proto::Sc15001::decode(
        before
            .iter()
            .find(|f| f.packet_id == 15001)
            .unwrap()
            .payload
            .as_slice(),
    )
    .unwrap();
    assert_eq!(
        bag.item_list
            .iter()
            .find(|row| row.id == 51001)
            .unwrap()
            .count,
        7
    );
    assert_eq!(fs::read(&state).unwrap(), old);
    assert_eq!(fs::read(&path).unwrap(), original);
    fs::remove_file(&state).unwrap();
    fs::remove_file(&path).unwrap();
    let (_server, _unauth, mut client) = if split {
        common::launch(&path, &state, None)
    } else {
        common::launch_from_redb(&state, None, None)
    };
    common::login(&mut client);
    let after = sync(&mut client);
    assert_eq!(before.len(), if split { 44 } else { 43 });
    if split {
        assert_eq!(before.iter().filter(|f| f.packet_id == 12010).count(), 2);
        assert!(
            before
                .iter()
                .rev()
                .find(|f| f.packet_id == 12010)
                .unwrap()
                .payload
                .is_empty()
        );
        for frames in [&before, &after] {
            let count = WireMessage::parse(&frames.last().unwrap().payload)
                .unwrap()
                .last_varint(3)
                .unwrap();
            assert_eq!(count, snapshot.owned_ship_ids().len() as u64 - 1);
        }
    }
    assert_eq!(after.len(), before.len());
    for (a, b) in before.iter().zip(&after) {
        assert_eq!(a.packet_id, b.packet_id);
        if !matches!(a.packet_id, 11000 | 11002) {
            assert_eq!(a.payload, b.payload, "{}", a.packet_id);
        } else {
            let without_time = |bytes: &[u8]| {
                let mut m = WireMessage::parse(bytes).unwrap();
                m.fields.retain(|f| f.tag != 1);
                m.encode()
            };
            assert_eq!(
                without_time(&a.payload),
                without_time(&b.payload),
                "{}",
                a.packet_id
            );
        }
    }
    assert!(!state.exists());
    assert!(!path.exists());
}

#[test]
fn chapter_rows_restore_progress_and_wire_order_after_an_update() {
    use shokaku::{
        chapter::rows,
        login::tables,
        player::{database, state::PlayerState},
        proto::Chapterinfo,
        wire::{WireMessage, WireValue},
    };
    let Some(input) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let baseline = Snapshot::load(input, Region::Jp, 190001).unwrap();
    let mut expected = WireMessage::parse(baseline.payload(13001).unwrap()).unwrap();
    let mut chapter = Chapterinfo {
        id: 999901,
        progress: 64,
        ..Default::default()
    };
    let state = support::temp_dir().join("chapters.redb");
    let account = PlayerState::load_account(
        &state,
        Region::Jp,
        baseline.authenticated_profile(190001).unwrap(),
        baseline.owned_ship_ids(),
        None,
        Some(&baseline),
        |_| Ok(()),
    )
    .unwrap();
    let changed = expected.fields.iter().find_map(|field| {
        (field.tag == 1).then_some(())?;
        Chapterinfo::decode(field.value.as_bytes()?).ok()
    });
    if let Some(row) = changed {
        chapter = row;
        chapter.progress = 100 - chapter.progress.min(100);
    }
    expected.fields.retain(|field| {
        field.tag != 1
            || field
                .value
                .as_bytes()
                .and_then(|b| Chapterinfo::decode(b).ok())
                .is_none_or(|r| r.id != chapter.id)
    });
    expected.fields.push(shokaku::wire::WireField {
        tag: 1,
        value: WireValue::LengthDelimited(chapter.encode_to_vec()),
    });
    account
        .write(Some(190001), |doc| {
            rows::save(doc, chapter.id, chapter.encode_to_vec());
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();
    drop(account);
    let dump = database::dump_file(&state).unwrap();
    assert!(!dump.contains_key("login_chapters"));
    assert!(!dump.contains_key("chapter_progress"));
    assert_eq!(
        dump["chapters_current"][chapter.id.to_string()],
        serde_json::json!(chapter.encode_to_vec())
    );
    let tables::Source::Saved(restored) = tables::source(&state, Region::Jp, 190001).unwrap()
    else {
        panic!("missing account")
    };
    assert_eq!(restored.payload(13001).unwrap(), expected.encode());
}

#[test]
fn previous_redb_upgrades_its_stored_activity_tasks_without_import_files() {
    use redb::{Database, ReadableTable, TableDefinition};
    use shokaku::{
        player::{database, state::PlayerState},
        proto::{ActTask, ActTaskInitList, Sc20201},
    };
    let Some(input) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let snapshot = Snapshot::load(input, Region::Jp, 190001).unwrap();
    let path = support::temp_dir().join("existing.redb");
    let open = |seed| {
        PlayerState::load_account(
            &path,
            Region::Jp,
            snapshot.authenticated_profile(190001).unwrap(),
            snapshot.owned_ship_ids(),
            None,
            seed,
            |_| Ok(()),
        )
        .unwrap()
    };
    drop(open(Some(&snapshot)));
    let db = Database::open(&path).unwrap();
    let tx = db.begin_write().unwrap();
    let def = |s: &'static str| TableDefinition::<&str, &[u8]>::new(s);
    tx.delete_table(def("account_rows_version")).unwrap();
    let bytes = Sc20201 {
        info: vec![ActTaskInitList {
            act_id: 72,
            tasks: vec![ActTask { id: 5, progress: 2 }],
            finish_ids: vec![],
        }],
    }
    .encode_to_vec();
    {
        let mut table = tx.open_table(def("login_order")).unwrap();
        let mut layout: Vec<serde_json::Value> =
            serde_json::from_slice(table.get("frames").unwrap().unwrap().value()).unwrap();
        let old_packet = layout.iter_mut().find(|p| p["id"] == 20201).unwrap();
        old_packet.as_object_mut().unwrap().remove("current");
        old_packet["fields"] = serde_json::json!([["login_packets", "20201:old"]]);
        table
            .insert("frames", serde_json::to_vec(&layout).unwrap().as_slice())
            .unwrap();
        tx.open_table(def("login_packets"))
            .unwrap()
            .insert("20201:old", serde_json::to_vec(&bytes).unwrap().as_slice())
            .unwrap();
        tx.open_table(def("activity_task_progress"))
            .unwrap()
            .insert("value", br#"{"entries":{"72":{"5":7}}}"#.as_slice())
            .unwrap();
    }
    tx.commit().unwrap();
    drop(db);
    fs::write(path.with_extension("json"), b"invalid external input").unwrap();
    for _ in 0..2 {
        drop(open(None));
        let rows = database::dump_file(&path).unwrap();
        assert_eq!(rows["account_rows_version"]["value"], 2);
        assert_eq!(
            rows["activity_task_progress"]["value"]["order"],
            serde_json::json!([[72, [5]]])
        );
        assert_eq!(
            rows["activity_task_progress"]["value"]["entries"]["72"]["5"],
            7
        );
        assert!(rows["login_packets"].get("20201:old").is_none());
    }
    assert_eq!(
        fs::read(path.with_extension("json")).unwrap(),
        b"invalid external input"
    );
}

#[test]
fn opaque_friend_frame_releases_its_payload_when_the_friend_list_is_saved() {
    use shokaku::{
        login::tables,
        player::{database, state::PlayerState},
    };
    let Some(input) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let source = fs::read(input).unwrap();
    let mut reader = source.as_slice();
    let mut captured = Vec::new();
    while let Some(mut frame) = read_frame(&mut reader).unwrap() {
        if frame.packet_id == 50000 {
            let mut wire = WireMessage::parse(&frame.payload).unwrap();
            wire.set_varint(90, 71);
            frame.payload = wire.encode();
        }
        captured.extend(
            shokaku::protocol::encode_frame(frame.packet_id, frame.packet_index, &frame.payload)
                .unwrap(),
        );
    }
    let dir = support::temp_dir();
    let path = dir.join("friend-source.frames");
    fs::write(&path, captured).unwrap();
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let db = dir.join("friend-current.redb");
    let state = PlayerState::load_account(
        &db,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
        None,
        Some(&snapshot),
        |_| Ok(()),
    )
    .unwrap();
    let keys = |tables: &shokaku::player::database::Fields| {
        tables["login_packets"]
            .as_object()
            .unwrap()
            .keys()
            .any(|k| k.starts_with("50000:"))
    };
    assert!(keys(&database::dump_file(&db).unwrap()));
    state
        .write(Some(190001), |doc| {
            doc.friend_social = Some(Default::default());
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();
    drop(state);
    fs::remove_file(path).unwrap();
    assert!(!keys(&database::dump_file(&db).unwrap()));
    let tables::Source::Saved(restored) = tables::source(&db, Region::Jp, 190001).unwrap() else {
        panic!("missing login")
    };
    assert_eq!(restored.payload(50000).unwrap(), &[] as &[u8]);
}
