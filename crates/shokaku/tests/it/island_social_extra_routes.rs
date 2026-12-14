use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn island_invitation_tags_and_theme_persist() {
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
        21310,
        1,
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
    read_frame(&mut auth).unwrap().unwrap();
    common::send(
        &mut auth,
        21312,
        2,
        &Cs21312 {
            friend_list: vec![123],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21313::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        1
    );
    common::send(
        &mut auth,
        21315,
        3,
        &Cs21315 {
            user_id_list: vec![id],
        }
        .encode_to_vec(),
    );
    let tags = Sc21316::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(tags.gift_list[0].value2, 6);
    let theme = PbPlacementTheme {
        id: 1,
        name: "plaza".into(),
        placed_data: Default::default(),
    };
    common::send(
        &mut auth,
        21317,
        4,
        &Cs21317 {
            theme: theme.clone(),
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21318::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    drop(auth);
    drop(unauth);
    drop(server);
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let bytes: Vec<u8> =
        serde_json::from_value(doc["island_themes"]["entries"]["1"].clone()).unwrap();
    assert_eq!(PbPlacementTheme::decode(bytes.as_slice()).unwrap(), theme);
    let (_server, _unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(
        &mut auth,
        21200,
        5,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let island =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(island.island.public_data.tree_gift_invited, vec![123]);
    common::send(&mut auth, 21319, 6, &Cs21319 { id: 1 }.encode_to_vec());
    assert_eq!(
        Sc21320::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert!(
        doc["island_themes"]["entries"]
            .as_object()
            .unwrap()
            .is_empty()
    );
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn island_peer_gift_tags_and_overview_use_configured_state() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop(auth);
    drop(unauth);
    drop(server);

    let peer_id = 190002;
    let peer_island = Sc21201 {
        island: PbIsland {
            public_data: PbIslandPublic {
                id: peer_id,
                level: 3,
                storage_level: 2,
                agora_level: 2,
                flag_list: vec![5],
                tree_gift_count: 2,
                tree_gift_timestamp: u32::MAX,
                ..Default::default()
            },
            private_data: Some(PbIslandPrivate::default()),
        },
        ..Default::default()
    };
    let peer_state_path = state_path.with_extension("peer.json");
    let mut peer_doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    std::fs::write(
        state_path.with_extension("island-inbox"),
        serde_json::to_vec(&vec![peer_id]).unwrap(),
    )
    .unwrap();
    peer_doc["account_id"] = serde_json::json!(peer_id);
    peer_doc["commander_id"] = serde_json::json!(peer_id);
    peer_doc["island"] = serde_json::json!({
        "snapshot": serde_json::to_value(peer_island.encode_to_vec()).unwrap()
    });
    crate::support::state::write(&peer_state_path, serde_json::to_vec(&peer_doc).unwrap()).unwrap();
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let cached_public = PbIslandPublic {
        level: 1,
        ..peer_island.island.public_data.clone()
    };
    doc["island_public_snapshots"] =
        serde_json::json!({peer_id.to_string(): cached_public.encode_to_vec()});
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();

    let (server, _, mut auth) = common::launch_with_peer_states(
        &path,
        &state_path,
        None,
        None,
        std::slice::from_ref(&peer_state_path),
    );
    common::login(&mut auth);
    common::send(
        &mut auth,
        21312,
        1,
        &Cs21312 {
            friend_list: vec![peer_id],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21313::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let database =
        redb::ReadOnlyDatabase::open(shokaku::player::database::path(&peer_state_path)).unwrap();
    let tables = shokaku::player::database::dump(&database).unwrap();
    drop(database);
    let queued: Vec<u32> =
        serde_json::from_value(tables["island_invites"]["pending"].clone()).unwrap();
    assert_eq!(queued, vec![190001]);
    common::send(
        &mut auth,
        21315,
        2,
        &Cs21315 {
            user_id_list: vec![peer_id, peer_id + 1],
        }
        .encode_to_vec(),
    );
    let tags = Sc21316::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(
        tags.gift_list,
        vec![Kvdata2 {
            key: peer_id,
            value1: u32::MAX,
            value2: 2,
        }]
    );

    common::send(
        &mut auth,
        21200,
        3,
        &Cs21200 { island_id: 190001 }.encode_to_vec(),
    );
    let own_island = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(own_island.packet_id, 21201);
    let notification = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(notification.packet_id, 21314);
    let notification = Sc21314::decode(notification.payload.as_slice()).unwrap();
    assert_eq!((notification.island_id, notification.cmd), (peer_id, 2));

    common::send(
        &mut auth,
        21200,
        4,
        &Cs21200 { island_id: peer_id }.encode_to_vec(),
    );
    let overview =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(overview.island.public_data, peer_island.island.public_data);
    assert!(overview.island.private_data.is_none());
    assert_eq!(overview.player_position, Default::default());

    drop(auth);
    drop(server);
    std::fs::remove_file(shokaku::player::database::path(&peer_state_path)).unwrap();
    std::fs::remove_file(state_path.with_extension("island-inbox")).unwrap();

    std::fs::remove_file(peer_state_path).unwrap();
    std::fs::remove_file(state_path).unwrap();
}
