use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs21200, FriendInfo, Kvdata, PbIslandPublic, PbPlayerPosRecord, Sc21201},
    protocol::read_frame,
};

#[test]
fn island_snapshot_is_initialized_and_restored_after_restart() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = snapshot.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    let request = Cs21200 { island_id: id }.encode_to_vec();
    common::rejection_or_silence(&mut unauth, 21200, &request);
    common::login(&mut auth);
    common::rejection_or_silence(&mut auth, 21200, &[]);
    common::send(&mut auth, 21200, 12, &request);
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (21201, 12));
    let first = Sc21201::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(first.island.public_data.id, id);
    assert_eq!(first.island.public_data.level, 1);
    assert_eq!(first.island.public_data.storage_level, 1);
    assert_eq!(first.island.public_data.agora_level, 1);
    assert_eq!(first.island.private_data.as_ref().unwrap().season.id, 5);
    assert_eq!(first.player_position.map_id, 1004);
    drop(auth);
    drop(unauth);
    drop(server);
    let (_server, _unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(&mut auth, 21200, 13, &request);
    let second = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc21201::decode(second.payload.as_slice()).unwrap(), first);
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn island_snapshot_loads_saved_peer_and_resets_old_invite_flag() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = snapshot.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, _, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    common::send(
        &mut auth,
        21200,
        1,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let mut own =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    drop((server, auth));
    own.island
        .private_data
        .as_mut()
        .unwrap()
        .daily_list
        .extend([Kvdata { key: 4, value: 1 }, Kvdata { key: 8, value: 1 }]);
    let peer_id = id + 1;
    let peer = PbIslandPublic {
        id: peer_id,
        level: 21,
        storage_level: 3,
        agora_level: 2,
        ..Default::default()
    };
    let public_only = PbIslandPublic {
        id: peer_id + 1,
        ..peer.clone()
    };
    let profile = FriendInfo {
        id: peer_id,
        name: "Neighbor".into(),
        ..Default::default()
    };
    let mut local_island = own.clone();
    local_island.island.public_data.id = peer_id;
    local_island.player_position.map_id = 1005;
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["island"]["snapshot"] = serde_json::json!(own.encode_to_vec());
    doc["island_invite_reset"] = serde_json::json!(1);
    doc["island_public_snapshots"] = serde_json::json!({
        peer_id.to_string(): peer.encode_to_vec(),
        public_only.id.to_string(): public_only.encode_to_vec()
    });
    doc["local_peers"] = serde_json::json!({peer_id.to_string(): {
        "profile": profile.encode_to_vec(),
        "island": { "snapshot": local_island.encode_to_vec() }
    }});
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    for (expected, position) in [
        (peer, local_island.player_position),
        (public_only, PbPlayerPosRecord::default()),
    ] {
        common::send(
            &mut auth,
            21200,
            2,
            &Cs21200 {
                island_id: expected.id,
            }
            .encode_to_vec(),
        );
        let reply =
            Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
        assert_eq!(reply.island.public_data, expected);
        assert_eq!(reply.player_position, position);
        assert!(reply.island.private_data.is_none());
    }
    common::send(
        &mut auth,
        21200,
        3,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let reply =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    let daily = reply.island.private_data.unwrap().daily_list;
    assert!(!daily.iter().any(|row| row.key == 4));
    assert!(daily.iter().any(|row| row.key == 8));
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
}
