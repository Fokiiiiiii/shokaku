use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs62002, Cs62029, Sc62003, Sc62030},
    protocol::read_frame,
};

#[test]
fn donation_rank_survives_relogin() {
    let Some(path) = common::rewrite_fixture_custom(100, 0, false, |player| {
        player.resource_list.retain(|r| r.r#type != 1);
        player.resource_list.push(shokaku::proto::Resource {
            r#type: 1,
            num: 100_000,
        });
    }) else {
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
    common::send(&mut auth, 62002, 71, &Cs62002 { id: 1 }.encode_to_vec());
    let donation =
        Sc62003::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(donation.result, 0);
    drop((server, auth));
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);
    common::send(&mut auth, 62029, 72, &Cs62029 { r#type: 1 }.encode_to_vec());
    let rank = Sc62030::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(rank.list.len(), 3);
    for row in rank.list {
        assert_eq!(row.rankuserinfo.len(), 1);
        assert_eq!(row.rankuserinfo[0].count, 1);
    }
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}
