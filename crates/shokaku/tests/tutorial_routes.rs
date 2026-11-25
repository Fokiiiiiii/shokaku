#[allow(dead_code)]
mod common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs11016, Cs11017, Cs11032, Sc11018, Sc11033},
    protocol::read_frame,
};

#[test]
fn tutorial_requests_save_progress_across_restart() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    common::send(
        &mut auth,
        11016,
        1,
        &Cs11016 {
            guide_index: 12,
            r#type: 1,
        }
        .encode_to_vec(),
    );
    common::send(
        &mut auth,
        11017,
        2,
        &Cs11017 { story_id: 2400001 }.encode_to_vec(),
    );
    let reply = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(reply.packet_id, 11018);
    assert_eq!(Sc11018::decode(reply.payload.as_slice()).unwrap().result, 0);
    common::send(
        &mut auth,
        11032,
        3,
        &Cs11032 {
            story_ids: vec![2400001, 2400002],
        }
        .encode_to_vec(),
    );
    let reply = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(reply.packet_id, 11033);
    assert_eq!(Sc11033::decode(reply.payload.as_slice()).unwrap().result, 0);
    drop((auth, unauth, server));
    let doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert_eq!(doc["tutorial"]["new_guide"], 12);
    assert_eq!(
        doc["tutorial"]["stories"],
        serde_json::json!([2400001, 2400002])
    );
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(
        &mut auth,
        11017,
        4,
        &Cs11017 { story_id: 2400001 }.encode_to_vec(),
    );
    assert_eq!(
        Sc11018::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    drop((server, unauth, auth));
    std::fs::remove_file(state_path).unwrap();
}
