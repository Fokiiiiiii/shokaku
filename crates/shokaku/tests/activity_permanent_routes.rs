#[allow(dead_code)]
mod common;

use shokaku::{
    activity::permanent as activity_permanent,
    login::{Region, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    player::state::PlayerState,
    proto::Cs11202,
};

#[test]
fn packet_11202_vote_is_persisted() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let state = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    let clock = FixedClock(3_000_000);
    let ctx = Ctx {
        grant: None,
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: None,
        clock: &clock,
    };
    let reply = activity_permanent::operation(
        &ctx,
        Commander(190001),
        Cs11202 {
            activity_id: 50001,
            cmd: 1,
            arg1: Some(100),
            arg2: Some(200),
            arg3: Some(3),
            arg_list: Vec::new(),
            arg_list2: Vec::new(),
            kvargs1: Vec::new(),
        },
    )
    .unwrap();
    assert_eq!(reply.result, 0);
    assert_eq!(
        state.read(Some(190001), |doc| {
            doc.activity_permanent.as_ref().unwrap().votes[&50001][&200]
        }),
        Some(3)
    );
}
