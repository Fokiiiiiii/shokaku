use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::{encode_frame, read_frame},
};
use std::fs;

#[test]
fn equipment_transform_item_use_and_notification_routes_work() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let data = fs::read(path).unwrap();
    let mut input = data.as_slice();
    let mut output = Vec::new();
    while let Some(mut frame) = read_frame(&mut input).unwrap() {
        match frame.packet_id {
            11003 => {
                let mut msg = Sc11003::decode(frame.payload.as_slice()).unwrap();
                msg.resource_list.retain(|v| v.r#type != 1);
                msg.resource_list.push(Resource {
                    r#type: 1,
                    num: 10000,
                });
                frame.payload = msg.encode_to_vec();
            }
            14001 => {
                let mut msg = Sc14001::decode(frame.payload.as_slice()).unwrap();
                msg.equip_list.retain(|v| ![500, 1100].contains(&v.id));
                msg.equip_list.push(Equipinfo { id: 500, count: 1 });
                msg.spweapon_bag_size = 100;
                frame.payload = msg.encode_to_vec();
            }
            15001 => {
                let mut msg = Sc15001::decode(frame.payload.as_slice()).unwrap();
                msg.item_list
                    .retain(|v| ![9001, 15005, 15014, 15015, 30011].contains(&v.id));
                msg.item_list.extend([
                    Iteminfo { id: 9001, count: 1 },
                    Iteminfo {
                        id: 30011,
                        count: 2,
                    },
                    Iteminfo {
                        id: 15005,
                        count: 3,
                    },
                    Iteminfo {
                        id: 15014,
                        count: 2,
                    },
                    Iteminfo {
                        id: 15015,
                        count: 1,
                    },
                ]);
                frame.payload = msg.encode_to_vec();
            }
            19001 => {
                let mut msg = Sc19001::decode(frame.payload.as_slice()).unwrap();
                msg.lv = 2;
                frame.payload = msg.encode_to_vec();
            }
            _ => {}
        }
        output.extend(encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap());
    }
    let fixture = crate::support::temp_dir().join(format!(
        "shokaku-item-transform-fixture-{}",
        std::process::id()
    ));
    fs::write(&fixture, output).unwrap();
    let snapshot = Snapshot::load(&fixture, Region::Jp, 190001).unwrap();
    let (server, state, _, _) = common::start(&fixture, &snapshot);
    drop(server);
    let dir = common::gamedata_dir();
    fs::write(
        dir.join("equip_upgrade_data.json"),
        r#"{"1":{"upgrade_from":500,"target_id":501,"coin_consume":10,"material_consume":[]}}"#,
    )
    .unwrap();
    fs::write(dir.join("equip_data_template.json"), r#"{"500":{"prev":0,"next":0,"destory_gold":0,"trans_use_item":[]},"501":{"prev":0,"next":0,"destory_gold":0,"trans_use_item":[]},"1100":{"prev":0}}"#).unwrap();
    fs::write(dir.join("spweapon_data_statistics.json"), r#"{"900000":{"id":900000,"base":0,"prev":0,"next":0,"upgrade_id":1,"value_1_random":5,"value_2_random":4,"effect_id":9,"rarity":2,"uncraftable":0}}"#).unwrap();
    fs::write(dir.join("spweapon_upgrade.json"), r#"{"1":{"id":1,"create_use_pt":250,"create_use_gold":700,"create_use_item":[[15014,2]],"upgrade_use_pt":20,"upgrade_use_gold":0,"upgrade_use_item":[],"upgrade_supply_pt":150}}"#).unwrap();
    fs::write(dir.join("item_data_statistics.json"), r#"{"9001":{"name":"Selection Box","usage":"usage_drop_appointed","usage_arg":[[2,777,2]]},"15005":{"name":"Dorm Permit","usage":"usage_dorm_lv_up"},"15014":{"name":"Core","usage":""},"15015":{"name":"Augment Stone","usage":"usage_spweapon","usage_arg":[250]},"30011":{"name":"Tech Pack","usage":"usage_drop","usage_arg":"30011","display_icon":[]}}"#).unwrap();
    fs::write(
        dir.join("dorm_data_template.json"),
        r#"{"3":{"id":3},"4":{"id":4}}"#,
    )
    .unwrap();
    let (_server, mut unauth, mut auth) = common::launch(&fixture, &state, Some(&dir));
    common::rejection_or_silence(
        &mut unauth,
        14015,
        &Cs14015 {
            equip_id: 500,
            upgrade_id: 1,
        }
        .encode_to_vec(),
    );
    common::login(&mut auth);
    common::send(
        &mut auth,
        14015,
        1,
        &Cs14015 {
            equip_id: 500,
            upgrade_id: 1,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc14016::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        15002,
        2,
        &Cs15002 {
            id: 9001,
            count: 1,
            arg: vec![2, 777, 2],
        }
        .encode_to_vec(),
    );
    let response =
        Sc15003::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(
        response.drop_list,
        vec![Dropinfo {
            r#type: 2,
            id: 777,
            number: 2
        }]
    );
    common::send(
        &mut auth,
        14209,
        3,
        &Cs14209 {
            template_id: 900000,
            item_id_list: vec![15015],
            spweapon_id_list: vec![],
        }
        .encode_to_vec(),
    );
    let craft =
        Sc14210::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(craft.result, 0);
    assert_eq!(craft.spweapon.unwrap().template_id, 900000);
    common::rejection_or_silence(
        &mut auth,
        15004,
        &Cs15004 { id: 9001, count: 1 }.encode_to_vec(),
    );
    for (index, count, expected) in [(4, 2, 1), (5, 1, 0), (6, 1, 0), (7, 1, 1)] {
        common::send(
            &mut auth,
            15002,
            index,
            &Cs15002 {
                id: 15005,
                count,
                arg: vec![],
            }
            .encode_to_vec(),
        );
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(frame.packet_id, 15003);
        assert_eq!(
            Sc15003::decode(frame.payload.as_slice()).unwrap().result,
            expected
        );
    }
    for (index, count, expected) in [(8, 3, 1), (9, 2, 0), (10, 1, 1)] {
        let payload = Cs15002 {
            id: 30011,
            count,
            arg: vec![],
        }
        .encode_to_vec();
        common::send(&mut auth, 15002, index, &payload);
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!((frame.packet_id, frame.packet_index), (15003, index));
        let response = Sc15003::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(response.result, expected);
        if expected == 0 {
            assert_eq!(
                response.drop_list,
                vec![Dropinfo {
                    r#type: 3,
                    id: 1100,
                    number: 2
                }]
            );
            common::send(&mut auth, 15002, index, &payload);
            let retry = read_frame(&mut auth).unwrap().unwrap();
            assert_eq!((retry.packet_id, retry.packet_index), (15003, index));
            assert_eq!(retry.payload, frame.payload);
        } else {
            assert!(response.drop_list.is_empty());
        }
    }
    let document: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(&state).unwrap()).unwrap();
    assert_eq!(
        document.equipment.as_ref().unwrap().counts.get(&500),
        Some(&0)
    );
    assert_eq!(
        document.equipment.as_ref().unwrap().counts.get(&501),
        Some(&1)
    );
    assert_eq!(
        document.equipment.as_ref().unwrap().counts.get(&1100),
        Some(&2)
    );
    let dorm = Sc19001::decode(document.backyard.unwrap().snapshot.as_slice()).unwrap();
    assert_eq!(dorm.lv, 4);
    let inventory = document.inventory.unwrap();
    for id in [15005, 30011] {
        let spent: i64 = inventory
            .deltas
            .iter()
            .filter(|delta| delta.id == id)
            .map(|delta| delta.amount)
            .sum();
        assert_eq!(spent, -2);
    }
    let _ = fs::remove_file(fixture);
    let _ = fs::remove_file(state);
    let _ = fs::remove_dir_all(dir);
}
