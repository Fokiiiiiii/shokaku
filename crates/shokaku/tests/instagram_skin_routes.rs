#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs11710, Cs11714, Sc11711, Sc11715},
    protocol::read_frame,
};

#[test]
fn chat_skin_validates_and_survives_restart() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let group = 12001;
    let (data, grant) = common::grant_fixture(&[group]);
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    document["instagram_chat"] = serde_json::json!({"groups":{group.to_string():{"skin_id":0,"favorite":false,"current_topic":7,"topics":{"7":{"operation_time":10,"read":false,"replies":[]}}}}});
    std::fs::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let (server, _, mut client) =
        common::launch_with_grant(&path, &state_path, Some(&data), Some(&grant));
    common::login(&mut client);
    for (group_id, skin_id, expected) in [
        (group, u32::MAX, 1),
        (u32::MAX, 12201, 1),
        (group, 12203, 1),
        (group, 12201, 0),
    ] {
        common::send(
            &mut client,
            11714,
            1,
            &Cs11714 { group_id, skin_id }.encode_to_vec(),
        );
        let frame = read_frame(&mut client).unwrap().unwrap();
        assert_eq!(frame.packet_id, 11715);
        assert_eq!(
            Sc11715::decode(frame.payload.as_slice()).unwrap().result,
            expected
        );
    }
    drop((client, server));
    let (server, _, mut client) =
        common::launch_with_grant(&path, &state_path, Some(&data), Some(&grant));
    common::login(&mut client);
    common::send(
        &mut client,
        11710,
        2,
        &Cs11710 { r#type: 0 }.encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(
        Sc11711::decode(frame.payload.as_slice()).unwrap().groups[0].skin_id,
        12201
    );
    drop((client, server));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
