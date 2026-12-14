use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs63001, Sc63002},
    protocol::read_frame,
};

#[test]
fn research_start_returns_and_persists_completion_time() {
    let Some(path) = common::rewrite_fixture(100, 0, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, mut auth) = common::start(&path, &snapshot);
    drop(unauth);
    common::login(&mut auth);

    common::send(
        &mut auth,
        63001,
        84,
        &Cs63001 {
            tech_id: 1,
            refresh_id: 1,
        }
        .encode_to_vec(),
    );
    let started =
        Sc63002::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(started.result, 0);
    assert!(started.time > 0);

    drop((server, auth));
    let stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(stored["technology_research"]["tech_id"], 1);
    assert_eq!(stored["technology_research"]["refresh_id"], 1);
    assert_eq!(stored["technology_research"]["finish_time"], started.time);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn research_start_charges_configured_cost_and_uses_configured_time() {
    let Some(path) = common::rewrite_fixture(100, 1, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("technology_data_template.json"),
        r#"{"1":{"time":120,"consume":{"1":{"1":2,"2":15009,"3":1}}}}"#,
    )
    .unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, Some(&data));
    drop(unauth);
    common::login(&mut auth);
    let before = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as u32;
    common::send(
        &mut auth,
        63001,
        1,
        &Cs63001 {
            tech_id: 1,
            refresh_id: 2,
        }
        .encode_to_vec(),
    );
    let reply =
        Sc63002::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(reply.result, 0);
    assert!((before + 120..=before + 125).contains(&reply.time));
    let stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(stored["inventory"]["deltas"][0]["id"], 15009);
    assert_eq!(stored["inventory"]["deltas"][0]["amount"], -1);
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
