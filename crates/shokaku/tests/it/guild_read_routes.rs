use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs62024, Cs62029, Cs62100, Sc62025, Sc62030, Sc62101},
    protocol::read_frame,
};

#[test]
fn guild_capital_rank_and_public_technology_reply_in_lua_shapes() {
    let Some(path) = common::rewrite_fixture(100, 0, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["guild_membership"] = serde_json::json!("joined");
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);

    common::send(&mut auth, 62024, 81, &Cs62024 { r#type: 0 }.encode_to_vec());
    let capital =
        Sc62025::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((capital.result, capital.capital), (0, 20_000));

    common::send(&mut auth, 62029, 82, &Cs62029 { r#type: 1 }.encode_to_vec());
    let rank = Sc62030::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(
        rank.list
            .iter()
            .map(|entry| entry.period)
            .collect::<Vec<_>>(),
        [1, 2, 3]
    );
    assert!(rank.list.iter().all(|entry| entry.rankuserinfo.is_empty()));

    common::send(&mut auth, 62100, 83, &Cs62100 { r#type: 0 }.encode_to_vec());
    let technology =
        Sc62101::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(
        technology
            .technologys
            .iter()
            .map(|entry| entry.id)
            .collect::<Vec<_>>(),
        [2030, 3030, 4009, 5009, 6012]
    );
    assert!(
        technology
            .technologys
            .iter()
            .all(|entry| entry.state == 0 && entry.progress == 0)
    );

    drop((server, auth));
    let stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(stored["guild_logistics"]["capital"], 20_000);
    assert_eq!(stored["guild_logistics"]["capital_initialized"], true);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}
