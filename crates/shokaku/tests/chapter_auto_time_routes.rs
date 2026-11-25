#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs13016, Sc13017},
    protocol::read_frame,
};

#[test]
fn chapter_auto_time_rejects_empty_selection_and_missing_fields() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    let request = Cs13016 {
        ticket_num_1: 0,
        ticket_num_3: 0,
    }
    .encode_to_vec();
    common::rejection_or_silence(&mut unauth, 13016, &request);
    common::login(&mut auth);
    common::rejection_or_silence(&mut auth, 13016, &[8, 1]);
    common::send(&mut auth, 13016, 42, &request);
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (13017, 42));
    assert_ne!(
        Sc13017::decode(response.payload.as_slice()).unwrap().result,
        0
    );
    std::fs::remove_file(state_path).unwrap();
}
