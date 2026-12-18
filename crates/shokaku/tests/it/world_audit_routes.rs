use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};
use std::{fs, net::TcpStream};

#[test]
fn limit_challenge_keeps_best_time_and_awards_frame_once() {
    let Some(path) = common::rewrite_fixture(100, 10, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let ship_id = *snapshot.owned_ship_ids().iter().next().unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["fleet_groups"] = serde_json::json!([FleetGroupinfo {
        id: 102,
        name: String::new(),
        ship_list: vec![ship_id],
        commanders: Vec::new(),
    }
    .encode_to_vec()]);
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let tables = common::gamedata_dir();
    let months: std::collections::BTreeMap<_, _> = (1..=12)
        .map(|id| (id, serde_json::json!({"stage": [10001]})))
        .collect();
    fs::write(
        tables.join("constellation_challenge_month.json"),
        serde_json::to_vec(&months).unwrap(),
    )
    .unwrap();
    fs::write(
        tables.join("expedition_constellation_challenge_template.json"),
        r#"{"10001":{"dungeon_id":5103,"award_display":[[14,201,1]]}}"#,
    )
    .unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&tables));
    common::login(&mut auth);
    for (score, total_time) in [(4, 110), (3, 90), (4, 120), (1, 10)] {
        let begin: Sc40002 = request(
            &mut auth,
            40001,
            Cs40001 {
                system: 14,
                data: 5103,
                ship_id_list: vec![ship_id],
                ..Default::default()
            },
        );
        assert_eq!(begin.result, 0);
        assert!(begin.key.is_some());
        let finish = Cs40003 {
            system: 14,
            data: 5103,
            score: Some(score),
            total_time,
            ..Default::default()
        };
        let a: Sc40004 = request(&mut auth, 40003, finish.clone());
        assert_eq!(a.result, 0);
        let replay: Sc40004 = request(&mut auth, 40003, finish);
        assert_ne!(replay.result, 0);
    }
    let a: Sc24023 = request(
        &mut auth,
        24022,
        Cs24022 {
            challengeids: vec![10001],
        },
    );
    assert_eq!(a.result, 0);
    assert_eq!(
        a.drop_list,
        vec![Dropinfo {
            r#type: 14,
            id: 201,
            number: 1
        }]
    );
    drop(auth);
    drop(server);
    let (_server, _, mut auth) = common::launch(&path, &state_path, Some(&tables));
    common::login(&mut auth);
    let a: Sc24021 = request(&mut auth, 24020, Cs24020 { r#type: 0 });
    assert_eq!(a.pass_ids, vec![10001]);
    assert_eq!(
        a.times,
        vec![Kvdata {
            key: 10001,
            value: 90
        }]
    );
    assert_eq!(
        a.awards,
        vec![Kvdata {
            key: 10001,
            value: 1
        }]
    );
    let a: Sc24023 = request(
        &mut auth,
        24022,
        Cs24022 {
            challengeids: vec![10001],
        },
    );
    assert_ne!(a.result, 0);
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(
        doc["attire"]["earned_icon_frames"],
        serde_json::json!([201])
    );
    fs::remove_file(state_path).unwrap();
}

#[test]
fn fuel_commission_can_be_cancelled_and_stays_cancelled_after_refresh() {
    let Some(path) = common::rewrite_fixture_custom(100, 10, false, |player| {
        player
            .resource_list
            .retain(|row| !matches!(row.r#type, 2 | 4));
        player.resource_list.extend([
            Resource { r#type: 2, num: 50 },
            Resource { r#type: 4, num: 1 },
        ]);
    }) else {
        return;
    };
    let bytes = fs::read(&path).unwrap();
    let mut input = bytes.as_slice();
    let mut rewritten = Vec::new();
    let mut found = false;
    let collections = Sc13002 {
        max_team: 2,
        collection_list: vec![Collectioninfo {
            id: 1,
            ..Default::default()
        }],
    }
    .encode_to_vec();
    while let Some(mut frame) = read_frame(&mut input).unwrap() {
        if frame.packet_id == 13002 {
            found = true;
            frame.payload.clone_from(&collections);
        }
        rewritten.extend(
            shokaku::protocol::encode_frame(frame.packet_id, frame.packet_index, &frame.payload)
                .unwrap(),
        );
    }
    if !found {
        rewritten.extend(shokaku::protocol::encode_frame(13002, 0, &collections).unwrap());
    }
    fs::write(&path, rewritten).unwrap();
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let bytes = shokaku_core::wire::WireMessage::parse(snapshot.payload(12001).unwrap()).unwrap();
    let ship = shokaku_core::wire::WireMessage::parse(bytes.length_delimited(1).unwrap()).unwrap();
    let ship_id = ship.last_varint(1).unwrap() as u32;
    let template = ship.last_varint(2).unwrap() as u32;
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let tables = common::gamedata_dir();
    fs::write(
        tables.join("ship_data_statistics.json"),
        serde_json::json!({
            (template.to_string()): {"name":"Test ship","nationality":1,"type":2,"rarity":2}
        })
        .to_string(),
    )
    .unwrap();
    fs::write(
        tables.join("collection_template.json"),
        r#"{"1":{"ship_num":1,"ship_lv":1,"ship_type":[2],"collect_time":300,"oil":10}}"#,
    )
    .unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&tables));
    common::login(&mut auth);
    let a: Sc13004 = request(
        &mut auth,
        13003,
        Cs13003 {
            id: 1,
            ship_id_list: vec![ship_id],
        },
    );
    assert_eq!(a.result, 0);
    let a: Sc13010 = request(&mut auth, 13009, Cs13009 { r#type: 0 });
    assert_eq!(a.collection_list[0].ship_id_list, vec![ship_id]);
    let a: Sc13008 = request(&mut auth, 13007, Cs13007 { id: 1 });
    assert_eq!(a.result, 0);
    drop(auth);
    drop(server);
    let (_server, _, mut auth) = common::launch(&path, &state_path, Some(&tables));
    common::login(&mut auth);
    let a: Sc13010 = request(&mut auth, 13009, Cs13009 { r#type: 0 });
    assert_eq!(a.collection_list[0].finish_time, 0);
    assert!(a.collection_list[0].ship_id_list.is_empty());
    let doc: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let inventory = shokaku::inventory::ledger::Inventory::import_packets(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap()
    .effective(&doc.inventory.unwrap());
    use shokaku::inventory::ledger::DropKind::Resource as Currency;
    assert_eq!(inventory.balance(Currency, 2), 40);
    assert_eq!(inventory.balance(Currency, 4), 1);
    fs::remove_file(state_path).unwrap();
}

fn request<T: Message + Default>(client: &mut TcpStream, packet: u16, body: impl Message) -> T {
    common::send(client, packet, packet, &body.encode_to_vec());
    let reply = read_frame(client).unwrap().unwrap();
    assert_eq!(reply.packet_id, packet + 1);
    T::decode(reply.payload.as_slice()).unwrap()
}

#[test]
fn world_port_uses_template_and_refreshes_at_jp_midnight() {
    use shokaku::network::router::{Commander, Ctx, FixedClock};
    use shokaku::player::{gamedata::GameData, state::PlayerState};
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE").map(std::path::PathBuf::from)
    else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let tables = common::gamedata_dir();
    for (table, rows) in [
        (
            "world_chapter_template",
            r#"{"1014001":{"port_id":[100,[50,50]],"grids":[[0,0,true],[0,1,false]]}}"#,
        ),
        ("world_chapter_colormask", r#"{"14":{"port_map_icon":0}}"#),
        ("world_port_data", r#"{"100":{}}"#),
        (
            "world_goods_data",
            r#"{"1000001":{"frequency":1,"price_type":12,"price_id":100,"price_num":1,"item_type":12,"item_id":101,"item_num":1}}"#,
        ),
    ] {
        fs::write(tables.join(format!("{table}.json")), rows).unwrap();
    }
    let data = GameData::load(&tables).unwrap();
    let state = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    assert!(
        state
            .write(Some(190001), |doc| {
                let mut world = shokaku::world::state::WorldProgress::default();
                world.map_id = 14;
                world.enter_map_id = 14;
                world.map_template = 1014001;
                world.world_items.insert(100, 2);
                doc.world = Some(world);
                Ok::<_, ()>(())
            })
            .unwrap()
            .is_ok()
    );
    let midnight = 1_706_713_200;
    let ctx = Ctx {
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        grant: None,
        gamedata: Some(&data),
        clock: &FixedClock(midnight - 1),
    };
    let commander = Commander(190001);
    let port = |ctx: &Ctx| {
        shokaku::world::economy::port_request(ctx, commander, Cs33401 { map_id: 14 })
            .unwrap()
            .port
            .unwrap()
    };
    let buy = |ctx: &Ctx| {
        shokaku::world::economy::shopping(
            ctx,
            commander,
            Cs33403 {
                shop_type: 1,
                shop_id: 1_000_001,
                count: 1,
            },
        )
        .unwrap()
        .result
    };
    let before = port(&ctx);
    assert_eq!(
        (
            before.port_id,
            before.next_refresh_time,
            before.goods_list[0].count
        ),
        (100, midnight, 1)
    );
    assert_eq!(buy(&ctx), 0);
    assert_eq!(port(&ctx).goods_list[0].count, 0);
    assert_ne!(buy(&ctx), 0);
    let after = Ctx {
        clock: &FixedClock(midnight),
        ..ctx
    };
    assert_eq!(buy(&after), 0);
    let map = shokaku::world::state::map_request(&after, commander, Cs33106 { id: 14 })
        .unwrap()
        .map
        .unwrap();
    assert_eq!(map.cell_list.len(), 1);
    assert_eq!(map.cell_list[0].pos.column, 0);
    let ship_id = *snapshot.owned_ship_ids().iter().next().unwrap();
    assert!(
        state
            .write(Some(190001), |doc| {
                let world = doc.world.as_mut().unwrap();
                world.ship_ids = vec![ship_id];
                world.action_power = 50;
                world.action_power_extra = 30;
                world.order_times.insert(23, midnight - 43_200);
                Ok::<_, ()>(())
            })
            .unwrap()
            .is_ok()
    );
    let redeploy = shokaku::world::port_tasks::redeploy(
        &after,
        commander,
        Cs33409 {
            elite_fleet_list: vec![Elitefleetinfo {
                ship_id_list: vec![ship_id],
                ..Default::default()
            }],
        },
    )
    .unwrap();
    assert_eq!(redeploy.result, 0);
    assert_eq!(
        state.read(Some(190001), |doc| {
            let world = doc.world.as_ref().unwrap();
            (
                world.action_power,
                world.action_power_extra,
                world.order_times[&23],
            )
        }),
        Some((30, 0, midnight))
    );
    drop(state);
    fs::remove_file(state_path).unwrap();
    fs::remove_dir_all(tables).unwrap();
}

fn map_op(
    client: &mut TcpStream,
    act: u32,
    arg: Option<u32>,
    cell: Option<&Chaptercellpos>,
) -> Sc33104 {
    request(
        client,
        33103,
        Cs33103 {
            act,
            group_id: 1,
            act_arg_1: arg,
            act_arg_2: None,
            pos_list: cell.cloned().into_iter().collect(),
        },
    )
}

#[test]
fn world_sector_and_port_state_survive_relogin() {
    let Some(path) = common::rewrite_fixture(100, 10, false) else {
        return;
    };
    use shokaku_core::wire::{WireField, WireMessage, WireValue};
    let submarine = 2_000_002_u32;
    let source = fs::read(&path).unwrap();
    let mut input = source.as_slice();
    let mut frames = Vec::new();
    while let Some(mut frame) = read_frame(&mut input).unwrap() {
        if frame.packet_id == 12001 {
            let mut dock = WireMessage::parse(&frame.payload).unwrap();
            let mut ship = WireMessage::parse(dock.length_delimited(1).unwrap()).unwrap();
            ship.set_varint(1, u64::from(submarine));
            ship.set_varint(2, 1002);
            dock.fields.push(WireField {
                tag: 1,
                value: WireValue::LengthDelimited(ship.encode()),
            });
            frame.payload = dock.encode();
        } else if frame.packet_id == 11002 {
            let mut summary = WireMessage::parse(&frame.payload).unwrap();
            let count = summary.last_varint(3).unwrap();
            summary.set_varint(3, count + 1);
            frame.payload = summary.encode();
        }
        frames.extend(
            shokaku::protocol::encode_frame(frame.packet_id, frame.packet_index, &frame.payload)
                .unwrap(),
        );
    }
    fs::write(&path, frames).unwrap();
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    assert!(snapshot.owned_ship_ids().contains(&submarine));
    let ship = *snapshot
        .owned_ship_ids()
        .iter()
        .find(|&&id| id != submarine)
        .unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["world"] = serde_json::json!({
        "map_id": 11, "enter_map_id": 11, "map_template": 1011001,
        "camp": 1, "action_power": 200, "action_power_extra": 0,
        "last_recover_timestamp": 0, "exchange_count": 0, "row": 2, "column": 2,
        "ship_ids": [ship, 999, submarine], "world_fleets": {"1":[999],"2":[ship],"3":[submarine]},
        "active_fleet": 2, "fleet_positions": {"1":[2,1],"2":[2,2]},
        "ship_hp": {(ship.to_string()): 2000, "999": 3000},
        "world_items": {"100": 3, "2000009": 1, "2101": 4}
    });
    crate::support::state::write(&state_path, doc.to_string()).unwrap();

    let tables = common::gamedata_dir();
    let grid = serde_json::json!(
        (0..7)
            .flat_map(|row| (0..7).map(move |col| (row, col, true)))
            .collect::<Vec<_>>()
    );
    fs::write(
        tables.join("world_chapter_template.json"),
        serde_json::json!({
            "1011001": {"grids": grid, "difficulty": 1},
            "1001001": {"grids": grid, "port_id": [1, "5 2"]}
        })
        .to_string(),
    )
    .unwrap();
    for (table, rows) in [
        (
            "world_chapter_random",
            r#"{"11":{"complete_effect":2},"1":{"entrance_ui":1,"template_id":[[1001001,100,0,10000]]}}"#,
        ),
        (
            "world_event_data",
            r#"{"1":{"effect":[999]},"106":{"effect":[37]}}"#,
        ),
        (
            "world_event_complete",
            r#"{"21":{"chapter_num":1,"event_reward_slgbuff":[401,5]}}"#,
        ),
        (
            "world_effect_data",
            r#"{"999":{"effect_type":11},"37":{"effect_type":49}}"#,
        ),
        (
            "world_expedition_data",
            r#"{"210011":{"exp_world":[[1,200]]},"210012":{"exp_world":[[1,250]]}}"#,
        ),
        (
            "ship_data_statistics",
            r#"{"1002":{"name":"Support","nationality":1,"type":8,"rarity":2}}"#,
        ),
        (
            "world_item_data_template",
            r#"{"2000009":{"usage":"usage_world_healing","usage_arg":[1,1000]}}"#,
        ),
        (
            "world_newshop_data",
            r#"{"123":{"frequency":1,"price_type":12,"price_id":100,"price_num":1,"item_type":12,"item_id":101,"item_num":3}}"#,
        ),
        (
            "world_task_data",
            r#"{"42":{"server_type":1,"complete_condition":2,"complete_parameter":[100],"complete_parameter_num":4,"item_retrieve":1,"show":[[12,101,2]]},"219000":{"server_type":3,"complete_condition":2,"complete_parameter":[100],"complete_parameter_num":10,"item_retrieve":1,"show":[]},"43":{"server_type":1,"complete_condition":8,"complete_parameter":[37],"complete_parameter_num":1,"show":[]}}"#,
        ),
    ] {
        fs::write(tables.join(format!("{table}.json")), rows).unwrap();
    }
    let levels = serde_json::Value::Object(
        (1..=125)
            .map(|level| (level.to_string(), serde_json::json!({"exp":10000})))
            .collect(),
    );
    fs::write(tables.join("ship_level.json"), levels.to_string()).unwrap();
    fs::write(tables.join("world_item_data_template.json"), r#"{"2000009":{"usage":"usage_world_healing","usage_arg":[1,1000]},"2101":{"usage":"usage_drop","usage_arg":"1030009","icon":"Props/Wsucaixiang3"}}"#).unwrap();
    fs::write(tables.join("item_virtual_data_statistics.json"), r#"{"150000":{"icon":"Props/Wsucaixiang3","display_icon":[[2,18101,1],[2,18104,1],[2,18107,1],[2,18110,1]]}}"#).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&tables));
    common::login(&mut auth);
    let drops: Sc33302 = request(
        &mut auth,
        33301,
        Cs33301 {
            id: 2101,
            count: 4,
            arg: Vec::new(),
        },
    );
    assert_eq!(drops.result, 0);
    assert_eq!(drops.drop_list.iter().map(|row| row.number).sum::<u32>(), 4);
    let saved: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(saved.world.unwrap().world_items[&2101], 0);
    let base = shokaku::inventory::ledger::Inventory::import_packets(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap();
    let before = base.effective(&Default::default());
    let after = base.effective(&saved.inventory.unwrap());
    for row in drops.drop_list {
        assert_eq!(row.r#type, 2);
        assert!([18101, 18104, 18107, 18110].contains(&row.id));
        let kind = shokaku::inventory::ledger::DropKind::from_lua(2);
        assert_eq!(
            after.balance(kind.clone(), row.id),
            before.balance(kind, row.id) + u64::from(row.number)
        );
    }
    let daily: Sc33414 = request(&mut auth, 33413, Cs33413 { r#type: 0 });
    assert!(daily.task_list.contains(&219000));
    let daily: Sc33416 = request(
        &mut auth,
        33415,
        Cs33415 {
            task_list: vec![219000],
        },
    );
    assert_eq!(daily.task_list[0].progress, 3);
    let event: Sc33206 = request(&mut auth, 33205, Cs33205 { task_id: 43 });
    assert_eq!(event.task.unwrap().progress, 0);
    let a: Sc33206 = request(&mut auth, 33205, Cs33205 { task_id: 42 });
    assert_eq!(a.task.unwrap().progress, 3);
    let a: Sc33208 = request(&mut auth, 33207, Cs33207 { task_id: 42 });
    assert_ne!(a.result, 0);
    let a: Sc33302 = request(
        &mut auth,
        33301,
        Cs33301 {
            id: 2_000_009,
            count: 1,
            arg: vec![ship],
        },
    );
    assert_eq!(a.result, 0);
    let a: Sc33410 = request(
        &mut auth,
        33409,
        Cs33409 {
            elite_fleet_list: vec![
                Elitefleetinfo {
                    ship_id_list: vec![ship],
                    commanders: vec![Commandersinfo { pos: 1, id: 7 }],
                },
                Elitefleetinfo {
                    ship_id_list: vec![999],
                    ..Default::default()
                },
                Elitefleetinfo {
                    ship_id_list: vec![submarine],
                    ..Default::default()
                },
            ],
        },
    );
    assert_eq!(a.result, 0);
    assert_eq!(a.group_list[0].ship_list[0].hp_rant, 3000);
    assert_eq!(a.group_list[1].ship_list[0].hp_rant, 3000);
    let a: Sc33107 = request(&mut auth, 33106, Cs33106 { id: 11 });
    let map = a.map.unwrap();
    let mut enemies = Vec::new();
    let mut salvage = None;
    for cell in map.pos_list {
        for item in cell.item_list {
            if item.item_type == 6 {
                enemies.push((item.item_id.unwrap(), cell.pos.clone()));
            } else if item.item_id == Some(106) {
                salvage = Some(cell.pos.clone());
            }
        }
    }
    assert_eq!(enemies.len(), 2);
    assert_ne!(map_op(&mut auth, 25, Some(11), None).result, 0);
    for (stage, cell) in enemies {
        let a: Sc33104 = request(
            &mut auth,
            33103,
            Cs33103 {
                act: 1,
                group_id: 1,
                act_arg_1: Some(cell.row),
                act_arg_2: Some(cell.column),
                pos_list: Vec::new(),
            },
        );
        assert_eq!(a.result, 0);
        let a: Sc40002 = request(
            &mut auth,
            40001,
            Cs40001 {
                system: 51,
                data: stage,
                ship_id_list: vec![ship, submarine],
                ..Default::default()
            },
        );
        assert_eq!(a.result, 0);
        let a: Sc40004 = request(
            &mut auth,
            40003,
            Cs40003 {
                system: 51,
                data: stage,
                score: Some(4),
                statistics: [ship, submarine]
                    .into_iter()
                    .map(|ship_id| Statisticsinfo {
                        ship_id,
                        hp_rest: 3000,
                        ..Default::default()
                    })
                    .collect(),
                ..Default::default()
            },
        );
        assert_eq!(a.result, 0);
        assert_eq!(a.player_exp, 65);
        assert_eq!(a.ship_exp_list[0].ship_id, ship);
        assert!(a.ship_exp_list[0].exp > 0);
        assert_eq!(a.ship_exp_list[1].ship_id, submarine);
        assert!(a.ship_exp_list[1].exp > 0);
    }
    assert_eq!(map_op(&mut auth, 25, Some(11), None).result, 0);
    let cell = salvage.unwrap();
    let a: Sc33104 = request(
        &mut auth,
        33103,
        Cs33103 {
            act: 1,
            group_id: 1,
            act_arg_1: Some(cell.row),
            act_arg_2: Some(cell.column),
            pos_list: Vec::new(),
        },
    );
    assert_eq!(a.result, 0);
    assert_eq!(map_op(&mut auth, 10, Some(37), Some(&cell)).result, 0);
    let event = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(event.packet_id, 33203);
    let task = &Sc33203::decode(event.payload.as_slice())
        .unwrap()
        .update_list[0];
    assert_eq!((task.id, task.progress), (43, 1));
    assert_ne!(map_op(&mut auth, 28, None, None).result, 0);
    assert_eq!(map_op(&mut auth, 8, None, None).result, 0);
    assert_eq!(map_op(&mut auth, 28, None, None).result, 0);
    let a: Sc33208 = request(&mut auth, 33207, Cs33207 { task_id: 42 });
    assert_eq!(a.result, 0);
    let a: Sc33404 = request(
        &mut auth,
        33403,
        Cs33403 {
            shop_type: 2,
            shop_id: 123,
            count: 1,
        },
    );
    assert_eq!(a.result, 0);

    drop(auth);
    drop(server);
    let (_server, _, mut auth) = common::launch(&path, &state_path, Some(&tables));
    common::login(&mut auth);
    let a: Sc33001 = request(&mut auth, 33000, Cs33000 { r#type: 0 });
    assert!(a.clean_chapter.contains(&11));
    assert!(
        a.chapter_award
            .iter()
            .any(|award| award.id == 11 && award.award != 0 && award.flag == 0)
    );
    let world = a.world.unwrap();
    assert_eq!(world.group_list[0].commander_list[0].id, 7);
    assert_eq!(world.group_list[0].pos, cell);
    assert_eq!(
        world.group_list[1].pos,
        Chaptercellpos { row: 2, column: 2 }
    );
    assert_eq!(
        (world.goods_list[0].id, world.goods_list[0].count),
        (123, 1)
    );
    assert_eq!(
        world
            .item_list
            .iter()
            .find(|row| row.id == 100)
            .unwrap()
            .count,
        58
    );
    let a: Sc33107 = request(&mut auth, 33106, Cs33106 { id: 11 });
    assert!(a.map.unwrap().state_flag.contains(&1));
    let a = map_op(&mut auth, 26, None, None);
    assert_eq!(a.result, 0);
    assert_eq!(a.id.unwrap().random_id, 1);
    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(saved["battle_packets"]["world_player_exp"], 130);
    let doc: shokaku::player::document::PlayerDocument = serde_json::from_value(saved).unwrap();
    assert!(doc.trained_ship(ship).is_some());
    fs::remove_file(state_path).unwrap();
}

#[test]
fn world_sector_event_and_treasure_survive_relogin() {
    let Some(path) = common::rewrite_fixture(100, 10, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let ship = *snapshot.owned_ship_ids().iter().next().unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["world"] = serde_json::json!({
        "map_id":11, "enter_map_id":11, "map_template":1011001,
        "camp":1, "action_power":200, "action_power_extra":3,
        "last_recover_timestamp":0, "exchange_count":0, "row":2, "column":2,
        "progress":30, "ship_ids":[ship], "world_fleets":{"1":[ship]},
        "active_fleet":1, "fleet_positions":{"1":[2,2]},
        "world_items":{"110011":1},
        "sectors":{"11":{"template":1011001,"enemies":{"210011":[2,3]},"events":{"1":[2,2]},"secured":false}}
    });
    crate::support::state::write(&state_path, doc.to_string()).unwrap();
    let data = common::gamedata_dir();
    let grid: Vec<_> = (0..7)
        .flat_map(|r| (0..7).map(move |c| (r, c, true)))
        .collect();
    fs::write(
        data.join("world_chapter_template.json"),
        serde_json::json!({
            "1011001":{"grids":grid,"difficulty":1},
            "140006":{"grids":grid,"difficulty":6},
            "1001001":{"grids":grid,"port_id":[1,"5 2"]}
        })
        .to_string(),
    )
    .unwrap();
    for (table, rows) in [
        (
            "world_chapter_random",
            r#"{"1":{"entrance_ui":1,"template_id":[[1001001,100,0,9999]]},"20016":{"entrance_ui":3,"hazard_level":6,"enter_cost":100,"template_id":[[140006,100,0,9999]]}}"#,
        ),
        (
            "world_chapter_colormask",
            r#"{"11":{"teasure_chapter":[[110011,20016]]}}"#,
        ),
        (
            "world_chapter_template_reset",
            r#"{"140006":{"transport":0,"transport_colormask":0}}"#,
        ),
        ("world_event_data", r#"{"1":{"effect":[1,999]}}"#),
        (
            "world_effect_data",
            r#"{"1":{"effect_type":1},"999":{"effect_type":11}}"#,
        ),
        ("box_data_template", r#"{"6":{"effect_id":10006,"type":1}}"#),
    ] {
        fs::write(data.join(format!("{table}.json")), rows).unwrap();
    }
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    let cell = Chaptercellpos { row: 2, column: 2 };
    assert_ne!(map_op(&mut auth, 10, Some(999), Some(&cell)).result, 0);
    let first = map_op(&mut auth, 10, Some(1), Some(&cell));
    assert_eq!(first.result, 0);
    assert!(first.drop_list.is_empty());
    let event = first.pos_list[0]
        .item_list
        .iter()
        .find(|item| item.item_type == 22)
        .unwrap();
    assert_eq!(event.effect_list, [999]);
    drop(auth);
    drop(server);
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    let last = map_op(&mut auth, 10, Some(999), Some(&cell));
    assert_eq!(last.drop_list[0].id, 100);
    assert!(
        !last.pos_list[0]
            .item_list
            .iter()
            .any(|item| item.item_type == 22)
    );
    let move_to = |auth: &mut TcpStream, row, column| -> Sc33104 {
        request(
            auth,
            33103,
            Cs33103 {
                act: 1,
                group_id: 1,
                act_arg_1: Some(row),
                act_arg_2: Some(column),
                ..Default::default()
            },
        )
    };
    let moved = move_to(&mut auth, 2, 3);
    assert_eq!(moved.result, 0);
    assert_eq!(
        (moved.action_power, moved.action_power_extra),
        (Some(200), Some(3))
    );
    assert_eq!(map_op(&mut auth, 8, None, None).result, 0);
    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(saved["world"]["round"], 2);
    let retreat = map_op(&mut auth, 14, None, None);
    assert_eq!(retreat.result, 0);
    assert_eq!(
        retreat.ai_act_list[0].move_path,
        std::slice::from_ref(&cell)
    );
    let travel = Cs33103 {
        act: 13,
        group_id: 1,
        act_arg_1: Some(20016),
        act_arg_2: Some(11),
        pos_list: vec![cell],
    };
    let arrived: Sc33104 = request(&mut auth, 33103, travel.clone());
    assert_eq!(arrived.result, 0);
    let map: Sc33107 = request(&mut auth, 33106, Cs33106 { id: 20016 });
    let treasure = map
        .map
        .unwrap()
        .pos_list
        .into_iter()
        .find(|cell| cell.item_list.iter().any(|item| item.item_type == 2))
        .unwrap()
        .pos;
    assert_eq!(move_to(&mut auth, treasure.row, treasure.column).result, 0);
    let opened = map_op(&mut auth, 2, None, None);
    assert_eq!(opened.result, 0);
    assert!(!opened.drop_list.is_empty());
    assert!(
        !opened.pos_list[0]
            .item_list
            .iter()
            .any(|item| item.item_type == 2)
    );
    assert_ne!(map_op(&mut auth, 2, None, None).result, 0);
    let returned = map_op(&mut auth, 26, None, None);
    assert_eq!(returned.id.unwrap().random_id, 1);
    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert!(saved["world"]["world_items"]["110011"].is_null());
    assert_eq!(saved["world"]["world_items"]["100"], 40);
    drop(auth);
    drop(server);
    fs::remove_file(state_path).unwrap();
}

#[test]
fn world_new_shop_batch_purchase_is_all_or_nothing() {
    use shokaku::network::router::{Commander, Ctx, FixedClock};
    use shokaku::player::{
        commander_lookup::AuthenticatedProfile, gamedata::GameData, state::PlayerState,
    };
    let tables = common::gamedata_dir();
    fs::write(
        tables.join("world_newshop_data.json"),
        r#"{"11":{"frequency":2,"price_type":12,"price_id":100,"price_num":1,"item_type":12,"item_id":101,"item_num":3},"12":{"frequency":1,"price_type":12,"price_id":100,"price_num":2,"item_type":12,"item_id":102,"item_num":1}}"#,
    )
    .unwrap();
    let data = GameData::load(&tables).unwrap();
    let state_path = tables.join("state.json");
    fs::write(&state_path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
    let state = PlayerState::load(
        &state_path,
        Region::Jp,
        AuthenticatedProfile {
            account_id: 77,
            commander_id: 77,
            level: 1,
        },
        &Default::default(),
    )
    .unwrap();
    assert!(
        state
            .write(Some(77), |doc| {
                let mut world = shokaku::world::state::WorldProgress::default();
                world.world_items.insert(100, 4);
                doc.world = Some(world);
                Ok::<_, ()>(())
            })
            .unwrap()
            .is_ok()
    );
    let ctx = Ctx {
        player_state: Some(&state),
        snapshot: None,
        grant: None,
        gamedata: Some(&data),
        clock: &FixedClock(1_706_713_200),
    };
    let buy = |goods: &[(u32, u32)]| {
        shokaku::world::economy::batch_shopping(
            &ctx,
            Commander(77),
            Cs33411 {
                shop_type: 2,
                goods_list: goods
                    .iter()
                    .map(|&(key, value)| Kvdata { key, value })
                    .collect(),
            },
        )
        .unwrap()
    };
    let items = || {
        state
            .read(Some(77), |doc| {
                let world = doc.world.as_ref().unwrap();
                (
                    world.world_items.get(&100).copied(),
                    world.world_items.get(&101).copied(),
                    world.world_items.get(&102).copied(),
                )
            })
            .unwrap()
    };

    let bought = buy(&[(11, 2), (12, 1)]);
    assert_eq!(bought.result, 0);
    assert_eq!(
        bought
            .drop_list
            .iter()
            .map(|drop| (drop.r#type, drop.id, drop.number))
            .collect::<Vec<_>>(),
        vec![(12, 101, 6), (12, 102, 1)]
    );
    assert_eq!(items(), (Some(0), Some(6), Some(1)));

    // Sold-out, unknown, empty and zero-count baskets are rejected without spending.
    assert!(
        state
            .write(Some(77), |doc| {
                doc.world.as_mut().unwrap().world_items.insert(100, 5);
                Ok::<_, ()>(())
            })
            .unwrap()
            .is_ok()
    );
    for goods in [
        &[(11, 1)][..],
        &[(12, 1)][..],
        &[][..],
        &[(99, 1)][..],
        &[(11, 0)][..],
    ] {
        let rejected = buy(goods);
        assert_ne!(rejected.result, 0);
        assert!(rejected.drop_list.is_empty());
    }
    assert_eq!(items(), (Some(5), Some(6), Some(1)));
    drop(state);
    fs::remove_dir_all(tables).unwrap();
}
