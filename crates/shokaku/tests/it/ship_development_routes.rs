use crate::common;

use shokaku::{
    login::{Region, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    player::state::PlayerState,
    proto::Cs12020,
    ship::development as ship_development,
};

#[test]
fn ship_maintenance_uses_client_packet_shape() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state =
        PlayerState::load(&state_path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    let clock = FixedClock(3_000_000);
    let ctx = Ctx {
        grant: None,
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: None,
        clock: &clock,
    };
    let ship_id = *snapshot.owned_ship_ids().iter().next().unwrap();
    assert_eq!(
        ship_development::ship_maintenance(&ctx, Commander(190001), Cs12020 { ship_id })
            .unwrap()
            .result,
        0
    );
    std::fs::remove_file(state_path).unwrap();
}
