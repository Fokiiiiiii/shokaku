use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn chat_read_persists_across_restart() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((unauth, auth, server));
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["instagram_chat"] = serde_json::json!({"groups":{"100":{"skin_id":0,"favorite":true,"current_topic":10,"topics":{"10":{"operation_time":123,"read":false,"replies":[[1,2]]},"11":{"operation_time":124,"read":false,"replies":[]}}}}});
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let (server, _unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(&mut auth, 11710, 9, &Cs11710 { r#type: 0 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let data = Sc11711::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(data.groups[0].chat_group_list[0].read_flag, 0);
    assert_eq!(data.groups[0].chat_group_list[0].reply_list[0].value, 2);
    common::send(
        &mut auth,
        11720,
        10,
        &Cs11720 {
            chat_group_id_list: vec![10],
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc11721::decode(frame.payload.as_slice()).unwrap().result, 0);
    drop((auth, server));
    let (server, _unauth2, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(&mut auth, 11710, 11, &Cs11710 { r#type: 0 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let data = Sc11711::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(data.groups[0].chat_group_list[0].read_flag, 1);
    assert_eq!(data.groups[0].chat_group_list[1].read_flag, 0);
    common::send(
        &mut auth,
        11720,
        12,
        &Cs11720 {
            chat_group_id_list: vec![],
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc11721::decode(frame.payload.as_slice()).unwrap().result, 0);
    common::send(&mut auth, 11710, 13, &Cs11710 { r#type: 0 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let data = Sc11711::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(data.groups[0].chat_group_list[1].read_flag, 1);
    drop((auth, server));
    std::fs::remove_file(state_path).unwrap();
}
