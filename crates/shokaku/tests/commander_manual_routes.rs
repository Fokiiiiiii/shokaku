#[allow(dead_code)]
mod common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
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
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert_eq!(doc["commander_manual"]["pages"]["998100"]["award"], 1);
    let _ = std::fs::remove_file(state_path);
    let _ = std::fs::remove_dir_all(data);
}
