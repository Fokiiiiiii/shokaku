use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs40005, Sc40006},
    protocol::read_frame,
};

#[test]
fn quit_battle_returns_success() {
    let path = crate::support::snapshot_file();
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    let payload = Cs40005 { system: 2 }.encode_to_vec();
    common::rejection_or_silence(&mut unauth, 40005, &payload);
    common::login(&mut auth);
    common::send(&mut auth, 40005, 42, &payload);
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (40006, 42));
    assert_eq!(Sc40006::decode(frame.payload.as_slice()).unwrap().result, 0);
    let _ = std::fs::remove_file(state_path);
}
