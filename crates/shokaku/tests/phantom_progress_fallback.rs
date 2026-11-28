#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    network::router::{Ctx, FixedClock},
    player::state::PlayerState,
    proto::{Cs12212, Sc12213, Shipinfo},
};

#[test]
fn phantom_progress_without_gamedata_uses_research_records() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let known = shokaku::ship::count::known_research_ships(snapshot.payload(63100), None);
    let id = snapshot
        .owned_ship_ids()
        .iter()
        .copied()
        .find(|id| !known.contains(id))
        .unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let state = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    let clock = FixedClock(1);
    let ctx = Ctx {
        player_state: Some(&state),
        grant: None,
        snapshot: Some(&snapshot),
        gamedata: None,
        clock: &clock,
    };
    let mut session = shokaku::network::session::Session::new("127.0.0.1:1".parse().unwrap());
    session.authenticated = Some(190001);
    let frame = shokaku::protocol::Frame {
        marker: 0,
        packet_id: 12212,
        packet_index: 1,
        payload: Cs12212 {
            ship_id_list: vec![id, id],
        }
        .encode_to_vec(),
    };
    let response = shokaku::network::routes::router()
        .dispatch(&ctx, &session, &frame)
        .unwrap();
    assert!(
        Sc12213::decode(response.payload.as_slice())
            .unwrap()
            .ship_count_list
            .is_empty()
    );
    state
        .write(Some(190001), |doc| {
            doc.technology_research =
                Some(shokaku::fleet::technology_start::TechnologyResearchState {
                    blueprint_ship: Some(
                        Shipinfo {
                            id,
                            ..Default::default()
                        }
                        .encode_to_vec(),
                    ),
                    ..Default::default()
                });
            doc.phantom_victories.insert(id, 42);
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();
    let response = shokaku::network::routes::router()
        .dispatch(&ctx, &session, &frame)
        .unwrap();
    let progress = Sc12213::decode(response.payload.as_slice())
        .unwrap()
        .ship_count_list;
    assert_eq!(
        progress,
        vec![shokaku::proto::Kvdata { key: id, value: 42 }]
    );
    drop(state);
    std::fs::remove_file(state_path).unwrap();
}
