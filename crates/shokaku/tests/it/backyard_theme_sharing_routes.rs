use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs19103, Cs19107, Cs19111, Cs19119, Dormtheme, Sc19104, Sc19108, Sc19112, Sc19120},
    protocol::read_frame,
};

#[test]
fn theme_sharing_routes_publish_and_collect_persisted_themes() {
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
        ..Default::default()
    };
    let other = Dormtheme {
        id: "other".into(),
        name: "Other".into(),
        user_id: 42,
        pos: 1,
        upload_time: 123,
        ..Default::default()
    };
    doc["theme_lists"] = serde_json::json!({"custom": {"1900011": own.encode_to_vec(), "other": other.encode_to_vec()}, "collected": {}});
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);

    common::send(&mut auth, 19103, 1, &Cs19103 { typ: 0 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(frame.packet_id, 19104);
    assert_eq!(Sc19104::decode(frame.payload.as_slice()).unwrap().result, 0);
    common::send(&mut auth, 19107, 2, &Cs19107 { typ: 0 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(frame.packet_id, 19108);
    assert_eq!(Sc19108::decode(frame.payload.as_slice()).unwrap().result, 0);
    common::send(&mut auth, 19111, 3, &Cs19111 { pos: 1 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(frame.packet_id, 19112);
    assert_eq!(Sc19112::decode(frame.payload.as_slice()).unwrap().result, 0);
    common::send(
        &mut auth,
        19119,
        4,
        &Cs19119 {
            theme_id: "other".into(),
            upload_time: 123,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(frame.packet_id, 19120);
    assert_eq!(Sc19120::decode(frame.payload.as_slice()).unwrap().result, 0);
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let bytes: Vec<u8> =
        serde_json::from_value(doc["theme_lists"]["custom"]["1900011"].clone()).unwrap();
    assert!(Dormtheme::decode(bytes.as_slice()).unwrap().upload_time > 0);
    assert_eq!(doc["theme_lists"]["collected"]["other"], 123);
    drop((auth, unauth, server));
    std::fs::remove_file(state_path).unwrap();
}
