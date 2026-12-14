use crate::common;

use prost::Message;
use shokaku::{
    login::{
        Region,
        new_account::{NewAccount, generate_created_without_data},
        projection,
    },
    network::router::{Commander, Ctx, FixedClock},
    player::gamedata::GameData,
    player::state::PlayerState,
    proto::*,
    protocol::{Frame, read_frame},
    ship::development as ship_development,
    ship::dockyard as ship_dockyard,
    ship::equipment_build_quick::EquippedItem,
};
use std::fs;

#[test]
fn enhancing_and_remoulding_return_material_equipment_on_relogin() {
    let clock = FixedClock(1_700_000_000);
    let snapshot = generate_created_without_data(
        NewAccount {
            name: "Fresh".into(),
            ship_id: 101171,
            account_id: 190001,
            now: clock.0,
        },
        Region::Jp,
    )
    .unwrap();
    let dir = common::gamedata_dir();
    for (name, contents) in [
        (
            "ship_data_template",
            r#"{"101":{"group_type":10,"star":1,"strengthen_id":1,"equip_1":[1]},"111":{"group_type":11,"star":1,"strengthen_id":1,"equip_1":[1]}}"#,
        ),
        ("equip_skin_template", r#"{"601":{"equip_type":[1]}}"#),
        (
            "ship_data_statistics",
            r#"{"101":{"name":"Test","nationality":1,"rarity":3}}"#,
        ),
        (
            "ship_data_strengthen",
            r#"{"1":{"durability":[100,100,100,100,100],"level_exp":[100,100,100,100,100],"attr_exp":[10,10,10,10,10]}}"#,
        ),
        (
            "ship_data_trans",
            r#"{"10":{"transform_list":[[[3,9601]]]}}"#,
        ),
        (
            "transform_data_template",
            r#"{"9601":{"max_level":1,"use_ship":1}}"#,
        ),
    ] {
        fs::write(dir.join(format!("{name}.json")), contents).unwrap();
    }
    let data = GameData::load(&dir).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let commander = Commander(190001);
    let target = 501001;
    let material = 501002;
    let login = Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 1,
        payload: vec![8, 0],
    };
    for remould in [false, true] {
        let path = dir.join(format!("{remould}.json"));
        fs::write(
            &path,
            serde_json::json!({
                "region": "JP", "account_id": 190001, "commander_id": profile.commander_id,
                "exercise": shokaku::player::exercise::ExerciseData::default(),
                "guild_membership": "not_joined",
            })
            .to_string(),
        )
        .unwrap();
        let state =
            PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
        assert!(
            state
                .write(Some(commander.0), |doc| {
                    for id in [target, material] {
                        let ship = Shipinfo {
                            id,
                            template_id: if !remould && id == material { 111 } else { 101 },
                            level: 10,
                            equip_info_list: vec![EquipskinInfo {
                                id: 500,
                                skin_id: 600,
                            }],
                            ..Default::default()
                        };
                        doc.regular_build_exchange_ships
                            .insert(id, ship.encode_to_vec());
                    }
                    if !remould {
                        doc.ship_locks.insert(target, true);
                        doc.ship_locks.insert(material, true);
                    }
                    doc.ship_equipment_build
                        .get_or_insert_with(Default::default)
                        .ships
                        .entry(material)
                        .or_default()
                        .insert(
                            1,
                            EquippedItem {
                                id: 501,
                                skin_id: 0,
                            },
                        );
                    doc.equipment_inventory_deltas.insert(501, 4);
                    doc.equipment_skin_deltas.insert(601, 1);
                    let weapon = Spweaponinfo {
                        id: 701,
                        template_id: 702,
                        ..Default::default()
                    };
                    let state = doc.spweapons.get_or_insert_with(Default::default);
                    state.owners.insert(weapon.id, material);
                    state.weapons.insert(weapon.id, weapon.encode_to_vec());
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );
        let ctx = Ctx {
            player_state: Some(&state),
            snapshot: Some(&snapshot),
            grant: None,
            gamedata: Some(&data),
            clock: &clock,
        };
        assert_eq!(
            ship_dockyard::equip_skin(
                &ctx,
                commander,
                Cs12036 {
                    ship_id: material,
                    pos: 1,
                    equip_skin_id: 601
                },
            )
            .unwrap()
            .result,
            0
        );
        if !remould {
            let attempt = ship_development::mod_ship(
                &ctx,
                commander,
                Cs12017 {
                    ship_id: target,
                    material_id_list: vec![material],
                },
            )
            .unwrap();
            assert_ne!(attempt.result, 0);
            state
                .write(Some(commander.0), |doc| {
                    doc.ship_locks.remove(&material);
                    Ok::<_, ()>(())
                })
                .unwrap()
                .ok()
                .unwrap();
        }
        let result = if remould {
            ship_development::remould(
                &ctx,
                commander,
                Cs12011 {
                    ship_id: target,
                    remould_id: 9601,
                    material_id: vec![material],
                },
            )
            .unwrap()
            .result
        } else {
            ship_development::mod_ship(
                &ctx,
                commander,
                Cs12017 {
                    ship_id: target,
                    material_id_list: vec![material],
                },
            )
            .unwrap()
            .result
        };
        assert_eq!(result, 0, "remould={remould}");
        drop(state);
        let state =
            PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
        let projected = state
            .read(Some(commander.0), |doc| {
                projection::project(&snapshot, commander.0, &login, doc, clock.0)
            })
            .unwrap()
            .unwrap();
        let mut input = projected.as_slice();
        let mut frames = std::collections::BTreeMap::new();
        while let Some(frame) = read_frame(&mut input).unwrap() {
            frames.insert(frame.packet_id, frame.payload);
        }
        let bag = Sc14001::decode(frames[&14001].as_slice()).unwrap();
        assert_eq!(bag.equip_list, vec![Equipinfo { id: 501, count: 5 }]);
        assert_eq!(
            bag.spweapon_list
                .iter()
                .map(|weapon| weapon.id)
                .collect::<Vec<_>>(),
            [701]
        );
        let skins = Sc14101::decode(frames[&14101].as_slice()).unwrap();
        assert_eq!(
            skins.equip_skin_list,
            vec![Equipskininfo { id: 601, count: 1 }]
        );
        if !remould {
            let ship = state
                .read(Some(commander.0), |doc| {
                    let roster = shokaku::login::roster::Roster::new(&snapshot, None, doc);
                    Shipinfo::decode(roster.ship_bytes(target).unwrap().as_slice()).unwrap()
                })
                .unwrap();
            assert_eq!(
                ship.strength_list
                    .iter()
                    .find(|attr| attr.id == 2)
                    .unwrap()
                    .exp,
                10
            );
        }
        let items = Sc15001::decode(frames[&15001].as_slice()).unwrap();
        assert!(
            !items
                .item_list
                .iter()
                .any(|item| matches!(item.id, 500 | 501))
        );
        assert!(
            !shokaku::login::roster::Roster::new(
                &snapshot,
                None,
                &state.read(Some(commander.0), Clone::clone).unwrap(),
            )
            .owned_ids()
            .contains(&material)
        );
    }
    fs::remove_dir_all(dir).unwrap();
}
