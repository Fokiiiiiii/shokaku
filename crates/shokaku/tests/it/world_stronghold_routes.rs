use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs33000, Cs33112, Sc33001, Sc33113},
    protocol::read_frame,
};

#[test]
fn world_strongholds_spawn_and_survive_relogin() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, auth) = common::start(&path, &snapshot);
    drop(auth);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["world"] = serde_json::json!({"map_id":5,"enter_map_id":2,"camp":1,"action_power":50,"action_power_extra":0,"last_recover_timestamp":0,"exchange_count":0,"row":4,"column":4,"progress":100});
    crate::support::state::write(&state_path, document.to_string()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(data.join("world_chapter_colormask.json"), r#"{"10":{"world":1,"sairen_chapter":[100]},"11":{"world":1,"sairen_chapter":[101]},"12":{"world":1,"sairen_chapter":[102]}}"#).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(&mut auth, 33112, 1, &Cs33112 { r#type: 2 }.encode_to_vec());
    let first =
        Sc33113::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(first.result, 0);
    assert_eq!(first.sairen_chapter.len(), 2);
    common::send(&mut auth, 33112, 2, &Cs33112 { r#type: 2 }.encode_to_vec());
    let second =
        Sc33113::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(first.sairen_chapter, second.sairen_chapter);
    drop(auth);
    drop(server);
    let mut saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    saved["world"]["stronghold_since"] = serde_json::json!(1);
    crate::support::state::write(&state_path, saved.to_string()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(&mut auth, 33000, 3, &Cs33000 { r#type: 0 }.encode_to_vec());
    let state =
        Sc33001::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    let chapters = state.world.unwrap().sairen_chapter;
    assert_eq!(chapters.len(), 3);
    assert!(first.sairen_chapter.iter().all(|id| chapters.contains(id)));
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
