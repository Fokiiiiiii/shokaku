#[allow(dead_code)]
mod common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn island_card_chat_and_themes_round_trip() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = snapshot.authenticated_profile(190001).unwrap().commander_id;
    let (_server, state_path, _unauth, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    let theme = PbPlacementTheme {
        id: 1,
        name: "test".into(),
        placed_data: Default::default(),
    };
    common::send(&mut auth, 21317, 1, &Cs21317 { theme }.encode_to_vec());
    assert_eq!(
        Sc21318::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(&mut auth, 21321, 2, &Cs21321 { id }.encode_to_vec());
    let themes =
        Sc21322::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(themes.theme_list[0].name, "test");
    common::send(
        &mut auth,
        21328,
        3,
        &Cs21328 {
            r#type: 1,
            picture: "4001".into(),
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21329::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21326,
        4,
        &Cs21326 { user_id: id }.encode_to_vec(),
    );
    let card = Sc21327::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((card.picture.as_str(), card.lv), ("4001", 1));
    common::send(
        &mut auth,
        21323,
        5,
        &Cs21323 {
            island_id: id,
            content: "hello".into(),
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21324::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let push = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(push.packet_id, 21325);
    assert_eq!(
        Sc21325::decode(push.payload.as_slice()).unwrap().content,
        "hello"
    );
    let state: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert_eq!(state["island_card_picture"], "4001");
}
