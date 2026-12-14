use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn world_state_recovers_and_restores_fleets_then_moves_without_spending_power() {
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
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as u32;
    document["world"] = serde_json::json!({
        "map_id": 5, "enter_map_id": 2, "camp": 1, "action_power": 100,
        "action_power_extra": 10, "last_recover_timestamp": now - 1200,
        "exchange_count": 0, "row": 4, "column": 4, "ship_ids": [10],
        "world_fleets": {"1": [10]}, "global_flags": [1, 0, 1]
    });
    crate::support::state::write(&state_path, document.to_string()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(&mut auth, 33000, 1, &Cs33000 { r#type: 0 }.encode_to_vec());
    let state =
        Sc33001::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(state.world.unwrap().action_power, 102);
    assert_eq!(state.fleet_list[0].ship_list, vec![10]);
    assert_eq!(state.global_flag_list, vec![1, 0, 1]);
    common::send(
        &mut auth,
        33103,
        2,
        &Cs33103 {
            act: 1,
            group_id: 1,
            act_arg_1: Some(4),
            act_arg_2: Some(5),
            pos_list: vec![],
        }
        .encode_to_vec(),
    );
    let moved =
        Sc33104::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(moved.result, 0);
    assert_eq!(
        (moved.action_power, moved.action_power_extra),
        (Some(102), Some(10))
    );
    drop(server);
    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(document["world"]["column"], 5);
    assert_eq!(document["world"]["action_power"], 102);
    assert_eq!(document["world"]["action_power_extra"], 10);
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn world_discovery_and_round_survive_relogin() {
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
    document["world"] = serde_json::json!({
        "map_id": 5, "enter_map_id": 2, "camp": 1, "action_power": 100,
        "action_power_extra": 0, "last_recover_timestamp": 0,
        "exchange_count": 0, "row": 4, "column": 4, "ship_ids": [10]
    });
    crate::support::state::write(&state_path, document.to_string()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    for (index, act, pos_list) in [
        (1, 12, vec![Chaptercellpos { row: 3, column: 6 }]),
        (2, 8, vec![]),
    ] {
        common::send(
            &mut auth,
            33103,
            index,
            &Cs33103 {
                act,
                group_id: 1,
                act_arg_1: None,
                act_arg_2: None,
                pos_list,
            }
            .encode_to_vec(),
        );
        let reply =
            Sc33104::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
        assert_eq!(reply.result, 0);
    }
    drop(auth);
    drop(server);
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(&mut auth, 33106, 3, &Cs33106 { id: 5 }.encode_to_vec());
    let map = Sc33107::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
        .unwrap()
        .map
        .unwrap();
    assert_eq!(
        map.cell_list
            .iter()
            .find(|cell| cell.pos.row == 3 && cell.pos.column == 6)
            .unwrap()
            .discovered,
        Some(1)
    );
    common::send(&mut auth, 33000, 4, &Cs33000 { r#type: 0 }.encode_to_vec());
    let state =
        Sc33001::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(state.world.unwrap().round, Some(1));
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
}
