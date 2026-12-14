use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn theme_lifecycle_and_report_survive_restart() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((unauth, auth, server));
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let theme = Dormtheme {
        id: "1900011".into(),
        name: "Room".into(),
        user_id: 190001,
        pos: 1,
        upload_time: 123,
        ..Default::default()
    };
    doc["theme_lists"] = serde_json::json!({"custom": {"1900011": theme.encode_to_vec()}, "collected": {"other": 123}});
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    let cases = [
        (19125, Cs19125 { pos: 1 }.encode_to_vec()),
        (
            19127,
            Cs19127 {
                theme_id: "other".into(),
            }
            .encode_to_vec(),
        ),
        (
            19129,
            Cs19129 {
                target_id: 8,
                target_name: "Player".into(),
                theme_id: "other".into(),
                theme_name: "Room".into(),
                reason: 1,
            }
            .encode_to_vec(),
        ),
        (19123, Cs19123 { pos: 1 }.encode_to_vec()),
    ];
    for (id, payload) in cases {
        common::send(&mut auth, id, 1, &payload);
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(frame.packet_id, id + 1);
        let result = match id {
            19123 => Sc19124::decode(frame.payload.as_slice()).unwrap().result,
            19125 => Sc19126::decode(frame.payload.as_slice()).unwrap().result,
            19127 => Sc19128::decode(frame.payload.as_slice()).unwrap().result,
            _ => Sc19130::decode(frame.payload.as_slice()).unwrap().result,
        };
        assert_eq!(result, 0);
    }
    drop((auth, unauth, server));
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(doc["theme_reports"]["reports"][0]["theme_id"], "other");
    assert_eq!(doc["theme_reports"]["reports"][0]["target_id"], 8);
    assert!(doc["theme_lists"]["custom"].as_object().unwrap().is_empty());
    assert!(
        doc["theme_lists"]["collected"]
            .as_object()
            .unwrap()
            .is_empty()
    );
    let (server, unauth, auth) = common::launch(&path, &state_path, None);
    drop((auth, unauth, server));
    std::fs::remove_file(state_path).unwrap();
}
