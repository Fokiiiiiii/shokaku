use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn tcp_cruise_tasks_fill_missing_login_rows_and_keep_quick_completion() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let snapshot = Snapshot::load(path, Region::Jp, 190001).unwrap();
    let data = common::gamedata_dir();
    let path = data.join("cruise.frames");
    let mut frames = Vec::new();
    for frame in snapshot.frames() {
        let payload = match frame.packet_id {
            11200 => {
                let mut activities = Sc11200::decode(frame.payload.as_slice()).unwrap();
                activities.activity_list.push(Activityinfo {
                    id: 7031,
                    stop_time: u32::MAX,
                    data1: Some(10),
                    ..Default::default()
                });
                activities.encode_to_vec()
            }
            20201 => Sc20201 {
                info: vec![ActTaskInitList {
                    act_id: 7031,
                    tasks: vec![ActTask {
                        id: 43702,
                        progress: 7,
                    }],
                    finish_ids: vec![43703],
                }],
            }
            .encode_to_vec(),
            _ => frame.payload.clone(),
        };
        frames.extend(
            shokaku::protocol::encode_frame(frame.packet_id, frame.packet_index, &payload).unwrap(),
        );
    }
    std::fs::write(&path, frames).unwrap();
    for (file, rows) in [
        (
            "activity_template.json",
            r#"{"7031":{"type":54,"config_data":[300,308]}}"#,
        ),
        (
            "battlepass_task_group.json",
            r#"{"300":{"group_mask":65535,"is_ontime":1,"task_group":[[43704]]},"308":{"group_mask":0,"is_ontime":0,"task_group":[[43701,43702,43703]]}}"#,
        ),
        (
            "task_data_template.json",
            r#"{"43701":{"target_num":60,"quick_finish":1,"award_display":[[8,59599,60]]},"43702":{"target_num":7,"award_display":[[8,59599,60]]},"43703":{"target_num":1},"43704":{"target_num":1,"quick_finish":1,"award_display":[[8,59599,60]]}}"#,
        ),
        ("battlepass_event_pt.json", r#"{"7031":{"pt":59599}}"#),
    ] {
        std::fs::write(data.join(file), rows).unwrap();
    }
    let (server, state, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state).unwrap()).unwrap();
    doc["inventory"] = serde_json::json!({"deltas":[{"kind":"Item","id":15013,"amount":2}]});
    std::fs::write(&state, serde_json::to_vec(&doc).unwrap()).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state, Some(&data));
    common::login(&mut auth);
    let sync = |auth: &mut std::net::TcpStream| {
        common::send(auth, 11001, 3, &[8, 1]);
        let mut frames = std::collections::BTreeMap::new();
        loop {
            let frame = read_frame(auth).unwrap().unwrap();
            if frame.packet_id == 11002 {
                return frames;
            }
            frames.insert(frame.packet_id, frame.payload);
        }
    };
    let login = sync(&mut auth);
    let tasks = Sc20201::decode(login[&20201].as_slice()).unwrap();
    let tasks = &tasks.info[0];
    assert_eq!(tasks.finish_ids, [43703]);
    assert!(tasks.tasks.contains(&ActTask {
        id: 43702,
        progress: 7
    }));
    assert!(tasks.tasks.contains(&ActTask {
        id: 43701,
        progress: 0
    }));
    assert_eq!(tasks.tasks.len(), 2);

    let quick = |auth: &mut std::net::TcpStream, id| {
        common::send(
            auth,
            20207,
            4,
            &Cs20207 {
                act_id: 7031,
                task_id: id,
                item_cost: 1,
            }
            .encode_to_vec(),
        );
        let frame = read_frame(auth).unwrap().unwrap();
        assert_eq!(frame.packet_id, 20208);
        Sc20208::decode(frame.payload.as_slice()).unwrap()
    };
    assert_ne!(quick(&mut auth, 43704).result, 0);
    let response = quick(&mut auth, 43701);
    assert_eq!(response.result, 0);
    assert_eq!(
        response.award_list,
        [Dropinfo {
            r#type: 8,
            id: 59599,
            number: 60
        }]
    );
    assert_ne!(quick(&mut auth, 43701).result, 0);

    let submit = |auth: &mut std::net::TcpStream| {
        common::send(
            auth,
            20205,
            5,
            &Cs20205 {
                act_id: 7031,
                task_ids: vec![43702],
            }
            .encode_to_vec(),
        );
        let frame = read_frame(auth).unwrap().unwrap();
        assert_eq!(frame.packet_id, 20206);
        Sc20206::decode(frame.payload.as_slice()).unwrap()
    };
    assert_eq!(
        submit(&mut auth),
        Sc20206 {
            result: 0,
            award_list: response.award_list
        }
    );
    assert_eq!(read_frame(&mut auth).unwrap().unwrap().packet_id, 20204);
    assert_ne!(submit(&mut auth).result, 0);

    let login = sync(&mut auth);
    let tasks = Sc20201::decode(login[&20201].as_slice()).unwrap();
    assert_eq!(tasks.info[0].finish_ids, [43703, 43701, 43702]);
    assert!(tasks.info[0].tasks.is_empty());
    let activities = Sc11200::decode(login[&11200].as_slice()).unwrap();
    assert_eq!(
        activities
            .activity_list
            .iter()
            .find(|a| a.id == 7031)
            .unwrap()
            .data1,
        Some(130)
    );
    let bag = Sc15001::decode(login[&15001].as_slice()).unwrap();
    assert_eq!(
        bag.item_list
            .iter()
            .find(|item| item.id == 15013)
            .unwrap()
            .count,
        1
    );
    drop((server, unauth, auth));
    std::fs::remove_file(state).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}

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
