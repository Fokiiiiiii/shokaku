use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs26103, Cs26105, Sc26104},
    protocol::read_frame,
};

#[test]
fn mini_game_success_data_is_saved_by_hub() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let data_path = state_path.with_extension("data");
    std::fs::create_dir_all(&data_path).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        (
            "mini_game_hub",
            r#"{"57":{"reborn_times":2,"reward_need":7},"58":{"reborn_times":1,"reward_need":7}}"#,
        ),
    ] {
        std::fs::write(data_path.join(format!("{name}.json")), value).unwrap();
    }
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data_path));
    common::login(&mut auth);
    for (hubid, args1, expected) in [
        (58, vec![0, 1, 30], 0),
        (58, vec![1, 0, 30], 1),
        (57, vec![1, 1, 30], 0),
        (56, vec![1, 1, 30], 1),
    ] {
        common::send(
            &mut auth,
            26103,
            88,
            &Cs26103 {
                hubid,
                cmd: 101,
                args1,
            }
            .encode_to_vec(),
        );
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!((frame.packet_id, frame.packet_index), (26104, 88));
        let response = Sc26104::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(response.result, expected);
        if expected == 0 {
            let hub = response.hub.unwrap();
            assert_eq!(hub.id, hubid);
            assert_eq!(hub.available_cnt, Some(if hubid == 58 { 1 } else { 2 }));
            assert_eq!(response.data.unwrap().id, 0);
        }
    }
    let state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(
        state["mini_games"]["success_data"]["58"],
        serde_json::json!([0, 1, 30])
    );
    drop((auth, server));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data_path).unwrap();
}

#[test]
fn mini_game_batch_accepts_success_data_for_other_hubs() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let data_path = state_path.with_extension("batch-data");
    std::fs::create_dir_all(&data_path).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        (
            "mini_game_hub",
            r#"{"57":{"reborn_times":2,"reward_need":7}}"#,
        ),
    ] {
        std::fs::write(data_path.join(format!("{name}.json")), value).unwrap();
    }
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data_path));
    common::login(&mut auth);
    common::send(
        &mut auth,
        26105,
        89,
        &Cs26105 {
            combine: vec![Cs26103 {
                hubid: 57,
                cmd: 101,
                args1: vec![1, 2, 3],
            }],
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (26104, 89));
    let response = Sc26104::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(response.hub.unwrap().id, 57);
    assert_eq!(response.data.unwrap().id, 0);
    drop((auth, server));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data_path).unwrap();
}
