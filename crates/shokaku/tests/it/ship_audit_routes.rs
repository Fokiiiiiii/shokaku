use crate::common;

use prost::Message;
use shokaku::{
    equipment::spweapon,
    inventory::ledger::{Drop, DropKind, Inventory},
    login::{
        Region,
        new_account::{NewAccount, generate_created_without_data},
        snapshot::Snapshot,
    },
    network::router::{Commander, Ctx, FixedClock},
    player::{gamedata::GameData, state::PlayerState},
    proto::*,
    protocol::encode_frame,
    ship::{meta_character, meta_repair},
};
use std::{fs, path::Path};

#[test]
fn assist_lookup_preserves_request_order_and_mode() {
    let dir = common::gamedata_dir();
    let snapshot = fixture(&dir, 20);
    let state = load_state(&dir, &snapshot);
    fs::write(
        dir.join("ship_data_statistics.json"),
        r#"{"101171":{"name":"Ship","nationality":1}}"#,
    )
    .unwrap();
    fs::write(
        dir.join("player_assists.json"),
        r#"{"8":{
        "sham":{"id":81,"template_id":101171,"level":65},
        "guild":{"id":82,"template_id":101171,"level":72,"equipment":[20]}
    }}"#,
    )
    .unwrap();
    let data = GameData::load(&dir).unwrap();
    let ctx = ctx(&snapshot, &state, &data);
    let request = |kind| {
        shokaku::player::assist::route(
            &ctx,
            COMMANDER,
            Cs12301 {
                r#type: kind,
                id_list: vec![99, 8, 8, 97],
            },
        )
        .unwrap()
        .ship_list
    };
    let guild = request(1);
    assert_eq!(
        guild.iter().map(|ship| ship.id).collect::<Vec<_>>(),
        [0, 82, 82, 0]
    );
    assert_eq!(guild[1].level, 72);
    assert_eq!(guild[1].equip_info_list[0].id, 20);
    assert_eq!(request(0)[1].id, 81);
}

const COMMANDER: Commander = Commander(190001);
const CLOCK: FixedClock = FixedClock(1_700_000_000);

fn fixture(dir: &Path, spweapon_capacity: u32) -> Snapshot {
    let snapshot = generate_created_without_data(
        NewAccount {
            name: "Fresh".into(),
            ship_id: 101171,
            account_id: COMMANDER.0,
            now: CLOCK.0,
        },
        Region::Jp,
    )
    .unwrap();
    let mut frames = Vec::new();
    for frame in snapshot.frames() {
        let mut payload = frame.payload.clone();
        if frame.packet_id == 14001 {
            let mut bag = Sc14001::decode(payload.as_slice()).unwrap();
            bag.spweapon_bag_size = spweapon_capacity;
            bag.spweapon_list = vec![Spweaponinfo {
                id: 100,
                template_id: 100,
                ..Default::default()
            }];
            payload = bag.encode_to_vec();
        }
        frames.extend(encode_frame(frame.packet_id, frame.packet_index, &payload).unwrap());
    }
    let path = dir.join("login.frames");
    fs::write(&path, frames).unwrap();
    Snapshot::load(path, Region::Jp, COMMANDER.0).unwrap()
}

fn load_state(dir: &Path, snapshot: &Snapshot) -> PlayerState {
    let profile = snapshot.authenticated_profile(COMMANDER.0).unwrap();
    let path = dir.join("player.json");
    if !path.exists() {
        fs::write(
            &path,
            serde_json::json!({
                "region": "JP", "account_id": COMMANDER.0, "commander_id": profile.commander_id,
                "exercise": shokaku::player::exercise::ExerciseData::default(),
                "guild_membership": "not_joined",
            })
            .to_string(),
        )
        .unwrap();
    }
    PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap()
}

fn ctx<'a>(snapshot: &'a Snapshot, state: &'a PlayerState, data: &'a GameData) -> Ctx<'a> {
    Ctx {
        grant: None,
        player_state: Some(state),
        snapshot: Some(snapshot),
        gamedata: Some(data),
        clock: &CLOCK,
    }
}

