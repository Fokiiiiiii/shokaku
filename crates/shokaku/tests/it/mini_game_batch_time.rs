use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs11800, Cs26103, Cs26105, Cs26110, Cs26111, Sc26104, Sc26112},
    protocol::read_frame,
};

#[test]
fn mini_game_rank_uses_saved_display_and_score() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    state["attire"] = serde_json::json!({"icon_frame": 123, "chat_frame": 456});
    state["mini_games"] = serde_json::json!({"hubs": {"3": {
        "available_cnt": 0, "used_cnt": 0, "ultimate": 0,
        "maxscores": [{"game_id": 7, "first": 100, "second": 12}]
    }}});
    crate::support::state::write(&state_path, serde_json::to_vec(&state).unwrap()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(&mut auth, 26111, 1, &Cs26111 { gameid: 7 }.encode_to_vec());
    let response =
        Sc26112::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.ranks.len(), 1);
    let rank = &response.ranks[0];
    assert_eq!((rank.score, rank.time_data), (100, 12));
    assert_eq!(
        (rank.display.icon_frame, rank.display.chat_frame),
        (123, 456)
    );
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn mini_game_operations_refresh_tickets_without_hub_request() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    state["mini_games"] = serde_json::json!({"hub_day": 1, "hubs": {
        "3": {"available_cnt": 0, "used_cnt": 0, "ultimate": 0, "maxscores": []}
    }});
    crate::support::state::write(&state_path, serde_json::to_vec(&state).unwrap()).unwrap();
    let data_path = state_path.with_extension("refresh");
    std::fs::create_dir_all(&data_path).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        (
            "mini_game_hub",
            r#"{"3":{"reborn_times":1,"reward_need":2}}"#,
        ),
    ] {
        std::fs::write(data_path.join(format!("{name}.json")), value).unwrap();
    }
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data_path));
    common::login(&mut auth);
    let operation = Cs26103 {
        hubid: 3,
        cmd: 1,
        args1: vec![],
    };
    common::send(&mut auth, 26103, 1, &operation.encode_to_vec());
    let response =
        Sc26104::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(response.hub.unwrap().available_cnt, Some(1));
    common::send(
        &mut auth,
        26105,
        2,
        &Cs26105 {
            combine: vec![operation],
        }
        .encode_to_vec(),
    );
    let response =
        Sc26104::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    let hub = response.hub.unwrap();
    assert_eq!((hub.available_cnt, hub.used_cnt), (Some(0), Some(2)));
    assert_eq!(response.data.unwrap().id, 0);
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data_path).unwrap();
}

#[test]
fn mini_game_large_batch_and_time_persist() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop(unauth);
    drop(auth);
    drop(_server);
    let data_path = state_path.with_extension("data");
    std::fs::create_dir_all(&data_path).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        ("mini_game", r#"{"7":{"hub_id":3}}"#),
    ] {
        std::fs::write(data_path.join(format!("{name}.json")), value).unwrap();
    }
    let (_server, _, mut auth) = common::launch(&path, &state_path, Some(&data_path));
    common::login(&mut auth);
    let operation = Cs26103 {
        hubid: 3,
        cmd: 5,
        args1: vec![7, 1],
    };
    common::send(
        &mut auth,
        26105,
        88,
        &Cs26105 {
            combine: vec![operation; 65],
        }
        .encode_to_vec(),
    );
    for _ in 0..65 {
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!((frame.packet_id, frame.packet_index), (26104, 88));
        let response = Sc26104::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(response.result, 0);
        assert_eq!(response.hub.unwrap().id, 3);
        assert_eq!(response.data.unwrap().id, 0);
    }
    common::rejection_or_silence(
        &mut auth,
        26110,
        &Cs26110 {
            gameid: 7,
            time: 123,
        }
        .encode_to_vec(),
    );
    common::send(&mut auth, 11800, 2, &Cs11800 { r#type: 0 }.encode_to_vec());
    assert_eq!(read_frame(&mut auth).unwrap().unwrap().packet_id, 11801);
    let state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(state["mini_games"]["play_times"]["7"], 123);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data_path).unwrap();
}

#[test]
fn mini_game_stage_completion_grants_and_persists() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let data_path = state_path.with_extension("stages");
    std::fs::create_dir_all(&data_path).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        (
            "mini_game",
            r#"{"7":{"hub_id":3,"simple_config_data":{"drop":{"1":{"1":2,"2":54006,"3":1}}}}}"#,
        ),
        (
            "mini_game_hub",
            r#"{"3":{"reborn_times":1,"reward_need":1}}"#,
        ),
    ] {
        std::fs::write(data_path.join(format!("{name}.json")), value).unwrap();
    }
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data_path));
    common::login(&mut auth);
    let request = Cs26103 {
        hubid: 3,
        cmd: 1,
        args1: vec![0, 0, 7],
    }
    .encode_to_vec();
    common::send(&mut auth, 26103, 1, &request);
    let result =
        Sc26104::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(result.result, 0);
    assert_eq!(
        (result.award_list[0].id, result.award_list[0].number),
        (54006, 1)
    );
    let hub = result.hub.unwrap();
    assert_eq!(
        (hub.id, hub.available_cnt, hub.used_cnt),
        (3, Some(0), Some(1))
    );
    assert_eq!(result.data.unwrap().id, 0);
    common::send(&mut auth, 26103, 2, &request);
    let result =
        Sc26104::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(result.result, 1);
    let state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(state["mini_games"]["hubs"]["3"]["used_cnt"], 1);
    assert!(
        state["inventory"]["deltas"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["id"] == 54006 && v["amount"] == 1)
    );
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data_path).unwrap();
}

#[test]
fn mini_game_ultimate_grants_once_and_returns_updated_hub() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    state["mini_games"] = serde_json::json!({"hubs":{"3":{"available_cnt":0,"used_cnt":1,"ultimate":0,"maxscores":[]}}});
    crate::support::state::write(&state_path, serde_json::to_vec(&state).unwrap()).unwrap();
    let data_path = state_path.with_extension("ultimate");
    std::fs::create_dir_all(&data_path).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        (
            "mini_game_hub",
            r#"{"3":{"reborn_times":1,"reward_need":1,"reward":10,"reward_display":{"1":2,"2":54006,"3":1}}}"#,
        ),
    ] {
        std::fs::write(data_path.join(format!("{name}.json")), value).unwrap();
    }
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data_path));
    common::login(&mut auth);
    let request = Cs26103 {
        hubid: 3,
        cmd: 2,
        args1: vec![],
    }
    .encode_to_vec();
    common::send(&mut auth, 26103, 1, &request);
    let result =
        Sc26104::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(result.result, 0);
    assert_eq!(
        (result.award_list[0].id, result.award_list[0].number),
        (54006, 1)
    );
    assert_eq!(result.hub.unwrap().ultimate, Some(1));
    assert_eq!(result.data.unwrap().id, 0);
    common::send(&mut auth, 26103, 2, &request);
    let result =
        Sc26104::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(result.result, 1);
    let state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(state["mini_games"]["hubs"]["3"]["ultimate"], 1);
    assert!(
        state["inventory"]["deltas"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["id"] == 54006 && v["amount"] == 1)
    );
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data_path).unwrap();
}
