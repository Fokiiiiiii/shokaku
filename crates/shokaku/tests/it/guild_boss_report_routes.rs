use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Bosseventfleet, Cs61013, Cs61015, Cs61017, Cs61019, Sc61014, Sc61016, Sc61018, Sc61020,
        TeamCell,
    },
    protocol::read_frame,
};

#[test]
fn guild_boss_fleets_reports_and_claims_follow_lua_packet_flow() {
    let Some(path) = common::rewrite_fixture(100, 0, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["guild_membership"] = serde_json::json!("joined");
    document["guild_requests"] = serde_json::json!({
        "event_reports": [{
            "id": 17,
            "event_id": 90001,
            "event_type": 2,
            "score": 0,
            "status": 1,
            "nodes": [],
            "drops": [{ "kind": 2, "id": 59008, "count": 3 }]
        }]
    });
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);
    let ship_id = *snapshot.owned_ship_ids().iter().next().unwrap();

    common::send(
        &mut auth,
        61013,
        41,
        &Cs61013 {
            fleet: vec![Bosseventfleet {
                fleet_id: 1,
                ships: vec![TeamCell {
                    user_id: 190001,
                    ship_id,
                }],
                commanders: Vec::new(),
            }],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc61014::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );

    common::send(&mut auth, 61015, 42, &Cs61015 { r#type: 0 }.encode_to_vec());
    assert_eq!(
        Sc61016::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );

    common::send(&mut auth, 61017, 43, &Cs61017 { index: 0 }.encode_to_vec());
    let reports =
        Sc61018::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(reports.reports.len(), 1);
    assert_eq!(reports.reports[0].id, 17);

    common::send(
        &mut auth,
        61019,
        44,
        &Cs61019 { ids: vec![17] }.encode_to_vec(),
    );
    let claim =
        Sc61020::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(claim.result, 0);
    assert_eq!(claim.drop_list[0].r#type, 2);
    assert_eq!(claim.drop_list[0].id, 59008);
    assert_eq!(claim.drop_list[0].number, 3);

    drop((server, auth));
    let stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(
        stored["guild_requests"]["boss_fleets"]["1"]["ships"][0]["ship_id"],
        ship_id
    );
    assert_eq!(stored["guild_requests"]["event_reports"][0]["status"], 2);
    assert_eq!(stored["inventory"]["deltas"][0]["amount"], 3);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}
