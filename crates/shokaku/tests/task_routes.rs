#[allow(dead_code)]
mod common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn tcp_tasks_trigger_progress_submit_and_quick() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    doc["inventory"] = serde_json::json!({"deltas":[{"kind":"Item","id":15013,"amount":5}]});
    std::fs::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(data.join("task_data_template.json"), r#"{"998001":{"sub_type":2003,"target_num":1,"award_display":{"1":{"1":2,"2":42,"3":2}}},"998002":{"sub_type":2003,"target_num":1,"quick_finish":2,"award_display":{"1":{"1":2,"2":42,"3":3}}}}"#).unwrap();
    let (_server, _unauth, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    for id in [998001, 998002] {
        common::send(&mut auth, 20007, 1, &Cs20007 { id }.encode_to_vec());
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(Sc20008::decode(frame.payload.as_slice()).unwrap().result, 0);
    }
    common::send(
        &mut auth,
        20009,
        2,
        &Cs20009 {
            progressinfo: vec![TaskUpdate {
                id: 998001,
                mode: 0,
                progress: 1,
            }],
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc20010::decode(frame.payload.as_slice()).unwrap().result, 0);
    common::send(
        &mut auth,
        20011,
        3,
        &Cs20011 {
            id_list: vec![998001],
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let response = Sc20012::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(response.id_list, [998001]);
    assert_eq!(response.award_list[0].number, 2);
    common::send(
        &mut auth,
        20013,
        4,
        &Cs20013 {
            id: 998002,
            item_cost: 2,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let response = Sc20014::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(response.award_list[0].number, 3);
    let doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert!(
        doc["tasks"]["entries"]["998001"]["submit_time"]
            .as_u64()
            .unwrap()
            > 0
    );
    assert!(
        doc["tasks"]["entries"]["998002"]["submit_time"]
            .as_u64()
            .unwrap()
            > 0
    );
    let _ = std::fs::remove_file(state_path);
    let _ = std::fs::remove_dir_all(data);
}
