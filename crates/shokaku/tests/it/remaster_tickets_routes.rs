use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs13503, Cs13507, Sc12042, Sc13504, Sc13508},
    protocol::read_frame,
};

#[test]
fn tcp_remaster_daily_claim() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, _unauth, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    let request = Cs13503 { r#type: 0 }.encode_to_vec();
    common::send(&mut auth, 13503, 1, &request);
    let first = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(first.packet_id, 13504);
    assert_eq!(Sc13504::decode(first.payload.as_slice()).unwrap().result, 0);
    common::send(&mut auth, 13503, 2, &request);
    let second = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc13504::decode(second.payload.as_slice()).unwrap().result,
        1
    );
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert!(doc["remaster_tickets"]["count"].is_number());
    let _ = std::fs::remove_file(state_path);
}

#[test]
fn tcp_remaster_ship_reward_claims_when_instance_id_is_below_group_id() {
    let (Some(path), Some(gamedata)) = (
        std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE"),
        std::env::var_os("SHOKAKU_TEST_GAMEDATA"),
    ) else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let gamedata = std::path::PathBuf::from(gamedata);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = snapshot.owned_ship_ids().iter().copied().max().unwrap() + 1;
    assert!(id < 30706);
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["remaster_awards"] = serde_json::json!({
        "received": [],
        "clears": { "0:2100016:0": 60 }
    });
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&gamedata));
    common::login(&mut auth);
    let request = Cs13507 {
        chapter_id: 2100016,
        pos: 1,
        act_id: 0,
    }
    .encode_to_vec();
    common::send(&mut auth, 13507, 2, &request);
    let first = read_frame(&mut auth).unwrap().unwrap();
    let mut response = first;
    let ship_push = if response.packet_id == 12042 {
        let push = response;
        response = read_frame(&mut auth).unwrap().unwrap();
        Some(push)
    } else {
        None
    };
    assert_eq!(response.packet_id, 13508);
    let response = Sc13508::decode(response.payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(response.drop_list.len(), 1);
    assert_eq!(response.drop_list[0].id, 307061);
    let push = ship_push.unwrap_or_else(|| read_frame(&mut auth).unwrap().unwrap());
    assert_eq!(push.packet_id, 12042);
    let push = Sc12042::decode(push.payload.as_slice()).unwrap();
    assert_eq!(
        (push.ship_list[0].id, push.ship_list[0].template_id),
        (id, 307061)
    );
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(
        doc["remaster_awards"]["received"],
        serde_json::json!(["0:2100016:1"])
    );
    assert!(doc["ship_rows"][id.to_string()]["body"].is_array());
    drop(server);
    std::fs::remove_file(state_path).unwrap();
}
