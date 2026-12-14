use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn world_port_repair_spends_currency_and_persists() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let ship = *snapshot.owned_ship_ids().iter().next().unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["world"] = serde_json::json!({"map_id":5,"enter_map_id":2,"camp":1,"action_power":100,"action_power_extra":0,"last_recover_timestamp":0,"exchange_count":0,"row":4,"column":4,"ship_ids":[ship],"ship_hp":{ship.to_string():4000},"world_items":{"100":1000}});
    crate::support::state::write(&state_path, document.to_string()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(
        &mut auth,
        33407,
        1,
        &Cs33407 {
            ship_list: vec![ship],
        }
        .encode_to_vec(),
    );
    let reply =
        Sc33408::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(reply.result, 0);
    drop(auth);
    drop(server);
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(&mut auth, 33000, 2, &Cs33000 { r#type: 0 }.encode_to_vec());
    let world = Sc33001::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
        .unwrap()
        .world
        .unwrap();
    assert_eq!(world.group_list[0].ship_list[0].hp_rant, 10000);
    assert_eq!(
        world
            .item_list
            .iter()
            .find(|item| item.id == 100)
            .unwrap()
            .count,
        800
    );
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
}
