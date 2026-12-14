use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs60102, Cs62007, Cs62009, Sc60103, Sc62008, Sc62010},
    protocol::read_frame,
};

#[test]
fn supply_claim_time_is_restored_in_user_info_after_relogin() {
    let Some(path) = common::rewrite_fixture_custom(100, 0, false, |_| {}) else {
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
    common::send(&mut auth, 62007, 1, &Cs62007 { r#type: 0 }.encode_to_vec());
    let purchase = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc62008::decode(purchase.payload.as_slice()).unwrap().result,
        0
    );
    read_frame(&mut auth).unwrap().unwrap();
    common::send(&mut auth, 62009, 2, &Cs62009 { r#type: 0 }.encode_to_vec());
    let claim = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc62010::decode(claim.payload.as_slice()).unwrap().result, 0);
    drop((server, auth));
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);
    common::send(&mut auth, 60102, 3, &Cs60102 { r#type: 0 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    let info = Sc60103::decode(response.payload.as_slice())
        .unwrap()
        .user_info;
    let stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert!(info.benefit_time > 0);
    assert_eq!((info.benefit_time + 32_400) % 86_400, 0);
    assert_eq!(
        u64::from(info.benefit_time),
        stored["guild_logistics"]["supply_claim_time"]
            .as_u64()
            .unwrap()
    );
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}
