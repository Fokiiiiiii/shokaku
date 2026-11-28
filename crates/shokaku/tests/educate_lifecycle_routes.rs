#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    educate::lifecycle as educate_lifecycle,
    login::{Region, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    operations::challenge_requests,
    player::state::PlayerState,
    proto::{ChildInfo, Cs27000, Cs27019, Cs27023, Cs27027, Cs27029},
};

#[test]
fn educate_lifecycle_requests_update_persistent_state() {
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
    let commander = Commander(190001);
    assert_eq!(
        challenge_requests::educate_request(&ctx, commander, Cs27000 { r#type: 1 })
            .unwrap()
            .result,
        0
    );
    assert_eq!(
        educate_lifecycle::set_target(&ctx, commander, Cs27019 { id: 1 })
            .unwrap()
            .result,
        0
    );
    let submitted =
        educate_lifecycle::submit_task(&ctx, commander, Cs27023 { id: 102, system: 3 }).unwrap();
    assert_eq!(submitted.result, 0);
    assert_eq!(submitted.awards.len(), 1);
    assert_eq!(submitted.awards[0].id, 301);
    assert_eq!(submitted.awards[0].number, 2);
    assert_eq!(
        educate_lifecycle::trigger_spec_event(
            &ctx,
            commander,
            Cs27027 {
                spec_events_id: 101
            }
        )
        .unwrap()
        .result,
        0
    );
    let child = state
        .read(Some(commander.0), |document| {
            ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap()
        })
        .unwrap();
    assert_eq!(child.target, 1);
    assert!(child.spec_events.contains(&101));
    assert_eq!(
        child.items.iter().find(|item| item.id == 301).unwrap().num,
        2
    );

    assert_eq!(
        educate_lifecycle::reset(&ctx, commander, Cs27029 { r#type: 1 })
            .unwrap()
            .result,
        0
    );
    let fresh = state
        .read(Some(commander.0), |document| {
            ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap()
        })
        .unwrap();
    assert_eq!(fresh.new_game_plus_count, child.new_game_plus_count + 1);
    assert_eq!(fresh.target, 0);

    std::fs::remove_file(state_path).unwrap();
}
