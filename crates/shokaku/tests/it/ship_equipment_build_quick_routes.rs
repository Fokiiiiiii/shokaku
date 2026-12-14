use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::{encode_frame, read_frame},
};
use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn equip_code_clear_repeats_normal_removal_before_clearing_special_weapon() {
    use shokaku::login::new_account::{NewAccount, generate_created_without_data};

    let now = 1_700_000_000;
    let snapshot = generate_created_without_data(
        NewAccount {
            name: "Player".into(),
            ship_id: 101171,
            account_id: 190001,
            now,
        },
        Region::Jp,
    )
    .unwrap();
    let roster = Sc12001::decode(snapshot.payload(12001).unwrap()).unwrap();
    let ship = roster
        .shiplist
        .iter()
        .find(|ship| ship.spweapon.is_some())
        .unwrap();
    assert_eq!(ship.equip_info_list.len(), 5);
    let special = ship.spweapon.as_ref().unwrap();
    let mut bag = Sc14001::decode(snapshot.payload(14001).unwrap()).unwrap();
    bag.spweapon_bag_size = 1;
    let fixture = crate::support::temp_dir().join("equip-code-clear.frames");
    let mut frames = Vec::new();
    for frame in snapshot.frames() {
        let payload = if frame.packet_id == 14001 {
            bag.encode_to_vec()
        } else {
            frame.payload.clone()
        };
        frames.extend(encode_frame(frame.packet_id, frame.packet_index, &payload).unwrap());
    }
    fs::write(&fixture, frames).unwrap();
    let snapshot = Snapshot::load(&fixture, Region::Jp, 190001).unwrap();
    let (_server, state_path, _, mut stream) = common::start(&fixture, &snapshot);
    common::login(&mut stream);

    let mut clear_normal = |index, ship_id, pos, expected| {
        common::send(
            &mut stream,
            12006,
            index,
            &Cs12006 {
                ship_id,
                pos,
                equip_id: 0,
                r#type: 0,
            }
            .encode_to_vec(),
        );
        let reply = read_frame(&mut stream).unwrap().unwrap();
        assert_eq!(reply.packet_id, 12007);
        assert_eq!(
            Sc12007::decode(reply.payload.as_slice()).unwrap().result,
            expected,
            "request {index}, ship {ship_id}, slot {pos}",
        );
    };
    for (index, pos) in (1..=10).zip((1..=5).chain(1..=5)) {
        clear_normal(index, ship.id, pos, 0);
    }
    clear_normal(11, ship.id, 6, 1);
    clear_normal(12, 999_999, 1, 1);
    common::send(
        &mut stream,
        14201,
        13,
        &Cs14201 {
            ship_id: ship.id,
            spweapon_id: 0,
        }
        .encode_to_vec(),
    );
    let reply = read_frame(&mut stream).unwrap().unwrap();
    assert_eq!(reply.packet_id, 14202);
    assert_eq!(Sc14202::decode(reply.payload.as_slice()).unwrap().result, 0);

    let document: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(state_path).unwrap()).unwrap();
    let slots = &document.saved_ship_slots(ship.id).unwrap();
    assert_eq!(slots.len(), 5);
    assert!(slots.values().all(|slot| slot.id == 0));
    let counts = document.equipment.unwrap().counts;
    for equipment in &ship.equip_info_list {
        let previous = bag
            .equip_list
            .iter()
            .find(|item| item.id == equipment.id)
            .map_or(0, |item| item.count);
        let removed = ship
            .equip_info_list
            .iter()
            .filter(|item| item.id == equipment.id)
            .count() as u32;
        assert_eq!(counts[&equipment.id], previous + removed);
    }
    assert_eq!(document.spweapons.unwrap().owners[&special.id], 0);
}

