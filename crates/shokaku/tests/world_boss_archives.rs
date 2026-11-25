#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn tcp_switch_world_boss_archives_persists_selection() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, _unauthenticated, mut authenticated) =
        common::start(&path, &snapshot);
    common::login(&mut authenticated);

    common::send(
        &mut authenticated,
        34501,
        6,
        &Cs34501 { r#type: 1 }.encode_to_vec(),
    );
    let frame = read_frame(&mut authenticated).unwrap().unwrap();
    assert_eq!(
        Sc34502::decode(frame.payload.as_slice())
            .unwrap()
            .default_boss_id,
        1
    );

    common::send(
        &mut authenticated,
        34527,
        7,
        &Cs34527 { boss_id: 4 }.encode_to_vec(),
    );
    let frame = read_frame(&mut authenticated).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (34528, 7));
    assert_eq!(Sc34528::decode(frame.payload.as_slice()).unwrap().result, 0);

    common::send(
        &mut authenticated,
        34501,
        8,
        &Cs34501 { r#type: 1 }.encode_to_vec(),
    );
    let frame = read_frame(&mut authenticated).unwrap().unwrap();
    assert_eq!(
        Sc34502::decode(frame.payload.as_slice())
            .unwrap()
            .default_boss_id,
        4
    );

    common::send(
        &mut authenticated,
        34527,
        9,
        &Cs34527 { boss_id: 19 }.encode_to_vec(),
    );
    let frame = read_frame(&mut authenticated).unwrap().unwrap();
    assert_eq!(Sc34528::decode(frame.payload.as_slice()).unwrap().result, 1);

    std::fs::remove_file(state_path).unwrap();
}
