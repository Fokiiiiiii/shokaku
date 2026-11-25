#[allow(dead_code)]
mod common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs19113, Cs19117, Sc19114, Sc19118},
    protocol::read_frame,
};

#[test]
fn public_theme_shop_and_detail_requests_get_client_responses() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    common::rejection_or_silence(
        &mut unauth,
        19117,
        &Cs19117 {
            typ: 2,
            page: 1,
            num: 6,
        }
        .encode_to_vec(),
    );
    common::login(&mut auth);

    common::send(
        &mut auth,
        19117,
        51,
        &Cs19117 {
            typ: 2,
            page: 1,
            num: 6,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (19118, 51));
    let shop = Sc19118::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(shop.result, 0);
    assert!(shop.theme_id_list.is_empty());

    common::send(
        &mut auth,
        19113,
        52,
        &Cs19113 {
            theme_id: "missing-theme".to_owned(),
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (19114, 52));
    assert_eq!(
        Sc19114::decode(frame.payload.as_slice()).unwrap().result,
        20
    );

    std::fs::remove_file(state_path).unwrap();
}
