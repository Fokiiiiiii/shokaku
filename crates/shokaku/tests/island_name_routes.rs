#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs21004, Cs21200, Sc21005, Sc21201},
    protocol::read_frame,
};

#[test]
fn island_name_persists_and_rejects_invalid_requests() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let base = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = base.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, _, mut auth) = common::start(&path, &base);
    common::login(&mut auth);
    for (name, kind, expected) in [
        ("島", 2, 0),
        ("再命名", 2, 1),
        ("", 1, 1),
        ("新しい島", 1, 0),
    ] {
        common::send(
            &mut auth,
            21004,
            1,
            &Cs21004 {
                name: name.into(),
                r#type: kind,
            }
            .encode_to_vec(),
        );
        let response = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(
            Sc21005::decode(response.payload.as_slice()).unwrap().ret,
            expected
        );
    }
    drop(auth);
    drop(server);
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(
        &mut auth,
        21200,
        2,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc21201::decode(response.payload.as_slice())
            .unwrap()
            .island
            .public_data
            .name,
        "新しい島"
    );
    drop(auth);
    drop(server);
    let _ = std::fs::remove_file(state_path);
}
