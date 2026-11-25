#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs11025, Cs11027, Cs11029, Cs11100, Sc11026, Sc11028, Sc11101},
    protocol::read_frame,
};

#[test]
fn survey_tracking_and_gm_routes_follow_client_flow() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, _, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    let survey_id = 1014;
    let state = Cs11027 { survey_id }.encode_to_vec();
    common::send(&mut auth, 11027, 10, &state);
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (11028, 10));
    assert_eq!(Sc11028::decode(frame.payload.as_slice()).unwrap().result, 0);
    common::send(&mut auth, 11025, 11, &Cs11025 { survey_id }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (11026, 11));
    assert_eq!(Sc11026::decode(frame.payload.as_slice()).unwrap().result, 1);
    common::send(&mut auth, 11027, 12, &state);
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc11028::decode(frame.payload.as_slice()).unwrap().result, 0);
    common::rejection_or_silence(
        &mut auth,
        11029,
        &Cs11029 {
            track_typ: 1,
            int_arg1: 0,
            int_arg2: 0,
            int_arg3: 0,
            str_arg1: String::new(),
        }
        .encode_to_vec(),
    );
    common::send(
        &mut auth,
        11100,
        13,
        &Cs11100 {
            cmd: "time".into(),
            arg1: None,
            arg2: None,
            arg3: None,
            arg4: None,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (11101, 13));
    let response = Sc11101::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert!(response.msg.unwrap().starts_with("CMD:time Result:ok "));
    let _ = std::fs::remove_file(state_path);
}
