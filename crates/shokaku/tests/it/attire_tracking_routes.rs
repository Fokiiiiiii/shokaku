use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    network::tracking_packets::Cs10993,
    player::attire_packets::{Request as AttireRequest, Response as AttireResponse},
    player::cheater_mark::{Request as MarkRequest, Response as MarkResponse},
    protocol::read_frame,
};

#[test]
fn tracking_mark_and_attire_routes_work() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    let tracking = Cs10993 {
        action_system: 1,
        action_id: 7,
        action_des: "attire screen".into(),
        action_arg: Some(0),
    }
    .encode_to_vec();
    common::rejection_or_silence(&mut unauth, 10993, &tracking);
    common::login(&mut auth);
    common::rejection_or_silence(&mut auth, 10993, &tracking);

    let ur_tracking = shokaku::ship::ur_exchange_tracking::Request {
        track_typ: 1,
        ship_tid: 19901,
        from: 2,
    }
    .encode_to_vec();
    common::rejection_or_silence(&mut auth, 11212, &ur_tracking);

    common::send(
        &mut auth,
        10994,
        51,
        &MarkRequest { kind: 99 }.encode_to_vec(),
    );
    let marked = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((marked.packet_id, marked.packet_index), (10995, 51));
    assert_eq!(
        MarkResponse::decode(marked.payload.as_slice())
            .unwrap()
            .result,
        0
    );

    common::send(
        &mut auth,
        10994,
        52,
        &MarkRequest { kind: 11 }.encode_to_vec(),
    );
    let rejected = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        MarkResponse::decode(rejected.payload.as_slice())
            .unwrap()
            .result,
        1
    );

    common::send(
        &mut auth,
        11005,
        53,
        &AttireRequest {
            attire_type: 4,
            id: 101,
        }
        .encode_to_vec(),
    );
    let applied = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((applied.packet_id, applied.packet_index), (11006, 53));
    assert_eq!(
        AttireResponse::decode(applied.payload.as_slice())
            .unwrap()
            .result,
        0
    );

    common::send(
        &mut auth,
        11005,
        54,
        &AttireRequest {
            attire_type: 2,
            id: u32::MAX,
        }
        .encode_to_vec(),
    );
    let rejected = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((rejected.packet_id, rejected.packet_index), (11006, 54));
    assert_eq!(
        AttireResponse::decode(rejected.payload.as_slice())
            .unwrap()
            .result,
        1
    );

    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(doc["cheater_marks"][0]["reason"], 99);
    assert_eq!(doc["attire"]["battle_ui"], 101);
    let _ = std::fs::remove_file(state_path);
}
