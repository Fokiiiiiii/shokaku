use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn audit_challenge_uses_second_lap_and_monthly_fleet() {
    use shokaku::{
        chapter::battle_packets::{battle_begin, battle_finish},
        network::router::{Commander, Ctx, FixedClock},
        player::{gamedata::GameData, state::PlayerState},
        wire::{WireField, WireMessage, WireValue},
    };
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let player =
        PlayerState::load(&state_path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    let id = *snapshot.owned_ship_ids().iter().next().unwrap();
    let dir = common::gamedata_dir();
    for (table, rows) in [
        (
            "activity_event_challenge",
            r#"{"1":{"infinite_stage":[[[10004,10009,10010,10007,10001],[10005,10004,10002,10006,10003]]]}}"#,
        ),
        (
            "expedition_challenge_template",
            r#"{"10004":{"dungeon_id":5012,"challenge":10000},"10005":{"dungeon_id":5013,"challenge":10000}}"#,
        ),
        (
            "constellation_challenge_month",
            r#"{"11":{"stage":[10001]}}"#,
        ),
        (
            "expedition_constellation_challenge_template",
            r#"{"10001":{"dungeon_id":9911}}"#,
        ),
    ] {
        std::fs::write(dir.join(format!("{table}.json")), rows).unwrap();
    }
    let data = GameData::load(&dir).unwrap();
    let clock = FixedClock(1_795_446_000);
    let ctx = Ctx {
        player_state: Some(&player),
        grant: None,
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &clock,
    };
    let commander = Commander(profile.commander_id);
    let mut group = WireMessage::default();
    group.set_varint(1, 102);
    group.fields.push(WireField {
        tag: 3,
        value: WireValue::Varint(u64::from(id)),
    });
    assert!(matches!(
        player.write(Some(commander.0), |doc| {
            doc.fleet_groups = Some(vec![group.encode()]);
            doc.challenge2 = Some(serde_json::from_value(serde_json::json!({
            "runs": [{"activity_id":900001,"mode":1,"groups":[{"id":2,"ships":[id]}],"cleared":5}]
        })).unwrap());
            Ok::<_, ()>(())
        }),
        Some(Ok(()))
    ));

    for (system, stage, ship, expected) in [
        (6, 5012, id, 1),
        (6, 5013, id, 0),
        (14, 9912, id, 1),
        (14, 9911, id.saturating_add(1), 1),
        (14, 9911, id, 0),
    ] {
        let opened = battle_begin(
            &ctx,
            commander,
            Cs40001 {
                system,
                data: stage,
                ship_id_list: vec![ship],
                data2: if system == 6 { vec![6, 1] } else { Vec::new() },
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(opened.result, expected);
        assert_eq!(opened.key.is_some(), expected == 0);
    }
    let result = Cs40003 {
        system: 14,
        data: 9911,
        score: Some(4),
        total_time: 20,
        ..Default::default()
    };
    assert_eq!(
        battle_finish(&ctx, commander, result.clone())
            .unwrap()
            .result,
        0
    );
    assert_ne!(battle_finish(&ctx, commander, result).unwrap().result, 0);
    drop(player);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn audit_activity_ranking_supplies_saved_numbers_and_rank_display() {
    let Some(path) = common::rewrite_fixture_custom(30, 1, false, |profile| {
        profile.display = Some(Displayinfo {
            icon: 106011,
            ..Default::default()
        });
    }) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let dir = common::gamedata_dir();
    std::fs::write(
        dir.join("activity_template.json"),
        r#"{"5912":{"type":60},"990013":{"type":801}}"#,
    )
    .unwrap();
    let mut state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    state["activity_permanent"] = serde_json::json!({"rerun_activities": {
        "5912": Activityinfo {id: 5912, stop_time: u32::MAX, data1_list: vec![7, 3], ..Default::default()}.encode_to_vec(),
        "990013": Activityinfo {id: 990013, stop_time: u32::MAX, data1: Some(350), ..Default::default()}.encode_to_vec()
    }});
    crate::support::state::write(&state_path, state.to_string()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&dir));
    common::login(&mut auth);
    common::send(
        &mut auth,
        11202,
        1,
        &Cs11202 {
            activity_id: 5912,
            cmd: 6,
            ..Default::default()
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(frame.packet_id, 11203);
    let replies = Sc11203::decode(frame.payload.as_slice()).unwrap();
    assert_eq!((replies.result, replies.number), (0, vec![7, 3]));
    common::send(
        &mut auth,
        23025,
        2,
        &Cs23025 { game_type: 101 }.encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(frame.packet_id, 23026);
    let ranking = Sc23026::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(ranking.rank_list.len(), 1);
    assert_eq!(ranking.rank_list[0].score, 350);
    assert_eq!(
        ranking.rank_list[0].player.display.as_ref().unwrap().icon,
        106011
    );
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn tcp_feature_routes() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    let id = *snapshot.owned_ship_ids().iter().next().unwrap();
    let cases: Vec<(u16, Vec<u8>)> = vec![
        (
            12202,
            Cs12202 {
                ship_id: id,
                skin_id: 0,
                skin_shadow: 0,
            }
            .encode_to_vec(),
        ),
        (12204, Cs12204 { flag: 0 }.encode_to_vec()),
        (12206, Cs12206 { flag: 1 }.encode_to_vec()),
        (
            12208,
            Cs12208 {
                ship_shadow_list: vec![Kvdata2 {
                    key: id,
                    value1: 0,
                    value2: 1,
                }],
            }
            .encode_to_vec(),
        ),
        (17107, Cs17107 { ship_group_id: 1 }.encode_to_vec()),
        (11800, Cs11800 { r#type: 0 }.encode_to_vec()),
        (
            12212,
            Cs12212 {
                ship_id_list: vec![1],
            }
            .encode_to_vec(),
        ),
        (
            11007,
            Cs11007 {
                r#type: 1,
                name: "NewName".into(),
            }
            .encode_to_vec(),
        ),
    ];
    for (packet, payload) in &cases {
        common::rejection_or_silence(&mut unauth, *packet, payload);
    }
    common::login(&mut auth);
    for packet in [12202, 12204, 12206, 17107, 11800, 11007] {
        common::rejection_or_silence(&mut auth, packet, &[]);
    }
    common::rejection_or_silence(&mut auth, 12208, &[10, 2, 8, 1]);
    for (packet, payload) in cases {
        common::send(&mut auth, packet, 42, &payload);
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!((frame.packet_id, frame.packet_index), (packet + 1, 42));
        match packet {
            12202 => assert_eq!(Sc12203::decode(frame.payload.as_slice()).unwrap().result, 0),
            12204 => assert_eq!(Sc12205::decode(frame.payload.as_slice()).unwrap().result, 0),
            12206 => assert_eq!(Sc12207::decode(frame.payload.as_slice()).unwrap().result, 0),
            12208 => assert_eq!(Sc12209::decode(frame.payload.as_slice()).unwrap().result, 0),
            17107 => {
                assert_eq!(Sc17108::decode(frame.payload.as_slice()).unwrap().result, 0);
                let push = read_frame(&mut auth).unwrap().unwrap();
                assert_eq!(push.packet_id, 17004);
            }
            11800 => assert_eq!(
                Sc11801::decode(frame.payload.as_slice())
                    .unwrap()
                    .ship_count as usize,
                snapshot.owned_ship_ids().len()
            ),
            12212 => {
                Sc12213::decode(frame.payload.as_slice()).unwrap();
            }
            11007 => assert_eq!(Sc11008::decode(frame.payload.as_slice()).unwrap().result, 1),
            _ => unreachable!(),
        }
    }
    for request in [
        Cs12202 {
            ship_id: u32::MAX,
            skin_id: 0,
            skin_shadow: 0,
        },
        Cs12202 {
            ship_id: id,
            skin_id: 1,
            skin_shadow: 0,
        },
    ] {
        common::send(&mut auth, 12202, 43, &request.encode_to_vec());
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(Sc12203::decode(frame.payload.as_slice()).unwrap().result, 1);
    }
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let player: shokaku::player::document::PlayerDocument =
        serde_json::from_value(doc.clone()).unwrap();
    assert_eq!(player.saved_skin(id).unwrap().skin_id, 0);
    assert_eq!(doc["ship_likes"][0], 1);
    assert_eq!(doc["random_flagship"]["ships"][0]["ship_id"], id);
    let name = Sc11003::decode(snapshot.payload(11003).unwrap())
        .unwrap()
        .name;
    assert_eq!(
        doc["commander"],
        serde_json::json!({"name":name,"renamed_at":0})
    );
    assert!(doc.get("inventory").is_none());
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn tcp_minigame_shop_flush_and_feast_data_reply() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    common::rejection_or_silence(&mut unauth, 26154, &Cs26154 { r#type: 0 }.encode_to_vec());
    common::rejection_or_silence(&mut unauth, 26156, &Cs26156 { act_id: 1 }.encode_to_vec());
    common::login(&mut auth);

    common::send(&mut auth, 26154, 81, &Cs26154 { r#type: 0 }.encode_to_vec());
    let flush = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((flush.packet_id, flush.packet_index), (26155, 81));
    let flush = Sc26155::decode(flush.payload.as_slice()).unwrap();
    assert_eq!(flush.result, 0);
    assert_eq!(flush.next_flash_time.len(), 1);
    assert!(flush.next_flash_time[0] > 0);

    common::send(&mut auth, 26156, 82, &Cs26156 { act_id: 1 }.encode_to_vec());
    let feast = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((feast.packet_id, feast.packet_index), (26157, 82));
    assert_eq!(Sc26157::decode(feast.payload.as_slice()).unwrap().ret, 1);
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn tcp_minigame_routes_and_batch_responses() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    common::rejection_or_silence(&mut unauth, 26101, &Cs26101 { r#type: 1 }.encode_to_vec());
    common::login(&mut auth);
    common::send(&mut auth, 26101, 71, &Cs26101 { r#type: 1 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (26102, 71));
    assert!(
        Sc26102::decode(response.payload.as_slice())
            .unwrap()
            .hubs
            .is_empty()
    );

    common::send(
        &mut auth,
        26103,
        72,
        &Cs26103 {
            hubid: 1,
            cmd: 1,
            args1: vec![0, 0, 0],
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (26104, 72));
    assert_eq!(
        Sc26104::decode(response.payload.as_slice()).unwrap().result,
        1
    );

    common::send(
        &mut auth,
        26105,
        73,
        &Cs26105 {
            combine: vec![
                Cs26103 {
                    hubid: 1,
                    cmd: 1,
                    args1: vec![],
                },
                Cs26103 {
                    hubid: 0,
                    cmd: 100,
                    args1: vec![1, 103],
                },
            ],
        }
        .encode_to_vec(),
    );
    for _ in 0..2 {
        let response = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!((response.packet_id, response.packet_index), (26104, 73));
        assert_eq!(
            Sc26104::decode(response.payload.as_slice()).unwrap().result,
            1
        );
    }
    common::rejection_or_silence(&mut auth, 26110, &[8, 0, 16, 255, 255, 255, 255, 15]);
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn tcp_auction_status_and_challenge2_routes() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, _unauth, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);

    common::send(&mut auth, 23428, 81, &Cs23428 { arg: 1 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (23429, 81));
    assert_eq!(
        Sc23429::decode(response.payload.as_slice()).unwrap().state,
        3
    );

    common::send(&mut auth, 23430, 82, &Cs23430 { arg: 1 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (23431, 82));
    assert_eq!(
        Sc23431::decode(response.payload.as_slice()).unwrap().gold,
        0
    );

    let ship_id = *snapshot.owned_ship_ids().iter().next().unwrap();
    common::send(
        &mut auth,
        24002,
        83,
        &Cs24002 {
            activity_id: 900001,
            group_list: vec![Groupinfo {
                id: 1,
                ship_list: vec![ship_id],
                commanders: Vec::new(),
            }],
            mode: 0,
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (24003, 83));
    assert_eq!(
        Sc24003::decode(response.payload.as_slice()).unwrap().result,
        0
    );

    common::send(
        &mut auth,
        24004,
        84,
        &Cs24004 {
            activity_id: 900001,
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (24005, 84));
    let info = Sc24005::decode(response.payload.as_slice()).unwrap();
    assert_eq!(info.result, 0);
    assert_eq!(info.user_challenge.len(), 1);
    let ship = &info.user_challenge[0].groupinc_list[0].ships[0];
    assert_eq!(ship.id, ship_id);
    assert_eq!(ship.ship_info.id, ship_id);
    assert_ne!(ship.ship_info.template_id, 0);

    for (stage, expected) in [(5017, 1), (5012, 0)] {
        common::send(
            &mut auth,
            40001,
            85,
            &Cs40001 {
                system: 6,
                data: stage,
                data2: vec![1, 0],
                ship_id_list: vec![ship_id],
                ..Default::default()
            }
            .encode_to_vec(),
        );
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(frame.packet_id, 40002);
        let opened = Sc40002::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(opened.result, expected);
        assert_eq!(opened.key.is_some(), expected == 0);
    }
    common::send(
        &mut auth,
        40003,
        85,
        &Cs40003 {
            system: 6,
            data: 5012,
            score: Some(4),
            data2: vec![1, 0],
            statistics: vec![Statisticsinfo {
                ship_id,
                hp_rest: 5432,
                ..Default::default()
            }],
            ..Default::default()
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc40004::decode(frame.payload.as_slice()).unwrap().result, 0);
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (24010, 0));
    assert_eq!(
        Sc24010::decode(frame.payload.as_slice()).unwrap().score,
        10_000
    );

    common::send(
        &mut auth,
        24004,
        86,
        &Cs24004 {
            activity_id: 900001,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (24005, 86));
    let info = Sc24005::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(info.current_challenge.activity_max_score, 10_000);
    assert_eq!(
        info.user_challenge[0].groupinc_list[0].ships[0].hp_rant,
        5432
    );
    common::send(
        &mut auth,
        24011,
        86,
        &Cs24011 {
            activity_id: 900001,
            mode: 0,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(frame.packet_id, 24012);
    assert_eq!(Sc24012::decode(frame.payload.as_slice()).unwrap().result, 0);

    common::send(
        &mut auth,
        24004,
        87,
        &Cs24004 {
            activity_id: 900001,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let info = Sc24005::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(info.current_challenge.activity_max_level, 1);
    assert!(info.user_challenge.is_empty());

    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(document["challenge2"]["records"]["900001"][1], 1);
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn tcp_challenge_reset_limit_challenge_and_educate_routes() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, _, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);

    common::send(
        &mut auth,
        24011,
        501,
        &Cs24011 {
            activity_id: 900001,
            mode: 0,
        }
        .encode_to_vec(),
    );
    let reset = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(reset.packet_id, 24012);
    assert_eq!(Sc24012::decode(reset.payload.as_slice()).unwrap().result, 0);

    common::send(
        &mut auth,
        24020,
        502,
        &Cs24020 { r#type: 1 }.encode_to_vec(),
    );
    let info = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(info.packet_id, 24021);
    let info = Sc24021::decode(info.payload.as_slice()).unwrap();
    assert_eq!(info.result, 0);
    assert!(info.times.is_empty());
    assert!(info.pass_ids.is_empty());

    common::send(
        &mut auth,
        24022,
        503,
        &Cs24022 {
            challengeids: Vec::new(),
        }
        .encode_to_vec(),
    );
    let awards = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(awards.packet_id, 24023);
    assert_eq!(
        Sc24023::decode(awards.payload.as_slice()).unwrap().result,
        0
    );

    common::send(
        &mut auth,
        27000,
        504,
        &Cs27000 { r#type: 1 }.encode_to_vec(),
    );
    let educate = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(educate.packet_id, 27001);
    let educate = Sc27001::decode(educate.payload.as_slice()).unwrap();
    assert_eq!(educate.result, 0);
    assert_eq!(educate.child.tid, 1);
    assert_eq!(educate.child.attrs.len(), 13);

    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert!(document["educate"].is_array());
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn tcp_world_boss_read_rank_and_support_routes() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let commander_id = snapshot.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["world_boss"] = serde_json::json!({"summon_pt_old": 100});
    crate::support::state::write(&state_path, doc.to_string()).unwrap();
    let (_server, mut unauth, mut auth) = common::launch(&path, &state_path, None);
    common::rejection_or_silence(&mut unauth, 34501, &Cs34501 { r#type: 0 }.encode_to_vec());
    common::login(&mut auth);

    common::send(&mut auth, 34501, 81, &Cs34501 { r#type: 0 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (34502, 81));
    assert!(
        Sc34502::decode(response.payload.as_slice())
            .unwrap()
            .self_boss
            .is_none()
    );
    common::send(&mut auth, 34509, 79, &Cs34509 { r#type: 3 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc34510::decode(response.payload.as_slice()).unwrap().result,
        1
    );

    common::send(
        &mut auth,
        34521,
        80,
        &Cs34521 { template_id: 1 }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    let boss = Sc34522::decode(response.payload.as_slice())
        .unwrap()
        .boss
        .unwrap();
    assert_eq!(boss.id, commander_id);
    let boss_id = boss.id;

    common::send(
        &mut auth,
        34503,
        82,
        &Cs34503 {
            user_id_list: vec![commander_id],
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (34504, 82));
    assert!(
        Sc34504::decode(response.payload.as_slice())
            .unwrap()
            .boss_list
            .is_empty()
    );

    common::send(&mut auth, 34505, 83, &Cs34505 { boss_id }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (34506, 83));
    assert_eq!(
        Sc34506::decode(response.payload.as_slice())
            .unwrap()
            .rank_list
            .len(),
        0
    );

    for (index, expected) in [(84, 0), (86, 1)] {
        common::send(
            &mut auth,
            34509,
            index,
            &Cs34509 { r#type: 3 }.encode_to_vec(),
        );
        let response = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!((response.packet_id, response.packet_index), (34510, index));
        assert_eq!(
            Sc34510::decode(response.payload.as_slice()).unwrap().result,
            expected
        );
    }

    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let deadline = document["world_boss"]["support"][2].as_u64().unwrap();
    assert!(
        (u64::from(boss.last_time) - 86_400 + 1800..=u64::from(boss.last_time)).contains(&deadline)
    );
    common::send(&mut auth, 34501, 85, &Cs34501 { r#type: 0 }.encode_to_vec());
    let info = Sc34502::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(u64::from(info.world_support), deadline);
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn tcp_minigame_progress_persists_and_room_push_projects() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path = crate::support::temp_dir().join(format!(
        "shokaku-minigame-state-{}.json",
        std::process::id()
    ));
    let gamedata_path =
        crate::support::temp_dir().join(format!("shokaku-minigame-data-{}", std::process::id()));
    std::fs::create_dir_all(&gamedata_path).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        ("mini_game", r#"{"7":{"hub_id":3}}"#),
    ] {
        std::fs::write(gamedata_path.join(format!("{name}.json")), value).unwrap();
    }
    let room_push = Sc26120 {
        weekly_free: 4,
        monthly_ticket: 5,
        rooms: vec![Gameroom {
            roomid: 3,
            max_score: 8,
        }],
        pay_coin_count: 6,
        first_enter: 1,
    };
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
            "guild_membership": "not_joined",
            "game_room_push": room_push.encode_to_vec(),
            "mini_games": {"hubs": {}}
        })
        .to_string(),
    )
    .unwrap();
    let (_server, unauth, mut auth) = common::launch(&path, &state_path, Some(&gamedata_path));
    common::login(&mut auth);
    common::send(&mut auth, 11001, 76, &[8, 1]);
    let room_frame = loop {
        let frame = read_frame(&mut auth).unwrap().unwrap();
        if frame.packet_id == 26120 {
            break frame;
        }
    };
    let projected = Sc26120::decode(room_frame.payload.as_slice()).unwrap();
    assert_eq!(projected.weekly_free, 4);
    assert_eq!(projected.monthly_ticket, 5);
    assert_eq!(projected.rooms[0].max_score, 8);
    assert_eq!(projected.pay_coin_count, 6);
    assert_eq!(projected.first_enter, 1);
    auth.set_read_timeout(Some(std::time::Duration::from_millis(100)))
        .unwrap();
    while read_frame(&mut auth).is_ok_and(|frame| frame.is_some()) {}
    auth.set_read_timeout(Some(std::time::Duration::from_secs(10)))
        .unwrap();

    common::send(
        &mut auth,
        26103,
        74,
        &Cs26103 {
            hubid: 3,
            cmd: 4,
            args1: vec![7, 100, 12],
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(frame.packet_id, 26104);
    assert_eq!(Sc26104::decode(frame.payload.as_slice()).unwrap().result, 0);
    common::send(&mut auth, 26101, 75, &Cs26101 { r#type: 1 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let hubs = Sc26102::decode(frame.payload.as_slice()).unwrap().hubs;
    assert_eq!(hubs.len(), 1);
    assert_eq!(hubs[0].id, 3);
    assert_eq!(hubs[0].maxscores[0].key, 7);
    assert_eq!(hubs[0].maxscores[0].value1, 100);
    assert_eq!(hubs[0].maxscores[0].value2, 12);
    let stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(
        stored["mini_games"]["hubs"]["3"]["maxscores"][0]["first"],
        100
    );
    drop(unauth);
    drop(auth);
    drop(_server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(gamedata_path).unwrap();
}

#[test]
fn tcp_minigame_friend_rank_is_empty_for_single_player() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    let request = Cs26111 { gameid: 7 }.encode_to_vec();
    common::rejection_or_silence(&mut unauth, 26111, &request);
    common::login(&mut auth);
    common::rejection_or_silence(&mut auth, 26111, &[]);
    common::send(&mut auth, 26111, 76, &request);
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (26112, 76));
    assert!(
        Sc26112::decode(response.payload.as_slice())
            .unwrap()
            .ranks
            .is_empty()
    );
    let _ = std::fs::remove_file(state_path);
}

#[test]
fn tcp_minigame_play_tracking_validates_request() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path =
        crate::support::temp_dir().join(format!("shokaku-play-state-{}.json", std::process::id()));
    let gamedata_path =
        crate::support::temp_dir().join(format!("shokaku-play-data-{}", std::process::id()));
    std::fs::create_dir_all(&gamedata_path).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        ("mini_game", r#"{"7":{"hub_id":3}}"#),
    ] {
        std::fs::write(gamedata_path.join(format!("{name}.json")), value).unwrap();
    }
    crate::support::state::write(&state_path, serde_json::json!({
        "region": "JP", "account_id": 190001, "commander_id": profile.commander_id,
        "exercise": {"score": 0, "rank": 0, "fight_count": 5, "fight_count_reset_time": 0,
            "flash_target_count": 3, "vanguard_ship_id_list": [], "main_ship_id_list": [], "target_list": []},
        "guild_membership": "not_joined"
    }).to_string()).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, Some(&gamedata_path));
    common::login(&mut auth);
    for (args, result) in [(vec![7, 1], 0), (vec![7, 2], 1), (vec![8, 1], 1)] {
        common::send(
            &mut auth,
            26103,
            77,
            &Cs26103 {
                hubid: 3,
                cmd: 5,
                args1: args,
            }
            .encode_to_vec(),
        );
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(frame.packet_id, 26104);
        assert_eq!(
            Sc26104::decode(frame.payload.as_slice()).unwrap().result,
            result
        );
    }
    drop((server, unauth, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(gamedata_path).unwrap();
}

#[test]
fn tcp_minigame_success_response_and_self_rank() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path = crate::support::temp_dir().join(format!(
        "shokaku-minigame-contract-state-{}.json",
        std::process::id()
    ));
    let gamedata_path = crate::support::temp_dir().join(format!(
        "shokaku-minigame-contract-data-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&gamedata_path).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        ("mini_game", r#"{"7":{"hub_id":3}}"#),
    ] {
        std::fs::write(gamedata_path.join(format!("{name}.json")), value).unwrap();
    }
    let room_push = Sc26120 {
        weekly_free: 4,
        monthly_ticket: 5,
        rooms: vec![Gameroom {
            roomid: 3,
            max_score: 8,
        }],
        pay_coin_count: 6,
        first_enter: 1,
    };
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
            "guild_membership": "not_joined",
            "game_room_push": room_push.encode_to_vec(),
            "mini_games": {"hubs": {}}
        })
        .to_string(),
    )
    .unwrap();
    let (_server, unauth, mut auth) = common::launch(&path, &state_path, Some(&gamedata_path));
    common::login(&mut auth);
    common::send(&mut auth, 11001, 76, &[8, 1]);
    let room_frame = loop {
        let frame = read_frame(&mut auth).unwrap().unwrap();
        if frame.packet_id == 26120 {
            break frame;
        }
    };
    let projected = Sc26120::decode(room_frame.payload.as_slice()).unwrap();
    assert_eq!(projected.weekly_free, 4);
    assert_eq!(projected.monthly_ticket, 5);
    assert_eq!(projected.rooms[0].max_score, 8);
    assert_eq!(projected.pay_coin_count, 6);
    assert_eq!(projected.first_enter, 1);
    auth.set_read_timeout(Some(std::time::Duration::from_millis(100)))
        .unwrap();
    while read_frame(&mut auth).is_ok_and(|frame| frame.is_some()) {}
    auth.set_read_timeout(Some(std::time::Duration::from_secs(10)))
        .unwrap();

    common::send(
        &mut auth,
        26103,
        74,
        &Cs26103 {
            hubid: 3,
            cmd: 4,
            args1: vec![7, 100, 12],
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(frame.packet_id, 26104);
    let response = Sc26104::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    let hub = response.hub.unwrap();
    assert_eq!(hub.id, 3);
    assert_eq!(hub.maxscores[0].value1, 100);
    assert_eq!(response.data.unwrap().id, 0);
    common::send(&mut auth, 26111, 77, &Cs26111 { gameid: 7 }.encode_to_vec());
    let rank = Sc26112::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(rank.ranks.len(), 1);
    assert_eq!(rank.ranks[0].id, profile.commander_id);
    assert_eq!((rank.ranks[0].score, rank.ranks[0].time_data), (100, 12));
    assert!(!rank.ranks[0].name.is_empty());
    common::send(&mut auth, 26101, 75, &Cs26101 { r#type: 1 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let hubs = Sc26102::decode(frame.payload.as_slice()).unwrap().hubs;
    assert_eq!(hubs.len(), 1);
    assert_eq!(hubs[0].id, 3);
    assert_eq!(hubs[0].maxscores[0].key, 7);
    assert_eq!(hubs[0].maxscores[0].value1, 100);
    assert_eq!(hubs[0].maxscores[0].value2, 12);
    let stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(
        stored["mini_games"]["hubs"]["3"]["maxscores"][0]["first"],
        100
    );
    drop(unauth);
    drop(auth);
    drop(_server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(gamedata_path).unwrap();
}

#[test]
fn tcp_minigame_shop_refresh_returns_client_next_time() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, _unauth, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    common::send(&mut auth, 26154, 91, &Cs26154 { r#type: 0 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (26155, 91));
    let reply = Sc26155::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(reply.result, 0);
    assert_eq!(reply.next_flash_time.len(), 1);
    std::fs::remove_file(state_path).unwrap();
}
