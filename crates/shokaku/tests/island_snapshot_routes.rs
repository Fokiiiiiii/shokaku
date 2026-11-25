#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs21200, Sc21201},
    protocol::read_frame,
};

#[test]
fn island_snapshot_is_initialized_and_restored_after_restart() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = snapshot.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    let request = Cs21200 { island_id: id }.encode_to_vec();
    common::rejection_or_silence(&mut unauth, 21200, &request);
    common::login(&mut auth);
    common::rejection_or_silence(&mut auth, 21200, &[]);
    common::send(&mut auth, 21200, 12, &request);
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (21201, 12));
    let first = Sc21201::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(first.island.public_data.id, id);
    assert_eq!(first.island.public_data.level, 1);
    assert_eq!(first.island.public_data.storage_level, 1);
    assert_eq!(first.island.public_data.agora_level, 1);
    assert_eq!(first.island.private_data.as_ref().unwrap().season.id, 5);
    assert_eq!(first.player_position.map_id, 1004);
    drop(auth);
    drop(unauth);
    drop(server);
    let (_server, _unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(&mut auth, 21200, 13, &request);
    let second = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc21201::decode(second.payload.as_slice()).unwrap(), first);
    std::fs::remove_file(state_path).unwrap();
}