#[test]
fn ship_equipment_and_quick_build_finish_persist() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let input = fs::read(path).unwrap();
    let mut frames = input.as_slice();
    let mut output = Vec::new();
    let mut ship_template = 0;
    let mut ship_id = 0;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as u32;
    while let Some(mut frame) = read_frame(&mut frames).unwrap() {
        match frame.packet_id {
            12001 => {
                let mut message = shokaku::wire::WireMessage::parse(&frame.payload).unwrap();
                let field = message
                    .fields
                    .iter_mut()
                    .find(|field| field.tag == 1)
                    .unwrap();
                let shokaku::wire::WireValue::LengthDelimited(bytes) = &mut field.value else {
                    panic!()
                };
                let mut ship = shokaku::wire::WireMessage::parse(bytes).unwrap();
                ship_id = ship.last_varint(1).unwrap() as u32;
                ship_template = ship.last_varint(2).unwrap() as u32;
                ship.fields.retain(|entry| entry.tag != 5);
                *bytes = ship.encode();
                message.fields.retain(|field| field.tag == 1);
                frame.payload = message.encode();
            }
            12024 => {
                let mut message = Sc12024::decode(frame.payload.as_slice()).unwrap();
                message.worklist_count = 3;
                message.worklist_list = (1..=3)
                    .map(|build_id| Buildinfo {
                        time: 1800,
                        finish_time: now + if build_id == 3 { 3600 } else { 1800 },
                        build_id,
                    })
                    .collect();
                frame.payload = message.encode_to_vec();
            }
            14001 => {
                let mut message = Sc14001::decode(frame.payload.as_slice()).unwrap();
                message.equip_list.retain(|item| item.id != 500);
                message.equip_list.push(Equipinfo { id: 500, count: 2 });
                message.equip_list.push(Equipinfo { id: 501, count: 2 });
                frame.payload = message.encode_to_vec();
            }
            15001 => {
                let mut message = Sc15001::decode(frame.payload.as_slice()).unwrap();
                message.item_list.retain(|item| item.id != 15003);
                message.item_list.push(Iteminfo {
                    id: 15003,
                    count: 2,
                });
                frame.payload = message.encode_to_vec();
            }
            _ => {}
        }
        output.extend(encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap());
    }
    let fixture =
        crate::support::temp_dir().join(format!("shokaku-ship-equip-quick-{}", std::process::id()));
    fs::write(&fixture, output).unwrap();
    let snapshot = Snapshot::load(&fixture, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&fixture, &snapshot);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    for id in ["501", "502"] {
        let count = document["equipment"]["counts"][id].as_u64().unwrap_or(0);
        document["equipment"]["counts"][id] = (count + 1).into();
    }
    crate::support::state::write(&state_path, document.to_string()).unwrap();
    let data = common::gamedata_dir();
    fs::write(
        data.join("ship_data_template.json"),
        format!(r#"{{"{ship_template}":{{"group_type":10,"equip_1":[1],"equip_2":[1],"equip_3":[1],"equip_4":[1],"equip_5":[1]}}}}"#),
    )
    .unwrap();
    fs::write(
        data.join("equip_data_template.json"),
        r#"{"500":{"type":1},"502":{"type":1}}"#,
    )
    .unwrap();
    let (_server, mut unauthenticated, mut authenticated) =
        common::launch(&fixture, &state_path, Some(&data));
    let equip = Cs12006 {
        ship_id,
        equip_id: 500,
        pos: 1,
        r#type: 0,
    }
    .encode_to_vec();
    common::rejection_or_silence(&mut unauthenticated, 12006, &equip);
    common::login(&mut authenticated);
    common::send(&mut authenticated, 12006, 1, &equip);
    let response = read_frame(&mut authenticated).unwrap().unwrap();
    assert_eq!(
        (
            response.packet_id,
            Sc12007::decode(response.payload.as_slice()).unwrap().result
        ),
        (12007, 0)
    );
    common::send(
        &mut authenticated,
        12006,
        3,
        &Cs12006 {
            ship_id,
            equip_id: 502,
            pos: 2,
            r#type: 0,
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut authenticated).unwrap().unwrap();
    assert_eq!(
        Sc12007::decode(response.payload.as_slice()).unwrap().result,
        0
    );
    let quick = Cs12008 {
        r#type: 1,
        pos_list: vec![3],
    }
    .encode_to_vec();
    common::send(&mut authenticated, 12008, 2, &quick);
    let response = read_frame(&mut authenticated).unwrap().unwrap();
    let quick_response = Sc12009::decode(response.payload.as_slice()).unwrap();
    assert_eq!(
        (
            response.packet_id,
            quick_response.result,
            quick_response.pos_list
        ),
        (12009, 0, vec![3])
    );
    let document: shokaku::player::document::PlayerDocument =
        crate::support::state::current(&state_path).unwrap();
    assert_eq!(document.saved_ship_slots(ship_id).unwrap()[&1].id, 500);
    let completed_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as u32;
    assert!(document.ship_build_queue.as_ref().unwrap().entries[2].finish_time <= completed_at);
    let inventory = shokaku::inventory::ledger::Inventory::import_packets(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap()
    .effective(document.inventory.as_ref().unwrap());
    assert_eq!(
        inventory.balance(shokaku::inventory::ledger::DropKind::Item, 15003),
        1
    );
    assert_eq!(document.equipment.as_ref().unwrap().counts[&500], 1);
    let login = shokaku::protocol::Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 1,
        payload: vec![8, 1],
    };
    let projected =
        shokaku::login::projection::project(&snapshot, 190001, &login, &document, now).unwrap();
    let mut frames = projected.as_slice();
    loop {
        let frame = read_frame(&mut frames).unwrap().unwrap();
        if frame.packet_id == 14001 {
            let bag = Sc14001::decode(frame.payload.as_slice()).unwrap();
            assert_eq!(
                bag.equip_list
                    .iter()
                    .find(|item| item.id == 501)
                    .unwrap()
                    .count,
                3
            );
            assert!(!bag.equip_list.iter().any(|item| item.id == 502));
            break;
        }
    }
    fs::remove_file(state_path).unwrap();
    let _ = fs::remove_dir_all(data);
    fs::remove_file(fixture).unwrap();
}

#[test]
fn new_account_build_consumes_items_and_collects_after_reload() {
    use shokaku::{
        inventory::ledger::{DropKind, Inventory},
        login::new_account::{NewAccount, generate_created_without_data},
        network::router::{Commander, Ctx, FixedClock},
        player::gamedata::GameData,
        player::state::PlayerState,
        ship::advancement as ship_advancement,
        ship::build as ship_build,
        ship::build_retire as ship_build_retire,
        ship::equipment_build_quick as ship_equipment_build_quick,
        ship::equipment_transform as ship_equipment_transform,
    };
    let snapshot = generate_created_without_data(
        NewAccount {
            name: "Fresh".into(),
            ship_id: 101171,
            account_id: 190001,
            now: 1_700_000_000,
        },
        Region::Jp,
    )
    .unwrap();
    let bag = Sc15001::decode(snapshot.payload(15001).unwrap()).unwrap();
    assert_eq!(
        bag.item_list
            .iter()
            .map(|i| (i.id, i.count))
            .collect::<Vec<_>>(),
        [(20001, 5), (15003, 10), (50002, 10), (50001, 10)]
    );
    let fleets = Sc12101::decode(snapshot.payload(12101).unwrap()).unwrap();
    assert_eq!(
        fleets.group_list.iter().map(|f| f.id).collect::<Vec<_>>(),
        [1, 2, 11, 12]
    );
    let (dir, _) = common::grant_fixture(&[10]);
    fs::write(
        dir.join("ship_data_create_material.json"),
        r#"{"2":{"name":"light","use_gold":600,"use_item":20001,"number_1":1,"exchange_count":1}}"#,
    )
    .unwrap();
    fs::write(
        dir.join("ship_data_group.json"),
        r#"{"10":{"group_type":10,"description":"light"}}"#,
    )
    .unwrap();
    fs::write(
        dir.join("ship_data_template.json"),
        r#"{"101":{"group_type":10,"star":1,"strengthen_id":1,"energy":150,"equip_1":[1]}}"#,
    )
    .unwrap();
    fs::write(
        dir.join("equip_data_template.json"),
        r#"{"500":{"type":1},"501":{"type":2}}"#,
    )
    .unwrap();
    fs::write(
        dir.join("equip_upgrade_data.json"),
        r#"{"10":{"upgrade_from":500,"target_id":501,"coin_consume":20}}"#,
    )
    .unwrap();
    fs::write(
        dir.join("ship_data_statistics.json"),
        r#"{"101":{"name":"Test","nationality":1}}"#,
    )
    .unwrap();
    let data = GameData::load(&dir).unwrap();
    let state_path = dir.join("state.json");
    crate::support::state::write(&state_path, r#"{"region":"JP","account_id":190001,"commander_id":190001,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state =
        PlayerState::load(&state_path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    let clock = FixedClock(1_700_000_000);
    let ctx = Ctx {
        grant: None,
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &clock,
    };
    assert_eq!(
        ship_build_retire::build(
            &ctx,
            Commander(190001),
            Cs12002 {
                id: 2,
                count: 1,
                costtype: 0
            }
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        ship_equipment_build_quick::route_quick_finish(
            &ctx,
            Commander(190001),
            Cs12008 {
                r#type: 1,
                pos_list: vec![1]
            }
        )
        .unwrap()
        .result,
        0
    );
    drop(state);
    let state =
        PlayerState::load(&state_path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    let ctx = Ctx {
        grant: None,
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &clock,
    };
    let doc = state.read(Some(190001), Clone::clone).unwrap();
    let inventory = Inventory::import_packets(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap()
    .effective(doc.inventory.as_ref().unwrap());
    assert_eq!(inventory.balance(DropKind::Item, 20001), 4);
    assert_eq!(inventory.balance(DropKind::Item, 15003), 9);
    assert_eq!(inventory.balance(DropKind::Resource, 1), 2400);
    let request = shokaku::protocol::Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 1,
        payload: vec![8, 0],
    };
    let projected =
        shokaku::login::projection::project(&snapshot, 190001, &request, &doc, 1_700_000_000)
            .unwrap();
    let mut reader = projected.as_slice();
    let mut projected_bag = None;
    while let Some(frame) = read_frame(&mut reader).unwrap() {
        if frame.packet_id == 15001 {
            projected_bag = Some(Sc15001::decode(frame.payload.as_slice()).unwrap());
        }
    }
    let projected_bag = projected_bag.unwrap();
    assert_eq!(
        projected_bag
            .item_list
            .iter()
            .find(|item| item.id == 20001)
            .unwrap()
            .count,
        4
    );
    assert_eq!(
        projected_bag
            .item_list
            .iter()
            .find(|item| item.id == 15003)
            .unwrap()
            .count,
        9
    );
    let results =
        ship_build::route_results(&ctx, Commander(190001), Cs12043 { r#type: 0 }).unwrap();
    assert_eq!(
        results
            .info_list
            .iter()
            .map(|i| (i.pos, i.tid))
            .collect::<Vec<_>>(),
        [(1, 101)]
    );
    let collected = ship_advancement::collect_builds(
        &ctx,
        Commander(190001),
        Cs12025 {
            r#type: 1,
            pos_list: vec![1],
        },
    )
    .unwrap();
    assert_eq!(collected.result, 0);
    assert_eq!(collected.ship_list[0].template_id, 101);
    assert_eq!(collected.ship_list[0].intimacy, 0);
    let ship_id = collected.ship_list[0].id;
    state
        .write(Some(190001), |doc| {
            doc.equipment_inventory_deltas.insert(500, 1);
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();
    assert_eq!(
        ship_equipment_build_quick::route_equip(
            &ctx,
            Commander(190001),
            Cs12006 {
                ship_id,
                equip_id: 500,
                pos: 1,
                r#type: 0,
            }
        )
        .unwrap()
        .result,
        0
    );
    state
        .write(Some(190001), |doc| {
            let mut item = doc.saved_ship_slots(ship_id).unwrap()[&1];
            item.skin_id = 12;
            doc.set_ship_slot(ship_id, 1, item).ok_or(())?;
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();
    assert_eq!(
        ship_equipment_transform::route(
            &ctx,
            Commander(190001),
            Cs14013 {
                ship_id,
                pos: 1,
                upgrade_id: 10,
            }
        )
        .unwrap()
        .result,
        0
    );
    assert!(
        ship_build::route_results(&ctx, Commander(190001), Cs12043 { r#type: 0 })
            .unwrap()
            .info_list
            .is_empty()
    );
    drop(state);
    let state =
        PlayerState::load(&state_path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    let projected = state
        .read(Some(190001), |doc| {
            shokaku::login::projection::project(&snapshot, 190001, &request, doc, clock.0)
        })
        .unwrap()
        .unwrap();
    let mut frames = projected.as_slice();
    let mut found = false;
    let mut in_bag = false;
    while let Some(frame) = read_frame(&mut frames).unwrap() {
        let ships = match frame.packet_id {
            12001 => Sc12001::decode(frame.payload.as_slice()).unwrap().shiplist,
            12010 => Sc12010::decode(frame.payload.as_slice()).unwrap().ship_list,
            14001 => {
                let bag = Sc14001::decode(frame.payload.as_slice()).unwrap();
                in_bag = bag
                    .equip_list
                    .iter()
                    .any(|item| item.id == 501 && item.count == 1);
                continue;
            }
            _ => continue,
        };
        if let Some(ship) = ships.iter().find(|ship| ship.id == ship_id) {
            assert_eq!(
                (ship.equip_info_list[0].id, ship.equip_info_list[0].skin_id),
                (0, 12)
            );
            found = true;
        }
    }
    assert!(found && in_bag);
    assert_eq!(
        state.read(Some(190001), |doc| doc
            .equipment_skin_deltas
            .get(&12)
            .copied()),
        Some(None)
    );
    drop(state);
    fs::remove_dir_all(dir).unwrap();
}
