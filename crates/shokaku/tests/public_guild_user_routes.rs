#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs60102, Sc60103},
    protocol::read_frame,
};

#[test]
fn public_guild_user_info_login_route() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    let request = Cs60102 { r#type: 0 }.encode_to_vec();
    common::rejection_or_silence(&mut unauth, 60102, &request);
    common::login(&mut auth);
    common::rejection_or_silence(&mut auth, 60102, &[]);
    common::send(&mut auth, 60102, 43, &request);
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (60103, 43));
    let response = Sc60103::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(response.user_info.donate_count, 0);
    assert_eq!(response.user_info.donate_tasks.len(), 3);
    assert_eq!(response.user_info.benefit_time, 0);
    assert!(response.user_info.tech_id.is_empty());
    assert_eq!(response.user_info.weekly_task_flag, 0);
    assert_eq!(response.user_info.extra_donate, 0);
    assert_eq!(response.user_info.extra_operation, 0);
    common::send(&mut auth, 60102, 44, &Cs60102 { r#type: 1 }.encode_to_vec());
    let rejected = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((rejected.packet_id, rejected.packet_index), (60103, 44));
    assert!(rejected.payload.is_empty());
    std::fs::remove_file(state_path).unwrap();
}
