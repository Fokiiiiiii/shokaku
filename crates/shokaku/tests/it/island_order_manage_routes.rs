use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn island_order_manage_routes_complete() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let base = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = base.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, _, mut auth) = common::start(&path, &base);
    common::login(&mut auth);
    common::send(
        &mut auth,
        21200,
        1,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let mut island =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    drop(auth);
    drop(server);
    island.island.public_data.ability_list.push(77);
    island
        .island
        .public_data
        .ship_sys
        .ship_list
        .push(PbIslandShip {
            id: 10110,
            break_lv: 2,
            skill_lv: 1,
            power: 100,
            ..Default::default()
        });
    island
        .island
        .public_data
        .trade_sys
        .trade_list
        .push(PbIslandTrade {
            id: 601,
            lv: 1,
            post_list: vec![PbTradePost {
                post_id: 1,
                ship_id: 0,
            }],
            ..Default::default()
        });
    let private = island.island.private_data.as_mut().unwrap();
    private.item_list = vec![
        PbIslandItem { id: 10, num: 2 },
        PbIslandItem { id: 11, num: 5 },
    ];
    private
        .order_system
        .ship_slot_list
        .push(PbIslandOrderShipSlot {
            id: 301,
            state: 1,
            load_time: 0,
            cost: vec![PbIslandOrderShipLoad {
                id: 10,
                num: 2,
                state: 0,
            }],
            ..Default::default()
        });
    private
        .order_system
        .ship_slot_list
        .push(PbIslandOrderShipSlot {
            id: 302,
            state: 1,
            ..Default::default()
        });
    private.speed_tickets.push(PbSpeedupTicket {
        key: PbSpeedupKey {
            speed_id: 1,
            end_time: 0,
        },
        num: 1,
    });
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["island"]["snapshot"] = serde_json::to_value(island.encode_to_vec()).unwrap();
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let data = common::gamedata_dir();
    for (name, contents) in [
        ("island_order_list", r#"{"301":{"type":3}}"#),
        (
            "island_chara_template",
            r#"{"10110":{"power":100,"upgrade_level":[10,1],"upgrade_material":[],"upgrade_power":[0,10],"skill_id":1,"skill_unlock":2}}"#,
        ),
        ("island_chara_skill", r#"{"1":{"skill_effect":[[9]]}}"#),
        (
            "island_buff_template",
            r#"{"9":{"buff_type":601,"type_use":[[601],5]}}"#,
        ),
    ] {
        std::fs::write(data.join(format!("{name}.json")), contents).unwrap();
    }
    std::fs::write(data.join("island_item_data_template.json"), r#"{"10":{"type":1,"group_max":999,"rarity":1,"order_price":100},"11":{"type":1,"group_max":999,"rarity":1,"order_price":20}}"#).unwrap();
    std::fs::write(data.join("island_manage_restaurant.json"), r#"{"601":{"ability_id":77,"assistant_slot":[],"opening_time":100,"opening_number":1,"item_id":[[11,1]]}}"#).unwrap();
    std::fs::write(
        data.join("island_speedup_ticket.json"),
        r#"{"1":{"expiration_type":0,"duration":0,"expiration_time":[],"speedup_time":100}}"#,
    )
    .unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21429,
        2,
        &Cs21429 { slot_id: 302 }.encode_to_vec(),
    );
    let refreshed =
        Sc21430::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(refreshed.result, 0);
    let refreshed = refreshed.slot.unwrap();
    assert_eq!(refreshed.id, 302);
    assert!(!refreshed.cost.is_empty());
    common::send(
        &mut auth,
        21416,
        2,
        &Cs21416 {
            ship_slot_id: 301,
            item_id: vec![10],
        }
        .encode_to_vec(),
    );
    let loaded =
        Sc21417::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(loaded.result, 0);
    common::send(
        &mut auth,
        21200,
        2,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let persisted =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    let orders = persisted.island.private_data.unwrap().order_system;
    assert!(orders.ship_slot_list.contains(&refreshed));
    let slot = orders
        .ship_slot_list
        .iter()
        .find(|slot| slot.id == 301)
        .unwrap();
    assert_eq!(slot.finish_num, 1);
    let submitted = loaded.get_time;
    let midnight = (submitted + 9 * 3600) / 86400 * 86400 - 9 * 3600;
    let next = [midnight + 10800, midnight + 64800, midnight + 86400 + 10800]
        .into_iter()
        .find(|&time| time > submitted)
        .unwrap();
    assert_eq!(slot.auto_time, next);
    common::send(
        &mut auth,
        21408,
        2,
        &Cs21408 {
            r#type: 2,
            ship_slot_id: 301,
        }
        .encode_to_vec(),
    );
    let claimed =
        Sc21409::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(claimed.result, 0);
    let next_slot = claimed.slot;
    assert_eq!(
        (next_slot.state, next_slot.finish_num, next_slot.auto_time),
        (1, 1, next)
    );
    common::send(
        &mut auth,
        21418,
        3,
        &Cs21418 {
            trade_id: 601,
            post_list: vec![PbTradePost {
                post_id: 1,
                ship_id: 10110,
            }],
            food_list: vec![PbTradeFood {
                food_id: 11,
                num: 5,
            }],
            presell: PbTradePresell {
                sell_num_min: 3,
                sell_num_max: 3,
                ..Default::default()
            },
        }
        .encode_to_vec(),
    );
    let opened =
        Sc21419::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(
        (opened.result, opened.trade_data.sell_list[0].sell_money),
        (0, 63)
    );
    common::send(
        &mut auth,
        21423,
        4,
        &Cs21423 {
            r#type: 3,
            target_id: 601,
            tickets: vec![PbSpeedupTicket {
                key: PbSpeedupKey {
                    speed_id: 1,
                    end_time: 0,
                },
                num: 1,
            }],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21424::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21420,
        5,
        &Cs21420 { trade_id: 601 }.encode_to_vec(),
    );
    let response =
        Sc21421::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((response.result, response.drop_list[0].number), (0, 63));
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
