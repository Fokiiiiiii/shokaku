use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs11720, Sc11721},
    protocol::read_frame,
};

#[test]
fn chat_read_reports_persistence_failure() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    let state_path = shokaku::player::database::path(&state_path);
    std::fs::remove_file(&state_path).unwrap();
    std::fs::create_dir(&state_path).unwrap();
    common::send(&mut auth, 11720, 10, &Cs11720::default().encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(frame.packet_id, 11721);
    assert_eq!(Sc11721::decode(frame.payload.as_slice()).unwrap().result, 1);
    drop((auth, unauth, server));
    std::fs::remove_dir(state_path).unwrap();
}
