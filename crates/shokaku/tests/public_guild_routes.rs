#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs62100, Sc62101},
    protocol::read_frame,
};

#[test]
fn public_guild_technology_login_route() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    let request = Cs62100 { r#type: 0 }.encode_to_vec();
    common::rejection_or_silence(&mut unauth, 62100, &request);
    common::login(&mut auth);
    common::rejection_or_silence(&mut auth, 62100, &[]);
    for index in [41, 42] {
        common::send(&mut auth, 62100, index, &request);
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!((frame.packet_id, frame.packet_index), (62101, index));
        let response = Sc62101::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(
            response
                .technologys
                .iter()
                .map(|tech| (tech.id, tech.state, tech.progress))
                .collect::<Vec<_>>(),
            vec![
                (2030, 0, 0),
                (3030, 0, 0),
                (4009, 0, 0),
                (5009, 0, 0),
                (6012, 0, 0)
            ]
        );
    }
    std::fs::remove_file(state_path).unwrap();
}
