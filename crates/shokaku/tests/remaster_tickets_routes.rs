#[allow(dead_code)]
mod common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs13503, Sc13504},
    protocol::read_frame,
};

#[test]
fn tcp_remaster_daily_claim() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, _unauth, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    let request = Cs13503 { r#type: 0 }.encode_to_vec();
    common::send(&mut auth, 13503, 1, &request);
    let first = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(first.packet_id, 13504);
    assert_eq!(Sc13504::decode(first.payload.as_slice()).unwrap().result, 0);
    common::send(&mut auth, 13503, 2, &request);
    let second = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc13504::decode(second.payload.as_slice()).unwrap().result,
        1
    );
    let doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert!(doc["remaster_tickets"]["count"].is_number());
    let _ = std::fs::remove_file(state_path);
}
