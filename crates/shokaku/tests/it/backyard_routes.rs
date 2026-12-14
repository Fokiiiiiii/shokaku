use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs19002, Cs19008, Cs19016, Cs19018, Cs19024, Sc19001, Sc19003, Sc19017, Sc19019, Sc19025,
        Sc50101,
    },
    protocol::read_frame,
};

#[test]
fn backyard_snapshot_queries_return_owned_state() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, mut auth) = common::start(&path, &snapshot);
    drop(unauth);
    common::login(&mut auth);

    common::send(&mut auth, 19018, 8, &Cs19018 { id: 0 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (19019, 8));
    assert!(
        Sc19019::decode(frame.payload.as_slice())
            .unwrap()
            .theme_list
            .is_empty()
    );

    common::send(&mut auth, 19024, 9, &Cs19024 { r#type: 0 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (19025, 9));
    let visitor = Sc19025::decode(frame.payload.as_slice()).unwrap();
    let dorm = Sc19001::decode(snapshot.payload(19001).unwrap()).unwrap();
    assert_eq!(visitor.furniture_put_list, dorm.furniture_put_list);
    assert!(visitor.visitor.is_none());

    drop((auth, server));
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn backyard_layout_save_failure_sends_a_client_notice() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, mut auth) = common::start(&path, &snapshot);
    drop(unauth);
    common::login(&mut auth);
    let request = Cs19008 {
        floor: 1,
        furniture_put_list: Vec::new(),
    };
    let database_path = shokaku::player::database::path(&state_path);
    let original = std::fs::read(&database_path).unwrap();
    std::fs::remove_file(&database_path).unwrap();
    std::fs::create_dir(&database_path).unwrap();
    common::send(&mut auth, 19008, 10, &request.encode_to_vec());
    let notice = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((notice.packet_id, notice.packet_index), (50101, 0));
    let notice = Sc50101::decode(notice.payload.as_slice()).unwrap();
    assert_eq!(notice.r#type, 100);
    assert!(notice.content.contains("家具の配置を保存できませんでした"));

    std::fs::remove_dir(&database_path).unwrap();
    std::fs::write(&database_path, original).unwrap();
    common::send(&mut auth, 19008, 11, &request.encode_to_vec());
    common::send(&mut auth, 19018, 12, &Cs19018 { id: 0 }.encode_to_vec());
    let barrier = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((barrier.packet_id, barrier.packet_index), (19019, 12));
    let saved = crate::support::state::read(&state_path).unwrap();
    let doc: serde_json::Value = serde_json::from_slice(&saved).unwrap();
    assert!(doc["backyard"]["snapshot"].is_array());

    drop((auth, server));
    std::fs::remove_file(&database_path).unwrap();
    std::fs::remove_file(state_path.with_extension("redb.lock")).unwrap();
}

#[test]
fn backyard_add_ship_and_rename_update_saved_snapshot() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, mut auth) = common::start(&path, &snapshot);
    drop(unauth);
    common::login(&mut auth);

    common::send(
        &mut auth,
        19002,
        20,
        &Cs19002 {
            ship_id: 0,
            r#type: 1,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (19003, 20));
    assert_eq!(Sc19003::decode(frame.payload.as_slice()).unwrap().result, 1);

    common::send(
        &mut auth,
        19016,
        21,
        &Cs19016 {
            name: "Dorm Test".into(),
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (19017, 21));
    assert_eq!(Sc19017::decode(frame.payload.as_slice()).unwrap().result, 0);

    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let bytes = document["backyard"]["snapshot"]
        .as_array()
        .unwrap()
        .iter()
        .map(|byte| byte.as_u64().unwrap() as u8)
        .collect::<Vec<_>>();
    let saved = Sc19001::decode(bytes.as_slice()).unwrap();
    assert_eq!(saved.name, "Dorm Test");

    drop((auth, server));
    std::fs::remove_file(state_path).unwrap();
}
