use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    player::attire_packets::{self, AttireState, Request, Response},
    proto::Sc11003,
    protocol::read_frame,
};

#[test]
fn applied_combat_ui_survives_projection() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, _unauth, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    common::send(
        &mut auth,
        11005,
        42,
        &Request {
            attire_type: 4,
            id: 101,
        }
        .encode_to_vec(),
    );
    let reply = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((reply.packet_id, reply.packet_index), (11006, 42));
    assert_eq!(
        Response::decode(reply.payload.as_slice()).unwrap().result,
        0
    );

    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let state: AttireState = serde_json::from_value(document["attire"].clone()).unwrap();
    let payload = attire_packets::project(snapshot.payload(11003).unwrap(), &state).unwrap();
    assert_eq!(Sc11003::decode(payload.as_slice()).unwrap().battle_ui, 101);
    let _ = std::fs::remove_file(state_path);
}
