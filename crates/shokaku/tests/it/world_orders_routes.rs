use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn world_orders_repair_and_detect_persist() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["world"] = serde_json::json!({"map_id":5,"enter_map_id":2,"camp":1,"action_power":100,"action_power_extra":0,"last_recover_timestamp":0,"exchange_count":0,"row":4,"column":4,"ship_ids":[10],"ship_hp":{"10":4000}});
    crate::support::state::write(&state_path, document.to_string()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    for (index, act) in [(1, 20), (2, 21)] {
        common::send(
            &mut auth,
            33103,
            index,
            &Cs33103 {
                act,
                group_id: 1,
                act_arg_1: None,
                act_arg_2: None,
                pos_list: vec![],
            }
            .encode_to_vec(),
        );
        let reply =
            Sc33104::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
        assert_eq!(reply.result, 0);
        if act == 20 {
            assert_eq!(reply.ship_update[0].hp_rant, 10000);
            assert_eq!(reply.action_power, Some(50));
        }
    }
    drop(auth);
    drop(server);
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(&mut auth, 33000, 3, &Cs33000 { r#type: 0 }.encode_to_vec());
    let world = Sc33001::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
        .unwrap()
        .world
        .unwrap();
    assert_eq!(world.group_list[0].ship_list[0].hp_rant, 10000);
    assert_eq!(world.cd_list.len(), 2);
    common::send(&mut auth, 33106, 4, &Cs33106 { id: 5 }.encode_to_vec());
    let map = Sc33107::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
        .unwrap()
        .map
        .unwrap();
    assert!(map.state_flag.contains(&2));
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
}
