use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs19105, Cs19115, Dormtheme, Sc19106, Sc19116},
    protocol::read_frame,
};

#[test]
fn theme_lists_restore_saved_entries_and_reject_wrong_types() {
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
        id: "owned".into(),
        name: "Room".into(),
        user_id: 190001,
        pos: 1,
        ..Default::default()
    };
    doc["theme_lists"] = serde_json::json!({"custom": {"owned": theme.encode_to_vec()}, "collected": {"other": 123}});
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    for typ in [2, 3] {
        common::send(&mut auth, 19105, 1, &Cs19105 { typ }.encode_to_vec());
        let frame = read_frame(&mut auth).unwrap().unwrap();
        let response = Sc19106::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(response.result, u32::from(typ != 2));
        if typ == 2 {
            assert_eq!(response.theme_list, vec![theme.clone()]);
        }
    }
    for typ in [3, 2] {
        common::send(&mut auth, 19115, 1, &Cs19115 { typ }.encode_to_vec());
        let frame = read_frame(&mut auth).unwrap().unwrap();
        let response = Sc19116::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(response.result, i32::from(typ != 3));
        if typ == 3 {
            assert_eq!(response.theme_profile_list[0].id, "other");
            assert_eq!(response.theme_profile_list[0].upload_time, 123);
        }
    }
    drop((auth, unauth, server));
    std::fs::remove_file(state_path).unwrap();
}
