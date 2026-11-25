#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs11023, Sc11003, Sc11024},
    protocol::read_frame,
};

#[test]
fn tcp_refund_info_matches_login_snapshot() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let expected = Sc11003::decode(snapshot.payload(11003).unwrap())
        .unwrap()
        .refund_shop_info_list;
    let (_server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    let request = Cs11023 { r#type: 1 }.encode_to_vec();
    common::rejection_or_silence(&mut unauth, 11023, &request);
    common::login(&mut auth);
    common::rejection_or_silence(&mut auth, 11023, &[]);
    common::send(&mut auth, 11023, 42, &request);
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (11024, 42));
    let reply = Sc11024::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(reply.result, 0);
    assert_eq!(reply.shop_info, expected);
    std::fs::remove_file(state_path).unwrap();
}
