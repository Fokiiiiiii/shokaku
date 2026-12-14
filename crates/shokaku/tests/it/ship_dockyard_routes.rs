use crate::common;

use shokaku::{
    login::{Region, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    player::gamedata::GameData,
    player::state::PlayerState,
    proto::{Cs12027, Cs12029, Cs12036, Cs12038},
    ship::dockyard as ship_dockyard,
};
use std::fs;

#[test]
fn dockyard_upgrade_skin_awaken_and_query_flow() {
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
    let initial_level = initial_ship.last_varint(3).unwrap() as u32;
    while initial_ship.repeated(5).count() < 5 {
        initial_ship.fields.push(shokaku::wire::WireField {
            tag: 5,
            value: shokaku::wire::WireValue::LengthDelimited(vec![8, 0, 16, 0]),
        });
    }
    assert!(
        state
            .write(Some(commander.0), |doc| {
                doc.ship_advancement.insert(ship_id, initial_ship.encode());
                doc.equipment_skin_rows.insert(
                    3001,
                    prost::Message::encode_to_vec(&shokaku::proto::Equipskininfo {
                        id: 3001,
                        count: 1,
                    }),
                );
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
                "buff_list": [200],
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
                "level": initial_level,
                "use_char_num": 0,
                "use_gold": 0,
                "use_item": []
            }
        })
        .to_string(),
    )
    .unwrap();
    fs::write(
        data_path.join("equip_skin_template.json"),
        r#"{"3001":{"equip_type":[42]}}"#,
    )
    .unwrap();
    let levels = (105..=110)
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

    assert_eq!(
        ship_dockyard::upgrade_star(
            &ctx,
            commander,
            Cs12027 {
                ship_id,
                material_id_list: Vec::new(),
            },
        )
        .unwrap()
        .result,
        0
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
    fs::remove_dir_all(data_path).unwrap();
}