fn inventory(snapshot: &Snapshot) -> Inventory {
    Inventory::from_login(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap()
}

fn projected_login(snapshot: &Snapshot, state: &PlayerState, id: u16) -> Vec<u8> {
    use shokaku::protocol::{Frame, read_frame};
    let login = state
        .read(Some(COMMANDER.0), |doc| {
            shokaku::login::projection::project(
                snapshot,
                COMMANDER.0,
                &Frame {
                    marker: 0,
                    packet_id: 11001,
                    packet_index: 1,
                    payload: vec![8, 0],
                },
                doc,
                CLOCK.0,
            )
            .unwrap()
        })
        .unwrap();
    let mut bytes = login.as_slice();
    while let Some(frame) = read_frame(&mut bytes).unwrap() {
        if frame.packet_id == id {
            return frame.payload;
        }
    }
    panic!("missing login packet {id}");
}

#[test]
fn meta_awakening_and_equipment_skin_transfer_survive_login() {
    use shokaku::{ship::dockyard, wire::WireMessage};

    let dir = common::gamedata_dir();
    let snapshot = fixture(&dir, 20);
    let state = load_state(&dir, &snapshot);
    let template_id = 9704014;
    for (name, content) in [
        (
            "ship_data_template",
            r#"{"9704014":{"group_type":97040,"can_get_proficency":1,"equip_1":[1],"equip_3":[1]}}"#,
        ),
        (
            "ship_data_statistics",
            r#"{"9704014":{"name":"META","rarity":5,"nationality":97}}"#,
        ),
        (
            "ship_level",
            r#"{"105":{"level":105,"exp":100,"need_item_rarity5":[[2,9001,1]]},"106":{"level":106,"exp":100},"110":{"level":110,"level_limit":1}}"#,
        ),
        ("equip_skin_template", r#"{"12":{"equip_type":[1]}}"#),
    ] {
        fs::write(dir.join(format!("{name}.json")), content).unwrap();
    }
    let inv = inventory(&snapshot);
    state
        .write(Some(COMMANDER.0), |doc| {
            for (id, with_skin) in [(501001, true), (501002, false)] {
                let mut ship = WireMessage::parse(
                    &Shipinfo {
                        id,
                        template_id,
                        level: 105,
                        exp: 120,
                        max_level: 105,
                        ..Default::default()
                    }
                    .encode_to_vec(),
                )
                .unwrap();
                if with_skin {
                    ship.set_length_delimited(5, vec![8, 42, 16, 12]);
                    doc.meta_ship_updates.insert(id, ship.encode());
                } else {
                    doc.regular_build_exchange_ships.insert(id, ship.encode());
                }
            }
            doc.inventory = Some(
                inv.grant(
                    &Default::default(),
                    &[Drop {
                        kind: DropKind::Item,
                        id: 9001,
                        count: 1,
                    }],
                )
                .unwrap(),
            );
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();
    let data = GameData::load(&dir).unwrap();
    let context = ctx(&snapshot, &state, &data);
    assert_eq!(
        dockyard::upgrade_max_level(&context, COMMANDER, Cs12038 { ship_id: 501001 })
            .unwrap()
            .result,
        0
    );
    for (ship_id, pos, equip_skin_id) in [(501001, 1, 0), (501002, 3, 12)] {
        let response = dockyard::equip_skin(
            &context,
            COMMANDER,
            Cs12036 {
                ship_id,
                pos,
                equip_skin_id,
            },
        )
        .unwrap();
        assert_eq!(response.result, 0);
    }
    drop(state);
    let state = load_state(&dir, &snapshot);
    let payload = projected_login(&snapshot, &state, 12001);
    let ships = Sc12001::decode(payload.as_slice()).unwrap().shiplist;
    let source = ships.iter().find(|ship| ship.id == 501001).unwrap();
    let target = ships.iter().find(|ship| ship.id == 501002).unwrap();
    assert_eq!((source.max_level, source.level, source.exp), (110, 106, 20));
    assert_eq!(
        (
            source.equip_info_list[0].id,
            source.equip_info_list[0].skin_id
        ),
        (42, 0)
    );
    assert_eq!(
        (
            target.equip_info_list[2].id,
            target.equip_info_list[2].skin_id
        ),
        (0, 12)
    );
    state
        .read(Some(COMMANDER.0), |doc| {
            assert_eq!(
                inv.effective(doc.inventory.as_ref().unwrap())
                    .balance(DropKind::Item, 9001),
                0
            );
            assert!(!doc.equipment_skin_deltas.contains_key(&12));
        })
        .unwrap();
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn compensation_notification_uses_persisted_rewards_and_expiry() {
    let dir = common::gamedata_dir();
    let snapshot = fixture(&dir, 20);
    let state = load_state(&dir, &snapshot);
    state
        .write(Some(COMMANDER.0), |doc| {
            let rewards = [(1, CLOCK.0 + 50, 0), (2, CLOCK.0 + 100, 1), (3, CLOCK.0, 0)]
                .map(|(id, timestamp, attach_flag)| {
                    (
                        id,
                        TimeRewardInfo {
                            id,
                            timestamp,
                            attach_flag,
                            ..Default::default()
                        }
                        .encode_to_vec(),
                    )
                })
                .into();
            doc.compensation = Some(shokaku::mail::compensation::CompensationState { rewards });
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();
    drop(state);
    let state = load_state(&dir, &snapshot);
    let payload = projected_login(&snapshot, &state, 30101);
    let notification = Sc30101::decode(payload.as_slice()).unwrap();
    assert_eq!(
        (notification.number, notification.max_timestamp),
        (1, CLOCK.0 + 100)
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn newly_owned_meta_ship_can_repair_break_out_and_train() {
    let dir = common::gamedata_dir();
    let snapshot = fixture(&dir, 20);
    let state = load_state(&dir, &snapshot);
    for (name, json) in [
        (
            "ship_data_template",
            r#"{"970001":{"group_type":97000,"buff_list":[201]},"970002":{"group_type":97000,"buff_list":[201,202]}}"#,
        ),
        ("ship_meta_breakout", r#"{"1":970001,"2":970002}"#),
        (
            "ship_meta_breakout_rows",
            r#"{"970001":{"breakout_id":970002,"level":1,"repair":5,"gold":0,"item1":0,"item1_num":0}}"#,
        ),
        (
            "ship_meta_repair",
            r#"{"700":{"item_id":9001,"item_num":1,"repair_exp":5}}"#,
        ),
        (
            "ship_strengthen_meta",
            r#"{"97000":{"repair_cannon":[700]}}"#,
        ),
        ("skill_data_template", r#"{"202":{"max_level":10}}"#),
    ] {
        fs::write(dir.join(format!("{name}.json")), json).unwrap();
    }
    let data = GameData::load(&dir).unwrap();
    let ship_id = 501001;
    assert!(!snapshot.owned_ship_ids().contains(&ship_id));
    state
        .write(Some(COMMANDER.0), |doc| {
            let ship = Shipinfo {
                id: ship_id,
                template_id: 970001,
                level: 10,
                skill_id_list: vec![Shipskill {
                    skill_id: 201,
                    skill_lv: 2,
                    skill_exp: 10,
                }],
                ..Default::default()
            };
            doc.meta_ship_updates.insert(ship_id, ship.encode_to_vec());
            doc.inventory = Some(
                inventory(&snapshot)
                    .grant(
                        &Default::default(),
                        &[Drop {
                            kind: DropKind::Item,
                            id: 9001,
                            count: 1,
                        }],
                    )
                    .unwrap(),
            );
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();
    let context = ctx(&snapshot, &state, &data);
    assert_eq!(
        meta_repair::repair(
            &context,
            COMMANDER,
            Cs63301 {
                ship_id,
                repair_id: 700
            }
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        meta_character::energy(&context, COMMANDER, Cs63303 { ship_id })
            .unwrap()
            .result,
        0
    );
    assert_eq!(
        meta_character::switch(
            &context,
            COMMANDER,
            Cs63307 {
                ship_id,
                skill_id: 202
            }
        )
        .unwrap()
        .result,
        0
    );
    drop(state);
    let state = load_state(&dir, &snapshot);
    let tactics = meta_character::tactics_info(
        &ctx(&snapshot, &state, &data),
        COMMANDER,
        Cs63313 { ship_id },
    )
    .unwrap();
    assert_eq!(tactics.skill_id, 202);
    assert_eq!(
        tactics
            .skill_exp
            .iter()
            .map(|skill| (skill.skill_id, skill.exp))
            .collect::<Vec<_>>(),
        [(201, 10), (202, 0)]
    );
    assert_eq!(
        state
            .read(Some(COMMANDER.0), |doc| doc.meta_ship_repairs[&ship_id]
                .clone())
            .unwrap(),
        [700]
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn special_equipment_crafts_through_multiple_stages_and_uses_expanded_storage() {
    let dir = common::gamedata_dir();
    let snapshot = fixture(&dir, 1);
    let state = load_state(&dir, &snapshot);
    for (name, json) in [
        (
            "ship_data_template",
            r#"{"101":{"group_type":10},"111":{"group_type":11}}"#,
        ),
        (
            "ship_data_statistics",
            r#"{"101":{"name":"Allowed","type":1,"nationality":1},"111":{"name":"Other","type":1,"nationality":1}}"#,
        ),
        (
            "item_data_statistics",
            r#"{"9001":{"name":"Points","usage":"usage_spweapon","usage_arg":[39]},"9002":{"name":"Parts"}}"#,
        ),
        (
            "spweapon_data_statistics",
            r#"{"100":{"next":101,"upgrade_id":1,"usability":[1],"unique":10,"rarity":3},"101":{"base":100,"prev":100,"next":102,"upgrade_id":2},"102":{"base":100,"prev":101,"next":103,"upgrade_id":3},"103":{"base":100,"prev":102,"next":0,"upgrade_id":4,"rarity":4}}"#,
        ),
        (
            "spweapon_upgrade",
            r#"{"1":{"create_use_pt":10,"create_use_item":[[9002,1]],"upgrade_use_pt":8,"upgrade_use_item":[[9002,1]]},"2":{"upgrade_use_pt":15,"upgrade_use_item":[[9002,2]]},"3":{"upgrade_use_pt":5,"upgrade_use_item":[[9002,1]]}}"#,
        ),
    ] {
        fs::write(dir.join(format!("{name}.json")), json).unwrap();
    }
    let data = GameData::load(&dir).unwrap();
    let inv = inventory(&snapshot);
    state
        .write(Some(COMMANDER.0), |doc| {
            for (id, template_id) in [(501001, 101), (501002, 111)] {
                let ship = Shipinfo {
                    id,
                    template_id,
                    level: 10,
                    ..Default::default()
                };
                doc.regular_build_exchange_ships
                    .insert(id, ship.encode_to_vec());
            }
            doc.inventory = Some(
                inv.grant(
                    &Default::default(),
                    &[
                        Drop {
                            kind: DropKind::Item,
                            id: 9001,
                            count: 1,
                        },
                        Drop {
                            kind: DropKind::Item,
                            id: 9002,
                            count: 5,
                        },
                    ],
                )
                .unwrap(),
            );
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();

    let context = ctx(&snapshot, &state, &data);
    let request = Cs14209 {
        template_id: 100,
        item_id_list: vec![9001],
        spweapon_id_list: Vec::new(),
    };
    assert_eq!(
        spweapon::craft(&context, COMMANDER, request.clone())
            .unwrap()
            .result,
        1
    );
    state
        .write(Some(COMMANDER.0), |doc| {
            doc.normal_shop = Some(shokaku::shop::normal::NormalShopState {
                capacities: [(0, 1)].into(),
                ..Default::default()
            });
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();
    let response = spweapon::craft(&context, COMMANDER, request).unwrap();
    assert_eq!(response.result, 0);
    let weapon = response.spweapon.unwrap();
    assert_eq!((weapon.template_id, weapon.pt), (102, 6));
    for (ship_id, result) in [(501002, 1), (501001, 0)] {
        let request = Cs14201 {
            ship_id,
            spweapon_id: weapon.id,
        };
        assert_eq!(
            spweapon::equip(&context, COMMANDER, request)
                .unwrap()
                .result,
            result
        );
    }

    let response = spweapon::equip(
        &context,
        COMMANDER,
        Cs14201 {
            ship_id: 501001,
            spweapon_id: 0,
        },
    )
    .unwrap();
    assert_eq!(response.result, 0);

    drop(state);
    let state = load_state(&dir, &snapshot);
    state
        .read(Some(COMMANDER.0), |doc| {
            let equipment = doc.spweapons.as_ref().unwrap();
            assert_eq!(equipment.owners[&weapon.id], 0);
            assert_eq!(
                Spweaponinfo::decode(equipment.weapons[&weapon.id].as_slice()).unwrap(),
                weapon
            );
            let ledger = doc.inventory.as_ref().unwrap();
            assert!(!ledger.deltas.iter().any(|delta| delta.id == 9001));
            assert!(
                ledger
                    .deltas
                    .iter()
                    .any(|delta| delta.id == 9002 && delta.amount == 1)
            );
        })
        .unwrap();
    fs::remove_dir_all(dir).unwrap();
}
