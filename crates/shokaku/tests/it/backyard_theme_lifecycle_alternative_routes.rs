use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs19121, Cs19123, Dormtheme, Sc19122, Sc19124},
    protocol::read_frame,
};

#[test]
fn theme_lifecycle_routes_like_and_delete_templates() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let own = Dormtheme {
        id: "1900011".into(),
        name: "Own".into(),
        user_id: 190001,
        pos: 1,
        upload_time: 123,
        ..Default::default()
    };
    let other = Dormtheme {
        id: "other".into(),
        name: "Other".into(),
        user_id: 42,
        pos: 1,
        upload_time: 456,
        ..Default::default()
    };
    doc["theme_lists"] = serde_json::json!({"custom": {"1900011": own.encode_to_vec(), "other": other.encode_to_vec()}, "collected": {"1900011": 123}});
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);

    common::send(
        &mut auth,
        19121,
        1,
        &Cs19121 {
            theme_id: "other".into(),
            upload_time: 456,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(frame.packet_id, 19122);
    assert_eq!(Sc19122::decode(frame.payload.as_slice()).unwrap().result, 0);
    common::send(&mut auth, 19123, 2, &Cs19123 { pos: 1 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(frame.packet_id, 19124);
    assert_eq!(Sc19124::decode(frame.payload.as_slice()).unwrap().result, 0);
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let bytes: Vec<u8> =
        serde_json::from_value(doc["theme_lists"]["custom"]["other"].clone()).unwrap();
    assert_eq!(Dormtheme::decode(bytes.as_slice()).unwrap().like_count, 1);
    assert!(doc["theme_lists"]["custom"].get("1900011").is_none());
    assert!(doc["theme_lists"]["collected"].get("1900011").is_none());
    drop((auth, unauth, server));
    std::fs::remove_file(state_path).unwrap();
}
