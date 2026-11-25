#[allow(dead_code)]
mod common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn tcp_minigame_event_saves_task_progress() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("task_data_template.json"),
        r#"{"998001":{"sub_type":2020,"target_id":"7","target_num":3}}"#,
    )
    .unwrap();
    let (_server, _unauth, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(&mut auth, 20007, 1, &Cs20007 { id: 998001 }.encode_to_vec());
    assert_eq!(
        Sc20008::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        20016,
        2,
        &Cs20016 {
            event_type: 2020,
            event_target: 7,
            event_count: 2,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc20017::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert_eq!(doc["tasks"]["entries"]["998001"]["progress"], 2);
    let _ = std::fs::remove_file(state_path);
    let _ = std::fs::remove_dir_all(data);
}

#[test]
fn tcp_weekly_submit_batch_and_reward_persist() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    doc["tasks"] = serde_json::json!({"entries":{},"weekly":{"tasks":{"10001":5,"10011":2},"pt":0,"reward_lv":0}});
    std::fs::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(data.join("weekly_task_template.json"), r#"{"10001":{"target_num":1,"award_display":[8,59012,10]},"10002":{"target_num":5,"award_display":[8,59012,20]},"10011":{"target_num":2,"award_display":[8,59012,20]}}"#).unwrap();
    let gameset_path = data.join("gameset.json");
    let mut gameset: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&gameset_path).unwrap()).unwrap();
    gameset["weekly_target"] = serde_json::json!({"key_value":0,"description":[50]});
    gameset["weekly_drop_client"] = serde_json::json!({"key_value":0,"description":[[[2,42,3]]]});
    std::fs::write(gameset_path, serde_json::to_vec(&gameset).unwrap()).unwrap();
    let (_server, _unauth, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(&mut auth, 20106, 1, &Cs20106 { id: 10001 }.encode_to_vec());
    let response =
        Sc20107::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(response.next.unwrap().progress, 5);
    common::send(
        &mut auth,
        20108,
        2,
        &Cs20108 {
            id: vec![10002, 10011],
        }
        .encode_to_vec(),
    );
    let response =
        Sc20109::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((response.result, response.pt), (0, 40));
    common::send(&mut auth, 20110, 3, &Cs20110 { id: 0 }.encode_to_vec());
    let response =
        Sc20111::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(response.award_list[0].number, 3);
    let doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert_eq!(doc["tasks"]["weekly"]["reward_lv"], 50);
    let _ = std::fs::remove_file(state_path);
    let _ = std::fs::remove_dir_all(data);
}
