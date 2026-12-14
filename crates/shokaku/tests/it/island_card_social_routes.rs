use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn island_card_social_round_trip() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = snapshot.authenticated_profile(190001).unwrap().commander_id;
    let (_server, state_path, _unauth, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    common::send(
        &mut auth,
        21330,
        1,
        &Cs21330 {
            visit_word: "こんにちは".into(),
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21331::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21332,
        2,
        &Cs21332 {
            flag_list: vec![PbSetFlag { r#type: 1, flag: 1 }],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21333::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21326,
        3,
        &Cs21326 { user_id: id }.encode_to_vec(),
    );
    let card = Sc21327::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(
        (card.visit_word.as_str(), card.social_flag),
        ("こんにちは", 1)
    );
    let other = id + 1;
    common::send(
        &mut auth,
        21334,
        4,
        &Cs21334 { user_id: other }.encode_to_vec(),
    );
    assert_eq!(
        Sc21335::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21336,
        5,
        &Cs21336 {
            user_id: other,
            label_id: 1,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21337::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21326,
        6,
        &Cs21326 { user_id: other }.encode_to_vec(),
    );
    let card = Sc21327::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((card.good_num, card.good_flag, card.label_flag), (1, 1, 1));
    assert_eq!((card.label_list[0].id, card.label_list[0].num), (1, 1));
    let state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(state_path).unwrap()).unwrap();
    assert_eq!(state["island_card_social"]["word"], "こんにちは");
}
