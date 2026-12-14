use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs11710, Cs11716, Cs11718, Sc11711, Sc11717, Sc11719},
    protocol::read_frame,
};

#[test]
fn chat_preferences_validate_and_survive_restart() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["instagram_chat"] = serde_json::json!({"groups":{"42":{"skin_id":0,"favorite":false,"current_topic":7,"topics":{"7":{"operation_time":10,"read":false,"replies":[]},"8":{"operation_time":11,"read":true,"replies":[]}}}}});
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let (server, _, mut client) = common::launch(&path, &state_path, None);
    common::login(&mut client);
    for (group_id, value, expected) in [(42, 2, 1), (99, 1, 1), (42, 1, 0)] {
        common::send(
            &mut client,
            11716,
            1,
            &Cs11716 { group_id, value }.encode_to_vec(),
        );
        let frame = read_frame(&mut client).unwrap().unwrap();
        assert_eq!(frame.packet_id, 11717);
        assert_eq!(
            Sc11717::decode(frame.payload.as_slice()).unwrap().result,
            expected
        );
    }
    for (chat_group_id, expected) in [(99, 1), (8, 0)] {
        common::send(
            &mut client,
            11718,
            2,
            &Cs11718 { chat_group_id }.encode_to_vec(),
        );
        let frame = read_frame(&mut client).unwrap().unwrap();
        assert_eq!(frame.packet_id, 11719);
        assert_eq!(
            Sc11719::decode(frame.payload.as_slice()).unwrap().result,
            expected
        );
    }
    drop((client, server));
    let (server, _, mut client) = common::launch(&path, &state_path, None);
    common::login(&mut client);
    common::send(
        &mut client,
        11710,
        3,
        &Cs11710 { r#type: 0 }.encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    let response = Sc11711::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(response.groups[0].favorite, 1);
    assert_eq!(response.groups[0].cur_chat_group, 8);
    drop((client, server));
    std::fs::remove_file(state_path).unwrap();
}
