use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};
use std::{
    net::TcpStream,
    path::PathBuf,
    time::{Duration, Instant},
};

fn send(stream: &mut TcpStream, id: u16, message: impl Message) {
    common::send(stream, id, 88, &message.encode_to_vec());
}

fn receive<T: Message + Default>(stream: &mut TcpStream, id: u16, index: u16) -> T {
    let frame = read_frame(stream).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (id, index));
    T::decode(frame.payload.as_slice()).unwrap()
}

fn start() -> Option<(PathBuf, PathBuf, crate::support::Server, TcpStream)> {
    let path = PathBuf::from(std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE")?);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state, _, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    Some((path, state, server, auth))
}

#[test]
fn boss_rush_trace_checks_fleet_and_starts_configured_stage() {
    use shokaku::inventory::ledger::{DropKind, Inventory, Ledger};
    let Some(path) = common::rewrite_fixture_custom(30, 0, false, |profile| {
        profile
            .resource_list
            .retain(|resource| resource.r#type != 2);
        profile.resource_list.push(Resource {
            r#type: 2,
            num: 100,
        });
    }) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let group = 12001;
    let ship_id = 1_200_000 + group;
    let (dir, grant) = common::grant_fixture(&[group]);
    std::fs::write(dir.join("ship_data_template.json"), r#"{"24001":{"group_type":12001,"star":1,"strengthen_id":1,"energy":150,"oil_at_start":2,"oil_at_end":5}}"#).unwrap();
    std::fs::write(dir.join("activity_template.json"), r#"{"51402":{"type":93,"config_data":[7001],"time":["timer",[[2020,1,1],[0,0,0]],[[2090,1,1],[0,0,0]]]}}"#).unwrap();
    std::fs::write(
        dir.join("activity_series_enemy.json"),
        r#"{"7001":{"type":1,"oil":3,"expedition_id":[2079101],"use_oil_limit":[0,0]}}"#,
    )
    .unwrap();
    let mut state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    state["activity_permanent"] = serde_json::json!({"fleets": {
        "51402": Activityinfo {
            id: 51402,
            group_list: vec![Groupinfo { id: 70010, ship_list: vec![ship_id], commanders: Vec::new() }],
            ..Default::default()
        }.encode_to_vec()
    }});
    crate::support::state::write(&state_path, state.to_string()).unwrap();
    let (server, _, mut auth) =
        common::launch_with_grant(&path, &state_path, Some(&dir), Some(&grant));
    common::login(&mut auth);
    let stage = Cs40001 {
        system: 12,
        data: 2079101,
        ship_id_list: vec![ship_id],
        ..Default::default()
    };
    send(&mut auth, 40001, stage.clone());
    assert_ne!(receive::<Sc40002>(&mut auth, 40002, 88).result, 0);
    for (fleet, expected) in [(70011, 1), (70010, 0)] {
        send(
            &mut auth,
            11202,
            Cs11202 {
                activity_id: 51402,
                cmd: 1,
                arg1: Some(7001),
                arg2: Some(1),
                arg_list: vec![fleet],
                ..Default::default()
            },
        );
        assert_eq!(receive::<Sc11203>(&mut auth, 11203, 88).result, expected);
    }
    send(
        &mut auth,
        40001,
        Cs40001 {
            data: 2079102,
            ..stage.clone()
        },
    );
    assert_ne!(receive::<Sc40002>(&mut auth, 40002, 88).result, 0);
    send(&mut auth, 40001, stage.clone());
    let started = receive::<Sc40002>(&mut auth, 40002, 88);
    assert_eq!(started.result, 0);
    assert!(started.key.is_some());
    send(&mut auth, 40001, stage);
    assert_eq!(receive::<Sc40002>(&mut auth, 40002, 88).key, started.key);
    let result = Cs40003 {
        system: 12,
        data: 2079101,
        score: Some(4),
        ..Default::default()
    };
    send(&mut auth, 40003, result.clone());
    assert_eq!(receive::<Sc40004>(&mut auth, 40004, 88).result, 0);
    send(&mut auth, 40003, result);
    assert_ne!(receive::<Sc40004>(&mut auth, 40004, 88).result, 0);
    drop((server, auth));
    let state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let ledger: Ledger = serde_json::from_value(state["inventory"].clone()).unwrap();
    let inventory = Inventory::import_packets(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap();
    assert_eq!(
        inventory.effective(&ledger).balance(DropKind::Resource, 2),
        90
    );
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn playroom_pushes_preparing_and_loading_and_restores_play_flag() {
    let Some(path) = common::rewrite_fixture(30, 0, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state, _, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    send(
        &mut auth,
        23005,
        Cs23005 {
            r#type: 3,
            game_type: 101,
        },
    );
    let created = receive::<Sc23006>(&mut auth, 23006, 88);
    assert_eq!(created.result, 0);
    assert_eq!(created.room.unwrap().r#type, 3);
    send(
        &mut auth,
        23023,
        Cs23023 {
            r#type: 1,
            content: "hello".into(),
        },
    );
    assert_eq!(receive::<Sc23024>(&mut auth, 23024, 88).result, 0);
    let chat = receive::<Sc50116>(&mut auth, 50116, 0);
    assert_eq!(
        (chat.player.id, chat.r#type, chat.content.as_str()),
        (190001, 1, "hello")
    );
    assert!(!chat.player.name.is_empty());
    send(&mut auth, 23017, Cs23017 { arg: 1 });
    assert_eq!(receive::<Sc23018>(&mut auth, 23018, 88).result, 0);
    let ready = receive::<Sc23095>(&mut auth, 23095, 0);
    assert_eq!(ready.game_type, 101);
    assert_eq!(ready.team_list[0].user_id_list, [190001]);
    send(&mut auth, 23019, Cs23019 { ready: 1 });
    assert_eq!(receive::<Sc23020>(&mut auth, 23020, 88).result, 0);
    assert_eq!(receive::<Sc23094>(&mut auth, 23094, 0).load_list[0].load, 0);
    send(&mut auth, 23027, Cs23027 { progress: 100 });
    assert_eq!(receive::<Sc23028>(&mut auth, 23028, 88).result, 0);
    assert_eq!(
        receive::<Sc23094>(&mut auth, 23094, 0).load_list[0].load,
        100
    );
    assert_eq!(receive::<Sc23101>(&mut auth, 23101, 0).player_list.len(), 4);
    drop((server, auth));
    let (server, _, mut auth) = common::launch(&path, &state, None);
    common::login(&mut auth);
    send(&mut auth, 23003, Cs23003 { arg: 1 });
    let room = receive::<Sc23004>(&mut auth, 23004, 88).room.unwrap();
    assert_eq!((room.r#type, room.play_flag), (3, 1));
    drop((server, auth));
    std::fs::remove_file(state).unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn solo_tavern_loads_requested_bots_and_player_hand() {
    let Some((_, state, server, mut auth)) = start() else {
        return;
    };
    send(&mut auth, 23109, Cs23109 { bot_num: 4 });
    assert_ne!(receive::<Sc23110>(&mut auth, 23110, 88).result, 0);
    send(&mut auth, 23109, Cs23109 { bot_num: 2 });
    assert_eq!(receive::<Sc23110>(&mut auth, 23110, 88).result, 0);
    let start = receive::<Sc23101>(&mut auth, 23101, 0);
    assert_eq!((start.room_type, start.user_id), (1, 190001));
    assert_eq!(
        start
            .player_list
            .iter()
            .map(|player| player.seat)
            .collect::<Vec<_>>(),
        [1, 2, 3]
    );
    assert_eq!(start.card_list.len(), 5);
    drop((server, auth));
    std::fs::remove_file(state).unwrap();
}

#[test]
fn auction_load_starts_rounds_and_final_bid_settles() {
    let Some((path, state, server, mut auth)) = start() else {
        return;
    };
    send(&mut auth, 23418, Cs23418 { r#type: 105 });
    assert_ne!(receive::<Sc23419>(&mut auth, 23419, 88).result, 0);
    send(&mut auth, 23426, Cs23426 { arg: 1 });
    assert_eq!(receive::<Sc23427>(&mut auth, 23427, 88).result, 0);
    send(&mut auth, 23418, Cs23418 { r#type: 105 });
    assert_eq!(receive::<Sc23419>(&mut auth, 23419, 88).result, 0);
    assert_eq!(
        receive::<Sc23400>(&mut auth, 23400, 0).player_list[0].user_id,
        190001
    );
    send(&mut auth, 23418, Cs23418 { r#type: 105 });
    assert_ne!(receive::<Sc23419>(&mut auth, 23419, 88).result, 0);
    send(&mut auth, 23428, Cs23428 { arg: 1 });
    assert_eq!(receive::<Sc23429>(&mut auth, 23429, 88).state, 2);
    send(&mut auth, 23430, Cs23430 { arg: 1 });
    assert_eq!(receive::<Sc23431>(&mut auth, 23431, 88).gold, 499_900);
    send(&mut auth, 23027, Cs23027 { progress: 100 });
    assert_eq!(receive::<Sc23028>(&mut auth, 23028, 88).result, 0);
    let mut previous_bid: Option<Instant> = None;
    let mut hints = Vec::new();
    for round in 1..=5 {
        let start = receive::<Sc23401>(&mut auth, 23401, 0);
        if let Some(sent_at) = previous_bid {
            assert!(sent_at.elapsed() >= Duration::from_secs(3));
        }
        assert_eq!(start.round, round);
        let event_index = (round as usize - 1) % 3;
        let event_id = start.event_list[event_index];
        send(&mut auth, 23402, Cs23402 { event_id });
        let selected = receive::<Sc23403>(&mut auth, 23403, 88);
        assert_eq!(selected.result, 0);
        let effect = selected.public_event_effect;
        assert_eq!(effect.event_id, event_id);
        assert_eq!(effect.item_list.len(), [4, 2, 1][event_index]);
        let phase = receive::<Sc23404>(&mut auth, 23404, 0);
        assert_eq!(phase.player_events[0].user_id, 190001);
        assert_eq!(phase.event_effect.as_ref(), Some(&effect));
        hints.push(effect);
        previous_bid = Some(Instant::now());
        send(&mut auth, 23405, Cs23405 { price: round * 100 });
        assert_eq!(receive::<Sc23406>(&mut auth, 23406, 88).result, 0);
        let result = receive::<Sc23407>(&mut auth, 23407, 0);
        assert_eq!(result.bid_list[0].price, round * 100);
        assert_eq!(result.bid_list[0].state, u32::from(round == 5));
        assert_eq!(result.bid_list[1].state, 0);
    }
    send(&mut auth, 23409, Cs23409 { arg: 1 });
    assert_ne!(receive::<Sc23410>(&mut auth, 23410, 88).result, 0);
    let settled = receive::<Sc23408>(&mut auth, 23408, 0);
    assert!(previous_bid.unwrap().elapsed() >= Duration::from_secs(3));
    assert_eq!(
        (settled.bid_user_id, settled.bid_price, settled.change_gold),
        (190001, 500, 209_637)
    );
    for effect in hints {
        let mut seen = std::collections::BTreeSet::new();
        for hint in effect.item_list {
            assert!(seen.insert(hint.uid));
            let item = settled
                .item_list
                .iter()
                .find(|item| item.uid == hint.uid)
                .unwrap();
            assert_eq!(hint.pos, item.pos);
            assert_eq!(
                hint.rarity,
                if effect.event_id == 201 {
                    0
                } else {
                    item.rarity
                }
            );
            if effect.event_id == 501 {
                assert_eq!(hint, *item);
            } else {
                assert_eq!((hint.id, hint.price), (0, 0));
            }
        }
    }
    send(&mut auth, 23405, Cs23405 { price: 500 });
    assert_ne!(receive::<Sc23406>(&mut auth, 23406, 88).result, 0);
    drop((server, auth));
    let (server, _, mut auth) = common::launch(&path, &state, None);
    common::login(&mut auth);
    send(&mut auth, 23430, Cs23430 { arg: 1 });
    let stats = receive::<Sc23431>(&mut auth, 23431, 88);
    send(&mut auth, 23428, Cs23428 { arg: 1 });
    assert_eq!(receive::<Sc23429>(&mut auth, 23429, 88).state, 3);
    assert_eq!(stats.gold, 709_537);
    assert_eq!((stats.game_num, stats.buy_num), (1, 1));
    assert_eq!((stats.max_profit, stats.acc_profit), (209_637, 209_637));
    assert_eq!((stats.acc_buy_price, stats.acc_item_price), (500, 210_137));
    assert_eq!(stats.item_list, [8, 106, 108, 109]);
    send(&mut auth, 23418, Cs23418 { r#type: 105 });
    assert_eq!(receive::<Sc23419>(&mut auth, 23419, 88).result, 0);
    receive::<Sc23400>(&mut auth, 23400, 0);
    send(&mut auth, 23027, Cs23027 { progress: 100 });
    assert_eq!(receive::<Sc23028>(&mut auth, 23028, 88).result, 0);
    receive::<Sc23401>(&mut auth, 23401, 0);
    send(&mut auth, 23409, Cs23409 { arg: 1 });
    assert_eq!(receive::<Sc23410>(&mut auth, 23410, 88).result, 0);
    let notice = receive::<Sc23412>(&mut auth, 23412, 0);
    assert_eq!(
        (notice.round, notice.opt_type, notice.user_id),
        (1, 3, 190001)
    );
    drop((server, auth));
    std::fs::remove_file(state).unwrap();
}

#[test]
fn ultimate_reward_resolves_pack_and_grants_equipment_once() {
    let Some((path, state, server, auth)) = start() else {
        return;
    };
    drop((server, auth));
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    doc["mini_games"] = serde_json::json!({"hubs":{"58": {"used_cnt": 7, "available_cnt": 0, "ultimate": 0, "maxscores": []}}});
    crate::support::state::write(&state, serde_json::to_vec(&doc).unwrap()).unwrap();
    let data = state.with_extension("ultimate-data");
    std::fs::create_dir_all(&data).unwrap();
    for (table, value) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        (
            "mini_game_hub",
            r#"{"58":{"id":58,"reward_need":7,"reborn_times":1,"reward":907552,"reward_display":[2,999,1]}}"#,
        ),
        ("drop_packs", r#"{"907552":{"drops":[[3,150420,1]]}}"#),
    ] {
        std::fs::write(data.join(format!("{table}.json")), value).unwrap();
    }
    for expected in [0, 1] {
        let (server, _, mut auth) = common::launch(&path, &state, Some(&data));
        common::login(&mut auth);
        send(
            &mut auth,
            26103,
            Cs26103 {
                hubid: 58,
                cmd: 2,
                args1: Vec::new(),
            },
        );
        let claim = receive::<Sc26104>(&mut auth, 26104, 88);
        assert_eq!(claim.result, expected);
        if expected == 0 {
            assert_eq!(claim.hub.unwrap().ultimate, Some(1));
            assert_eq!(
                claim.award_list,
                [Dropinfo {
                    r#type: 3,
                    id: 150420,
                    number: 1
                }]
            );
        } else {
            assert!(claim.award_list.is_empty());
        }
        drop((server, auth));
    }
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    assert_eq!(doc["equipment"]["counts"]["150420"], 1);
    std::fs::remove_file(state).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
