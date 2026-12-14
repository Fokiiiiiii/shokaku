use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn world_fleet_switch_and_positions_survive_relogin() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["world"] = serde_json::json!({
        "map_id": 5, "enter_map_id": 2, "camp": 1, "action_power": 100,
        "action_power_extra": 0, "last_recover_timestamp": 0, "exchange_count": 0,
        "row": 4, "column": 4, "ship_ids": [10, 11],
        "world_fleets": {"1": [10], "2": [11]},
        "fleet_positions": {"1": [4, 4], "2": [4, 5]}, "active_fleet": 1
    });
    crate::support::state::write(&state_path, document.to_string()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    for (index, act, group_id, row, column) in [(1, 29, 2, None, None), (2, 1, 2, Some(4), Some(7))]
    {
        common::send(
            &mut auth,
            33103,
            index,
            &Cs33103 {
                act,
                group_id,
                act_arg_1: row,
                act_arg_2: column,
                pos_list: vec![],
            }
            .encode_to_vec(),
        );
        let response =
            Sc33104::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
        assert_eq!(response.result, 0);
    }
    drop(auth);
    drop(server);
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(&mut auth, 33000, 3, &Cs33000 { r#type: 0 }.encode_to_vec());
    let state = Sc33001::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
        .unwrap()
        .world
        .unwrap();
    assert_eq!(state.group_list.len(), 2);
    assert_eq!(state.group_list[0].id, 2);
    assert_eq!(state.group_list[0].pos.column, 7);
    assert_eq!(state.group_list[1].pos.column, 4);
    common::send(&mut auth, 33106, 4, &Cs33106 { id: 5 }.encode_to_vec());
    let map = Sc33107::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
        .unwrap()
        .map
        .unwrap();
    assert!(map.pos_list.iter().any(|p| {
        p.pos.column == 7
            && p.item_list
                .iter()
                .any(|item| item.item_type == 13 && item.item_id == Some(2))
    }));
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
}
