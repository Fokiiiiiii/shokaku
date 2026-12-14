use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs11710, Cs11720, Sc11711, Sc11721},
    protocol::read_frame,
};

#[test]
fn chat_read_deduplicates_and_rejects_unknown_atomically() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((unauth, auth, server));
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["instagram_chat"] = serde_json::json!({"groups":{"100":{"skin_id":0,"favorite":false,"current_topic":10,"topics":{"10":{"operation_time":123,"read":false,"replies":[]},"11":{"operation_time":124,"read":false,"replies":[]}}}}});
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let (server, _unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    for (ids, result) in [(vec![10, 99], 1), (vec![10, 10], 0)] {
        common::send(
            &mut auth,
            11720,
            10,
            &Cs11720 {
                chat_group_id_list: ids,
            }
            .encode_to_vec(),
        );
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(
            Sc11721::decode(frame.payload.as_slice()).unwrap().result,
            result
        );
        common::send(&mut auth, 11710, 11, &Cs11710 { r#type: 0 }.encode_to_vec());
        let frame = read_frame(&mut auth).unwrap().unwrap();
        let data = Sc11711::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(data.groups[0].chat_group_list[0].read_flag, 1 - result);
        assert_eq!(data.groups[0].chat_group_list[1].read_flag, 0);
    }
    drop((auth, server));
    std::fs::remove_file(state_path).unwrap();
}
