use crate::common;

use prost::Message;
use shokaku::{
    gm::admin::{self, Action, Stock},
    login::{Region, projection, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    player::gamedata::GameData,
    player::state::PlayerState,
    proto::{
        Cs12006, Cs12027, Cs12029, Cs12036, Cs12038, Cs22011, EquipskinInfo, ItemInfo, Sc14001,
        Sc14101, Shipinfo, Shipskill, StrengthInfo, TransformInfo,
    },
    protocol::{Frame, read_frame},
    ship::dockyard as ship_dockyard,
};
use std::fs;

#[test]
fn dockyard_changes_survive_reload_and_skin_removal() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&snapshot_path, &snapshot);
    drop(server);
    let state = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    let commander = Commander(190001);
    let ship_id = *snapshot.owned_ship_ids().iter().next().unwrap();
    let ship_bytes = state
        .read(Some(commander.0), |doc| {
            shokaku::login::roster::Roster::new(&snapshot, None, doc).ship_bytes(ship_id)
        })
        .flatten()
        .unwrap();
    let mut initial_ship = shokaku::wire::WireMessage::parse(&ship_bytes).unwrap();
    let original_template = initial_ship.last_varint(2).unwrap() as u32;
    initial_ship.set_varint(3, 1);
    initial_ship.set_varint(4, 0);
    initial_ship.set_varint(19, 105);
    while initial_ship.repeated(5).count() < 5 {
        initial_ship.fields.push(shokaku::wire::WireField {
            tag: 5,
            value: shokaku::wire::WireValue::LengthDelimited(vec![8, 0, 16, 0]),
        });
    }
    initial_ship
        .fields
        .iter_mut()
        .find(|field| field.tag == 5)
        .unwrap()
        .value = shokaku::wire::WireValue::LengthDelimited(vec![8, 1, 16, 0]);
    let material_id = snapshot.owned_ship_ids().last().unwrap() + 1;
    let equipment_id = 900_001;
    let mut material = initial_ship.clone();
    material.set_varint(1, u64::from(material_id));
    material.set_varint(8, 0);
    material.fields.retain(|field| field.tag != 5);
    let mut slot = shokaku::wire::WireMessage::default();
    slot.set_varint(1, 900_002);
    slot.set_varint(2, 3003);
    let progress = Shipinfo {
        id: ship_id,
        template_id: original_template,
        level: 1,
        transform_list: vec![TransformInfo { id: 700, level: 1 }],
        strength_list: vec![StrengthInfo { id: 2, exp: 77 }],
        skill_id_list: vec![Shipskill {
            skill_id: 200,
            skill_lv: 4,
            skill_exp: 20,
        }],
        ..Default::default()
    };
    material.fields.push(shokaku::wire::WireField {
        tag: 5,
        value: shokaku::wire::WireValue::LengthDelimited(slot.encode()),
    });
    assert!(
        state
            .write(Some(commander.0), |doc| {
                doc.ship_advancement.insert(ship_id, initial_ship.encode());
                doc.ship_advancement.insert(material_id, material.encode());
                doc.ship_development
                    .insert(ship_id, progress.encode_to_vec());
                doc.ship_equipment_build
                    .get_or_insert_with(Default::default)
                    .ships
                    .entry(material_id)
                    .or_default()
                    .insert(
                        1,
                        shokaku::ship::equipment_build_quick::EquippedItem {
                            id: equipment_id,
                            skin_id: 3002,
                        },
                    );
                doc.equipment_skin_rows.insert(
                    3001,
                    prost::Message::encode_to_vec(&shokaku::proto::Equipskininfo {
                        id: 3001,
                        count: 1,
                    }),
                );
                crate::support::state::grant_item(doc, 16501);
                Ok::<_, ()>(())
            })
            .unwrap()
            .is_ok()
    );

    let data_path = common::gamedata_dir();
    let target_template = 999_999;
    let mut templates = serde_json::Map::new();
    for (id, max_level) in [(original_template, 105), (target_template, 105)] {
        templates.insert(
            id.to_string(),
            serde_json::json!({
                "group_type": 10,
                "max_level": max_level,
                "can_get_proficency": 1,
                "buff_list": if id == original_template { vec![200] } else { vec![200, 201] },
                "equip_1": [42],
                "equip_2": [42],
                "equip_3": [42],
                "equip_4": [42],
                "equip_5": [42]
            }),
        );
    }
    fs::write(
        data_path.join("ship_data_template.json"),
        serde_json::Value::Object(templates).to_string(),
    )
    .unwrap();
    let stats = serde_json::json!({
        original_template.to_string(): {"name":"Test ship","nationality":1,"rarity":4},
        target_template.to_string(): {"name":"Test ship II","nationality":1,"rarity":4}
    });
    fs::write(
        data_path.join("ship_data_statistics.json"),
        stats.to_string(),
    )
    .unwrap();
    fs::write(
        data_path.join("ship_data_breakout.json"),
        serde_json::json!({
            original_template.to_string(): {
                "breakout_id": target_template,
                "level": 2,
                "use_char_num": 1,
                "use_gold": 0,
                "use_item": []
            }
        })
        .to_string(),
    )
    .unwrap();
    fs::write(
        data_path.join("equip_data_template.json"),
        r#"{"900001":{"type":42}}"#,
    )
    .unwrap();
    fs::write(
        data_path.join("equip_skin_template.json"),
        r#"{"3001":{"equip_type":[42]}}"#,
    )
    .unwrap();
    fs::write(
        data_path.join("gameset.json"),
        r#"{"ship_exp_books":{"key_value":0,"description":[16501]}}"#,
    )
    .unwrap();
    fs::write(
        data_path.join("item_data_statistics.json"),
        r#"{"16501":{"name":"Test EXP book","usage_arg":125}}"#,
    )
    .unwrap();
    let levels = (1..=2)
        .chain(105..=110)
        .map(|level| {
            (
                level.to_string(),
                serde_json::json!({
                    "level": level,
                    "exp": 100,
                    "level_limit": if level == 110 { 1 } else { 0 },
                    "need_item_rarity4": []
                }),
            )
        })
        .collect::<serde_json::Map<_, _>>();
    fs::write(
        data_path.join("ship_level.json"),
        serde_json::Value::Object(levels).to_string(),
    )
    .unwrap();
    let data = GameData::load(&data_path).unwrap();
    let clock = FixedClock(3_000_000);
    let ctx = Ctx {
        grant: None,
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &clock,
    };

    let query = ship_dockyard::ship_query(
        &ctx,
        commander,
        Cs12029 {
            id: original_template,
            num: 1,
        },
    )
    .unwrap();
    assert_eq!(query.result, 0);
    assert_eq!(query.ship_list.len(), 1);
    assert_eq!(query.ship_list[0].id, ship_id);

    let set = admin::action(
        &ctx,
        commander,
        Action::SetCount {
            kind: Stock::Equipment,
            id: equipment_id,
            count: 10,
        },
    )
    .unwrap_or_else(|error| panic!("{}", error.message));
    assert_eq!(set.response.result, 0);
    let add = admin::command(&ctx, commander, &format!("equip add {equipment_id} 2"));
    assert_eq!(add.response.result, 0);

    assert_eq!(
        shokaku::fleet::naval_academy::use_ship_exp_books(
            &ctx,
            commander,
            Cs22011 {
                ship_id,
                books: vec![ItemInfo { id: 16501, num: 1 }],
            }
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        ship_dockyard::upgrade_star(
            &ctx,
            commander,
            Cs12027 {
                ship_id,
                material_id_list: vec![material_id],
            },
        )
        .unwrap()
        .result,
        0
    );
    let upgraded = state
        .read(Some(commander.0), |doc| {
            shokaku::wire::WireMessage::parse(&doc.ship_rows[&ship_id].body).unwrap()
        })
        .unwrap();
    assert_eq!(upgraded.last_varint(3), Some(2));
    assert_eq!(upgraded.last_varint(4), Some(25));
    assert!(
        upgraded
            .repeated(10)
            .filter_map(|value| value.as_bytes().and_then(shokaku::wire::WireMessage::parse))
            .any(|skill| skill.last_varint(1) == Some(201))
    );
    assert_eq!(
        ship_dockyard::equip_skin(
            &ctx,
            commander,
            Cs12036 {
                ship_id,
                equip_skin_id: 3001,
                pos: 1,
            },
        )
        .unwrap()
        .result,
        0
    );
    assert!(
        state
            .write(Some(commander.0), |doc| {
                let mut ship =
                    shokaku::wire::WireMessage::parse(&doc.ship_rows[&ship_id].body).unwrap();
                ship.set_varint(3, 105);
                ship.set_varint(19, 105);
                ship.set_varint(4, 0);
                doc.ship_rows.get_mut(&ship_id).unwrap().body = ship.encode();
                Ok::<_, ()>(())
            })
            .unwrap()
            .is_ok()
    );
    assert_eq!(
        ship_dockyard::upgrade_max_level(&ctx, commander, Cs12038 { ship_id })
            .unwrap()
            .result,
        0
    );

    let saved = state
        .read(Some(commander.0), |doc| {
            shokaku::wire::WireMessage::parse(&doc.ship_rows[&ship_id].body).unwrap()
        })
        .unwrap();
    assert_eq!(saved.last_varint(2), Some(target_template as u64));
    assert_eq!(saved.last_varint(19), Some(110));
    assert_eq!(
        state.read(Some(commander.0), |doc| {
            doc.saved_ship_slots(ship_id).unwrap()[&1].skin_id
        }),
        Some(3001)
    );
    assert_eq!(
        state.read(Some(commander.0), |doc| doc
            .equipment_skin_rows
            .get(&3001)
            .map(|bytes| {
                <shokaku::proto::Equipskininfo as prost::Message>::decode(bytes.as_slice())
                    .unwrap()
                    .count
            })),
        Some(None)
    );
    for equip_id in [equipment_id, 0] {
        assert_eq!(
            shokaku::ship::equipment_build_quick::route_equip(
                &ctx,
                commander,
                Cs12006 {
                    ship_id,
                    equip_id,
                    pos: 1,
                    r#type: 0
                },
            )
            .unwrap()
            .result,
            0,
        );
        assert_eq!(
            state.read(Some(commander.0), |doc| doc
                .saved_ship_slots(ship_id)
                .unwrap()[&1]
                .skin_id),
            Some(3001)
        );
    }
    drop(state);
    let reloaded = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    let login = reloaded
        .read(Some(commander.0), |doc| {
            projection::project(
                &snapshot,
                commander.0,
                &Frame {
                    marker: 0,
                    packet_id: 11001,
                    packet_index: 1,
                    payload: vec![8, 0],
                },
                doc,
                clock.0,
            )
            .unwrap()
        })
        .unwrap();
    let mut input = login.as_slice();
    let frames: Vec<_> = std::iter::from_fn(|| read_frame(&mut input).unwrap()).collect();
    let payload = |id| {
        frames
            .iter()
            .find(|frame| frame.packet_id == id)
            .unwrap()
            .payload
            .as_slice()
    };
    let bag = Sc14001::decode(payload(14001)).unwrap();
    assert_eq!(
        bag.equip_list
            .iter()
            .find(|item| item.id == equipment_id)
            .unwrap()
            .count,
        13
    );
    assert!(!bag.equip_list.iter().any(|item| item.id == 900_002));
    let skins = Sc14101::decode(payload(14101)).unwrap();
    assert!(
        skins
            .equip_skin_list
            .iter()
            .any(|item| item.id == 3002 && item.count == 1)
    );
    assert!(
        !skins
            .equip_skin_list
            .iter()
            .any(|item| matches!(item.id, 3001 | 3003) && item.count != 0)
    );
    let dock: Vec<_> = frames
        .iter()
        .filter(|frame| matches!(frame.packet_id, 12001 | 12010))
        .flat_map(|frame| {
            shokaku::wire::WireMessage::parse(&frame.payload)
                .unwrap()
                .fields
        })
        .filter(|field| field.tag == 1)
        .filter_map(|field| shokaku::wire::WireMessage::parse(field.value.as_bytes()?))
        .collect();
    assert!(
        !dock
            .iter()
            .any(|ship| ship.last_varint(1) == Some(u64::from(material_id)))
    );
    let target = dock
        .iter()
        .find(|ship| ship.last_varint(1) == Some(u64::from(ship_id)))
        .unwrap();
    assert_eq!(target.last_varint(2), Some(u64::from(target_template)));
    let equipped =
        EquipskinInfo::decode(target.repeated(5).next().unwrap().as_bytes().unwrap()).unwrap();
    assert_eq!((equipped.id, equipped.skin_id), (0, 3001));
    let ctx = Ctx {
        grant: None,
        player_state: Some(&reloaded),
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &clock,
    };
    let query = ship_dockyard::ship_query(
        &ctx,
        commander,
        Cs12029 {
            id: target_template,
            num: 1,
        },
    )
    .unwrap();
    assert_eq!(query.ship_list.len(), 1);
    assert_eq!(query.ship_list[0].id, ship_id);
    assert_eq!(query.ship_list[0].max_level, 110);
    assert_eq!(query.ship_list[0].strength_list, progress.strength_list);
    assert_eq!(query.ship_list[0].transform_list, progress.transform_list);
    assert_eq!(
        query.ship_list[0].skill_id_list,
        [
            progress.skill_id_list[0].clone(),
            Shipskill {
                skill_id: 201,
                skill_lv: 1,
                skill_exp: 0
            },
        ]
    );
    assert_eq!(
        ship_dockyard::equip_skin(
            &ctx,
            commander,
            Cs12036 {
                ship_id,
                equip_skin_id: 0,
                pos: 1
            },
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        reloaded.read(Some(commander.0), |doc| doc
            .equipment_skin_rows
            .get(&3001)
            .map(|bytes| {
                <shokaku::proto::Equipskininfo as prost::Message>::decode(bytes.as_slice())
                    .unwrap()
                    .count
            })),
        Some(Some(1))
    );
    fs::remove_file(state_path).unwrap();
    fs::remove_dir_all(data_path).unwrap();
}
