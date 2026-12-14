use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs21200, Cs21302, Cs21305, Cs21307, Cs21310, PbIslandItem, PbPlacementData, Sc21201,
        Sc21303, Sc21306, Sc21308, Sc21311, Sc21314,
    },
    protocol::read_frame,
};

#[test]
fn island_social_routes_save_and_restore() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = snapshot.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, unauth, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    common::send(
        &mut auth,
        21302,
        1,
        &Cs21302 {
            cmd: 1,
            user_id_list: vec![123],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21303::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21307,
        2,
        &Cs21307 {
            update_data: PbPlacementData {
                floor_data: vec![123],
                ..Default::default()
            },
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21308::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21310,
        3,
        &Cs21310 {
            island_id: 0,
            pos: 0,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21311::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    assert_eq!(
        Sc21314::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .gift_count,
        6
    );
    common::send(
        &mut auth,
        21310,
        4,
        &Cs21310 {
            island_id: id,
            pos: 1,
        }
        .encode_to_vec(),
    );
    let reward =
        Sc21311::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((reward.result, reward.drop_list[0].id), (0, 4));
    assert_eq!(
        Sc21314::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .gift_count,
        5
    );
    drop(auth);
    drop(unauth);
    drop(server);
    let (_server, _unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(
        &mut auth,
        21200,
        5,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let saved =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    let private = saved.island.private_data.unwrap();
    assert_eq!(private.white_list, vec![123]);
    assert!(
        private
            .item_list
            .iter()
            .any(|item| item.id == 4 && item.num == 1)
    );
    assert_eq!(saved.island.public_data.tree_gift_count, 5);
    assert_eq!(saved.island.public_data.placed_data.floor_data, vec![123]);
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn island_peer_gift_claim_updates_both_states_and_rejects_locked_host() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let login = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let visitor_id = login.authenticated_profile(190001).unwrap().commander_id;
    let (server, visitor_path, unauth, auth) = common::start(&path, &login);
    drop(auth);
    drop(unauth);
    drop(server);

    let host_id = 190002;
    let host_state_path = visitor_path.with_extension("host.json");
    let mut host_island = Sc21201 {
        island: shokaku::proto::PbIsland {
            public_data: shokaku::proto::PbIslandPublic {
                id: host_id,
                level: 2,
                storage_level: 2,
                agora_level: 1,
                flag_list: vec![5],
                tree_gift_count: 2,
                tree_gift_visitor: vec![0, 0],
                tree_gift_timestamp: u32::MAX,
                ..Default::default()
            },
            private_data: Some(shokaku::proto::PbIslandPrivate::default()),
        },
        ..Default::default()
    };
    let mut host_doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&visitor_path).unwrap()).unwrap();
    host_doc["account_id"] = serde_json::json!(host_id);
    host_doc["commander_id"] = serde_json::json!(host_id);
    host_doc["island"] = serde_json::json!({
        "snapshot": serde_json::to_value(host_island.encode_to_vec()).unwrap()
    });
    std::fs::write(&host_state_path, serde_json::to_vec(&host_doc).unwrap()).unwrap();

    let (server, _, mut auth) = common::launch_with_peer_states(
        &path,
        &visitor_path,
        None,
        None,
        std::slice::from_ref(&host_state_path),
    );
    common::login(&mut auth);
    let request = Cs21310 {
        island_id: host_id,
        pos: 1,
    }
    .encode_to_vec();
    let lock_path = host_state_path.with_extension("redb.lock");
    let lock = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)
        .unwrap();
    lock.try_lock().unwrap();
    common::send(&mut auth, 21310, 1, &request);
    let locked = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(locked.packet_id, 21311);
    assert_eq!(
        Sc21311::decode(locked.payload.as_slice()).unwrap().result,
        1
    );
    drop(lock);

    common::send(&mut auth, 21310, 2, &request);
    assert_eq!(
        Sc21311::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let update =
        Sc21314::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((update.island_id, update.gift_count), (host_id, 1));
    common::send(
        &mut auth,
        21200,
        3,
        &Cs21200 {
            island_id: visitor_id,
        }
        .encode_to_vec(),
    );
    let visitor =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(
        visitor
            .island
            .private_data
            .as_ref()
            .unwrap()
            .item_list
            .iter()
            .find(|item| item.id == 4)
            .unwrap()
            .num,
        1
    );

    let host_doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&host_state_path).unwrap()).unwrap();
    let host_bytes: Vec<u8> =
        serde_json::from_value(host_doc["island"]["snapshot"].clone()).unwrap();
    host_island = Sc21201::decode(host_bytes.as_slice()).unwrap();
    assert_eq!(
        host_island.island.public_data.tree_gift_visitor[0],
        visitor_id
    );
    common::send(&mut auth, 21310, 4, &request);
    assert_eq!(
        Sc21311::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        1
    );

    drop(auth);
    drop(server);
    std::fs::remove_file(host_state_path).unwrap();
    std::fs::remove_file(lock_path).unwrap();
    std::fs::remove_file(visitor_path).unwrap();
}

#[test]
fn island_agora_upgrade_route_spends_and_persists() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let base = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = base.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, unauth, mut auth) = common::start(&path, &base);
    common::login(&mut auth);
    common::send(
        &mut auth,
        21200,
        1,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let mut island =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    drop(auth);
    drop(unauth);
    drop(server);
    island
        .island
        .private_data
        .as_mut()
        .unwrap()
        .item_list
        .push(PbIslandItem { id: 2001, num: 5 });
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["island"]["snapshot"] = serde_json::to_value(island.encode_to_vec()).unwrap();
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let (_server, _unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(&mut auth, 21305, 2, &Cs21305 { r#type: 0 }.encode_to_vec());
    assert_eq!(
        Sc21306::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21200,
        3,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let saved =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(saved.island.public_data.agora_level, 2);
    assert_eq!(
        saved
            .island
            .private_data
            .unwrap()
            .item_list
            .iter()
            .find(|i| i.id == 2001)
            .unwrap()
            .num,
        0
    );
    std::fs::remove_file(state_path).unwrap();
}
