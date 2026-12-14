use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::{encode_frame, read_frame},
};

#[test]
fn tcp_commander_manual_accepts_tasks_and_claims_page_reward() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("tutorial_handbook_task.json"),
        r#"{"998100":{"task_list":[[[998101],[]]],"target":[1],"drop_client":[[[2,42,3]]],"unlock":[]}}"#,
    )
    .unwrap();
    std::fs::write(
        data.join("task_data_template.json"),
        r#"{"998101":{"sub_type":2003,"target_num":1,"award_display":[2,42,1]}}"#,
    )
    .unwrap();
    let (_server, _unauth, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        22302,
        1,
        &Cs22302 {
            id: 998100,
            index: 1,
        }
        .encode_to_vec(),
    );
    let reply = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc22303::decode(reply.payload.as_slice()).unwrap().result, 0);
    let pushed = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(pushed.packet_id, 20003);
    assert_eq!(
        Sc20003::decode(pushed.payload.as_slice()).unwrap().info[0].id,
        998101
    );

    common::send(
        &mut auth,
        20009,
        2,
        &Cs20009 {
            progressinfo: vec![TaskUpdate {
                id: 998101,
                mode: 0,
                progress: 1,
            }],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc20010::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        20011,
        3,
        &Cs20011 {
            id_list: vec![998101],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc20012::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .id_list,
        [998101]
    );

    common::send(&mut auth, 22304, 4, &Cs22304 { id: 998100 }.encode_to_vec());
    let reward =
        Sc22305::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(reward.result, 0);
    assert_eq!(
        (reward.drop_list[0].id, reward.drop_list[0].number),
        (42, 3)
    );
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(doc["commander_manual"]["pages"]["998100"]["award"], 1);
    let _ = std::fs::remove_file(state_path);
    let _ = std::fs::remove_dir_all(data);
}

#[test]
fn tcp_commander_manual_claims_imported_progress_once() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let snapshot = Snapshot::load(path, Region::Jp, 190001).unwrap();
    let data = common::gamedata_dir();
    let snapshot_path = data.join("login.frames");
    let handbook = Sc22300 {
        handbooks: vec![
            Tuthandbook {
                id: 998100,
                pt: 2,
                award: 1,
                finished_task_ids: vec![998101],
            },
            Tuthandbook {
                id: 998200,
                pt: 1,
                award: 0,
                finished_task_ids: vec![998201],
            },
        ],
        finished_task_ids: vec![998102],
    }
    .encode_to_vec();
    let frames: Vec<_> = snapshot
        .frames()
        .flat_map(|frame| {
            let payload = if frame.packet_id == 22300 {
                handbook.as_slice()
            } else {
                &frame.payload
            };
            encode_frame(frame.packet_id, frame.packet_index, payload).unwrap()
        })
        .collect();
    std::fs::write(&snapshot_path, frames).unwrap();
    std::fs::write(
        data.join("tutorial_handbook_task.json"),
        r#"{"998100":{"task_list":[[[998101,998102],[]]],"target":[1,2],"drop_client":[[[2,42,1]],[[2,42,3]]]},"998200":{"task_list":[[[998201],[]]],"target":[1],"drop_client":[[[2,42,2]]]}}"#,
    )
    .unwrap();
    let imported = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&snapshot_path, &imported);
    drop((server, unauth, auth));
    let (server, unauth, mut auth) = common::launch(&snapshot_path, &state_path, Some(&data));
    common::login(&mut auth);
    let mut claim = |id, index| {
        common::send(&mut auth, 22304, index, &Cs22304 { id }.encode_to_vec());
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(frame.packet_id, 22305);
        Sc22305::decode(frame.payload.as_slice()).unwrap()
    };
    let reward = claim(998100, 4);
    assert_eq!(reward.result, 0);
    assert_eq!(reward.drop_list[0].number, 3);
    assert_eq!(claim(998100, 5).result, 1);
    assert_eq!(claim(998200, 6).drop_list[0].number, 2);
    drop((server, unauth, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
