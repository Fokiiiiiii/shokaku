#[allow(dead_code)]
mod common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs13109, Cs13301, Cs13501, Cs13505, Sc13110, Sc13302, Sc13502, Sc13506},
    protocol::read_frame,
};

#[test]
fn tcp_chapter_queries_return_client_compatible_data() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, _unauth, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);

    common::send(&mut auth, 13109, 1, &Cs13109 { id: 101 }.encode_to_vec());
    let drops = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(drops.packet_id, 13110);
    assert!(
        Sc13110::decode(drops.payload.as_slice())
            .unwrap()
            .drop_ship_list
            .is_empty()
    );

    common::send(&mut auth, 13301, 2, &Cs13301 { r#type: 0 }.encode_to_vec());
    let escort = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(escort.packet_id, 13302);
    let escort = Sc13302::decode(escort.payload.as_slice()).unwrap();
    assert!(escort.escort_info.is_empty());
    assert!(escort.drop_list.is_empty());

    common::send(
        &mut auth,
        13501,
        3,
        &Cs13501 { active_id: 1 }.encode_to_vec(),
    );
    let activation = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(activation.packet_id, 13502);
    assert_eq!(
        Sc13502::decode(activation.payload.as_slice())
            .unwrap()
            .result,
        0
    );

    common::send(&mut auth, 13505, 4, &Cs13505 { r#type: 0 }.encode_to_vec());
    let info = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(info.packet_id, 13506);
    assert!(
        Sc13506::decode(info.payload.as_slice())
            .unwrap()
            .remap_count_list
            .is_empty()
    );

    let _ = std::fs::remove_file(state_path);
}
