#[allow(dead_code)]
mod common;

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
        0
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
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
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
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert!(
        doc["island_themes"]["entries"]
            .as_object()
            .unwrap()
            .is_empty()
    );
    std::fs::remove_file(state_path).unwrap();
}
