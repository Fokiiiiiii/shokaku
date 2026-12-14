use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs11800, Cs15300},
    protocol::read_frame,
};

#[test]
fn appreciation_version_is_authenticated_silent_and_persisted() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    let message = Cs15300 {
        r#type: 0,
        ver_str: "version-42".into(),
    }
    .encode_to_vec();
    common::rejection_or_silence(&mut unauth, 15300, &message);
    assert!(
        String::from_utf8(crate::support::state::read(&state_path).unwrap())
            .unwrap()
            .find("version-42")
            .is_none()
    );
    common::login(&mut auth);
    common::rejection_or_silence(&mut auth, 15300, &message);
    common::send(&mut auth, 11800, 2, &Cs11800 { r#type: 0 }.encode_to_vec());
    assert_eq!(read_frame(&mut auth).unwrap().unwrap().packet_id, 11801);
    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(saved["appreciation_version"], "version-42");
    common::rejection_or_silence(
        &mut auth,
        15300,
        &Cs15300 {
            r#type: 1,
            ver_str: "bad".into(),
        }
        .encode_to_vec(),
    );
    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(saved["appreciation_version"], "version-42");
}
