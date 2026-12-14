use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn island_book_award_route_persists() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let base = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, auth) = common::start(&path, &base);
    drop(auth);
    drop(server);
    let data = common::gamedata_dir();
    std::fs::write(data.join("island_illustrated_guide.json"), r#"{"7":{"type":2,"unlock_id":55,"collect_add":10,"collect_upgrade":[],"collect_star":[],"award_unlock":[]}}"#).unwrap();
    std::fs::write(
        data.join("island_collection_reward.json"),
        r#"{"1":{"type":2,"need_exp":10,"award_display":[41,100001,10]}}"#,
    )
    .unwrap();
    let (_server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21338,
        1,
        &Cs21338 { group_list: vec![] }.encode_to_vec(),
    );
    assert_eq!(
        Sc21339::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21340,
        2,
        &Cs21340 {
            r#type: 2,
            cond_id: 55,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21341::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21343,
        3,
        &Cs21343 { book_ids: vec![7] }.encode_to_vec(),
    );
    assert_eq!(
        Sc21344::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21345,
        4,
        &Cs21345 { book_ids: vec![7] }.encode_to_vec(),
    );
    let response =
        Sc21346::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(
        (response.collect_list[0].id, response.collect_list[0].base),
        (7, 10)
    );
    common::send(&mut auth, 21347, 5, &Cs21347 { lv: 1 }.encode_to_vec());
    let award =
        Sc21348::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(award.result, 0);
    assert_eq!(
        (award.drop_list[0].id, award.drop_list[0].number),
        (100001, 10)
    );
    common::send(&mut auth, 21347, 6, &Cs21347 { lv: 1 }.encode_to_vec());
    let again =
        Sc21348::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_ne!(again.result, 0);
    let state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(state_path).unwrap()).unwrap();
    assert!(state["island"]["snapshot"].is_array());
    std::fs::remove_dir_all(data).unwrap();
}
