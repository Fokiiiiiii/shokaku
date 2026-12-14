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
    fixture_with(dir, spweapon_capacity, |_, _| {})
}

fn fixture_with(dir: &Path, spweapon_capacity: u32, patch: impl Fn(u16, &mut Vec<u8>)) -> Snapshot {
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
        patch(frame.packet_id, &mut payload);
        frames.extend(encode_frame(frame.packet_id, frame.packet_index, &payload).unwrap());
    }
    let path = dir.join("login.frames");
    fs::write(&path, frames).unwrap();
    Snapshot::load(path, Region::Jp, COMMANDER.0).unwrap()
}

#[test]
fn audit_s60_cryptolalia_spends_free_then_paid_gems() {
    let dir = common::gamedata_dir();
    fs::write(
        dir.join("soundstory_template.json"),
        r#"{"1":{"time":"always","cost1":[1,14,120]}}"#,
    )
    .unwrap();
    let snapshot = fixture_with(&dir, 20, |id, payload| {
        if id == 11003 {
            let mut player = Sc11003::decode(payload.as_slice()).unwrap();
            player.resource_list = vec![
                Resource {
                    r#type: 4,
                    num: 100,
                },
                Resource {
                    r#type: 14,
                    num: 30,
                },
            ];
            *payload = player.encode_to_vec();
        }
    });
    let state = load_state(&dir, &snapshot);
    let data = GameData::load(&dir).unwrap();
    let context = ctx(&snapshot, &state, &data);
    for expected in [0, 1] {
        assert_eq!(
            shokaku::ship::collection::unlock_cryptolalia(
                &context,
                COMMANDER,
                Cs16205 {
                    id: 1,
                    cost_type: 1
                },
            )
            .unwrap()
            .ret,
            expected
        );
    }
    drop(state);
    let state = load_state(&dir, &snapshot);
    let payload = projected_login(&snapshot, &state, 11003);
    let player = Sc11003::decode(payload.as_slice()).unwrap();
    assert_eq!(
        player
            .resource_list
            .iter()
            .find(|resource| resource.r#type == 4)
            .unwrap()
            .num,
        10
    );
    assert!(
        !player
            .resource_list
            .iter()
            .any(|resource| resource.r#type == 14 && resource.num != 0)
    );
    assert_eq!(player.soundstory, [1]);
}

#[test]
fn audit_s60_collection_award_uses_current_stars_and_sends_ship_push() {
    let dir = common::gamedata_dir();
    for (name, json) in [
        (
            "storeup_data_template",
            r#"{"2":{"char_list":[20121,10117,30105],"level":[6,12,15],"award_display":[[1,4,50],[3,5240,1],[4,401231,1]]}}"#,
        ),
        (
            "ship_data_template",
            r#"{"101171":{"group_type":10117,"star":5},"401231":{"group_type":40123,"star":5,"energy":150}}"#,
        ),
        (
            "ship_data_statistics",
            r#"{"401231":{"name":"Z23","nationality":4,"rarity":4,"type":1}}"#,
        ),
        ("ship_data_group", r#"{"40123":{"group_type":40123}}"#),
        ("ship_level", r#"{"125":{"level":125}}"#),
        ("intimacy_template", r#"{"7":{"upper_bound":20000}}"#),
    ] {
        fs::write(dir.join(format!("{name}.json")), json).unwrap();
    }
    let snapshot = fixture_with(&dir, 20, |id, payload| {
        if id == 17001 {
            let mut collection = Sc17001::decode(payload.as_slice()).unwrap();
            collection.ship_info_list = [(20121, 5), (10117, 4), (30105, 5)]
                .into_iter()
                .map(|(id, star)| ShipStatisticsInfo {
                    id,
                    star,
                    ..Default::default()
                })
                .collect();
            collection.ship_award_list = vec![ShipStatisticsAward {
                id: 2,
                award_index: vec![1],
            }];
            *payload = collection.encode_to_vec();
        }
    });
    let open = || {
        PlayerState::load_account(
            dir.join("player.redb"),
            Region::Jp,
            snapshot.authenticated_profile(COMMANDER.0).unwrap(),
            snapshot.owned_ship_ids(),
            None,
            Some(&snapshot),
            |_| Ok(()),
        )
        .unwrap()
    };
    let state = open();
    state
        .write(Some(COMMANDER.0), |doc| {
            doc.ship_collection
                .get_or_insert_with(Default::default)
                .awards
                .insert(2, 2);
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();
    let collection = projected_login(&snapshot, &state, 17001);
    let awards = Sc17001::decode(collection.as_slice())
        .unwrap()
        .ship_award_list;
    assert_eq!(awards[0].award_index, [1, 2]);
    let data = GameData::load(&dir).unwrap();
    let request = |award_index| {
        shokaku::ship::collection::collection_award(
            &ctx(&snapshot, &state, &data),
            COMMANDER,
            Cs17005 { id: 2, award_index },
        )
        .unwrap()
    };
    assert_ne!(request(1).response.result, 0);
    let reply = request(3);
    assert_eq!(reply.response.result, 0);
    assert_eq!(reply.pushes.len(), 1);
    assert_eq!(reply.pushes[0].packet_id, 12042);
    let push = Sc12042::decode(reply.pushes[0].payload.as_slice()).unwrap();
    assert_eq!(push.ship_list.len(), 1);
    assert_eq!(push.ship_list[0].template_id, 401231);
    assert_ne!(request(3).response.result, 0);
    drop(state);
    let tables = shokaku::player::database::dump_file(&dir.join("player.redb")).unwrap();
    assert!(tables["collection_awards_current"].get("2").is_some());
    assert!(!tables.contains_key("collection_awards"));
    let state = open();
    assert_ne!(
        shokaku::ship::collection::collection_award(
            &ctx(&snapshot, &state, &data),
            COMMANDER,
            Cs17005 {
                id: 2,
                award_index: 3
            },
        )
        .unwrap()
        .response
        .result,
        0
    );
    let ships = projected_login(&snapshot, &state, 12001);
    assert!(
        Sc12001::decode(ships.as_slice())
            .unwrap()
            .shiplist
            .contains(&push.ship_list[0])
    );
    let collection = projected_login(&snapshot, &state, 17001);
    let awards = Sc17001::decode(collection.as_slice())
        .unwrap()
        .ship_award_list;
    assert_eq!(
        awards
            .iter()
            .find(|entry| entry.id == 2)
            .unwrap()
            .award_index,
        [1, 2, 3]
    );
}

#[test]
fn audit_s60_feast_enter_acknowledges_only_open_events() {
    let dir = common::gamedata_dir();
    fs::write(
        dir.join("activity_template.json"),
        r#"{
        "4963":{"type":104,"time":"stop"},
        "4964":{"type":104,"time":[[[2023,11,13],[0,0,0]],[[2023,11,16],[0,0,0]]]},
        "4965":{"type":104,"time":["timer",[[2023,11,15],[8,0,0]],[[2023,11,16],[0,0,0]]]}
    }"#,
    )
    .unwrap();
    let snapshot = fixture(&dir, 20);
    let state = load_state(&dir, &snapshot);
    let data = GameData::load(&dir).unwrap();
    let context = ctx(&snapshot, &state, &data);
    for (activity_id, cmd, expected) in [(4964, 1, 0), (4963, 1, 1), (4965, 1, 1), (4964, 2, 1)] {
        let reply = shokaku::activity::permanent::operation(
            &context,
            COMMANDER,
            Cs11202 {
                activity_id,
                cmd,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            reply.response.result, expected,
            "activity {activity_id}, cmd {cmd}"
        );
        assert!(reply.response.award_list.is_empty());
        assert!(reply.pushes.is_empty());
    }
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
    Inventory::import_packets(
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
            .read(Some(COMMANDER.0), |doc| {
                let roster = shokaku::login::roster::Roster::new(&snapshot, None, doc);
                let bytes = roster.ship_bytes(ship_id).unwrap();
                let repaired = shokaku::wire::WireMessage::parse(&bytes).unwrap();
                doc.meta_ship_repairs
                    .get(&ship_id)
                    .cloned()
                    .unwrap_or_else(|| {
                        repaired
                            .repeated(22)
                            .map(|v| v.as_varint().unwrap() as u32)
                            .collect()
                    })
            })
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
