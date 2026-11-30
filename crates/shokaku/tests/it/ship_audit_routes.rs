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
    let snapshot = fixture(&dir);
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

fn fixture(dir: &Path) -> Snapshot {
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
            bag.spweapon_bag_size = 20;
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

#[test]
fn newly_owned_meta_ship_can_repair_break_out_and_train() {
    let dir = common::gamedata_dir();
    let snapshot = fixture(&dir);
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
fn special_equipment_crafts_through_multiple_stages_and_equips_to_the_right_ship() {
    let dir = common::gamedata_dir();
    let snapshot = fixture(&dir);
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
    let response = spweapon::craft(
        &context,
        COMMANDER,
        Cs14209 {
            template_id: 100,
            item_id_list: vec![9001],
            spweapon_id_list: Vec::new(),
        },
    )
    .unwrap();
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

    drop(state);
    let state = load_state(&dir, &snapshot);
    state
        .read(Some(COMMANDER.0), |doc| {
            let equipment = doc.spweapons.as_ref().unwrap();
            assert_eq!(equipment.owners[&weapon.id], 501001);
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
