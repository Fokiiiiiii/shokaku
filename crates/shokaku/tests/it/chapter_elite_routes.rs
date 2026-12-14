use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn tcp_elite_removal_returns_and_persists_fleets() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    let id = *snapshot.owned_ship_ids().iter().next().unwrap();
    let request = Cs13111 { ship_id: id }.encode_to_vec();
    common::rejection_or_silence(&mut unauth, 13111, &request);
    common::login(&mut auth);
    common::rejection_or_silence(&mut auth, 13111, &[]);
    common::send(&mut auth, 13111, 32, &request);
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (13112, 32));
    let fleets = Sc13112::decode(response.payload.as_slice())
        .unwrap()
        .fleet_list;
    assert!(
        fleets
            .iter()
            .flat_map(|fleet| fleet
                .main_team
                .iter()
                .chain(&fleet.submarine_team)
                .chain(&fleet.support_team))
            .all(|team| !team.ship_list.contains(&id))
    );
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert!(doc["chapter_elite"]["fleets"].is_array());
    std::fs::remove_file(state_path).unwrap();
}
