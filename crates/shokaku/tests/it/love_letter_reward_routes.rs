use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs12402, Cs12406, Sc12403, Sc12407},
    protocol::read_frame,
};

#[test]
fn love_letter_reward_route_grants_once_and_restores_state() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["love_letter"] = serde_json::json!({"medals":{"42":{"exp":1000,"level":5}},"letters":{},"converted_letters":{},"converted":[],"rewarded":[]});
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(data.join("lover_reward.json"), r#"{"101":{"total_level":5,"show_reward":{"1":{"1":2,"2":15006,"3":1}}},"102":{"total_level":10,"show_reward":[[2,15006,1]]}}"#).unwrap();
    let (server, mut unauth, mut client) = common::launch(&path, &state_path, Some(&data));
    let request = |ids| Cs12402 { id_list: ids }.encode_to_vec();
    common::rejection_or_silence(&mut unauth, 12402, &request(vec![101]));
    common::login(&mut client);
    for (ids, expected) in [
        (vec![101, 102], 1),
        (vec![101, 101], 1),
        (vec![101], 0),
        (vec![101], 1),
    ] {
        common::send(&mut client, 12402, 1, &request(ids));
        let frame = read_frame(&mut client).unwrap().unwrap();
        assert_eq!(frame.packet_id, 12403);
        let response = Sc12403::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(response.result, expected);
        assert_eq!(response.drop_list.len(), usize::from(expected == 0));
    }
    drop(server);
    let (server, _, mut client) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut client);
    common::send(
        &mut client,
        12406,
        2,
        &Cs12406 { r#type: 0 }.encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(
        Sc12407::decode(frame.payload.as_slice())
            .unwrap()
            .rewarded_list,
        [101]
    );
    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(saved["inventory"]["deltas"][0]["id"], 15006);
    assert_eq!(saved["inventory"]["deltas"][0]["amount"], 1);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
