use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs33000, Cs33112, Sc33001, Sc33113},
    protocol::read_frame,
};

#[test]
fn world_monthly_reset_defers_then_converts_inventory_and_persists() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["world"] = serde_json::json!({"map_id":5,"enter_map_id":2,"camp":1,"action_power":50,"action_power_extra":0,"last_recover_timestamp":0,"exchange_count":1,"row":4,"column":4,"expired_time":4000000000u32,"progress":100,"world_items":{"42":9},"global_flags":[1],"ship_ids":[10]});
    crate::support::state::write(&state_path, document.to_string()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(data.join("world_item_data_template.json"), r#"{"42":{"item_transform_num":3,"item_transform_item_type":2,"item_transform_item_id":61001,"item_transform_item_number":2}}"#).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(&mut auth, 33112, 1, &Cs33112 { r#type: 1 }.encode_to_vec());
    let reply =
        Sc33113::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((reply.result, reply.time), (0, 4000000000));
    drop(auth);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["world"]["expired_time"] = serde_json::json!(1);
    crate::support::state::write(&state_path, document.to_string()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(&mut auth, 33112, 2, &Cs33112 { r#type: 1 }.encode_to_vec());
    let reply =
        Sc33113::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(
        (
            reply.result,
            reply.time,
            reply.drop_list[0].id,
            reply.drop_list[0].number
        ),
        (0, 0, 61001, 6)
    );
    drop(auth);
    drop(server);
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(&mut auth, 33000, 3, &Cs33000 { r#type: 0 }.encode_to_vec());
    let state =
        Sc33001::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(state.world.unwrap().map_id, 0);
    assert_eq!(state.count_info.task_progress, 100);
    assert_eq!(state.global_flag_list, vec![1]);
    drop(auth);
    drop(server);
    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(document["world"]["world_items"], serde_json::json!({}));
    assert_eq!(document["world"]["exchange_count"], 1);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
