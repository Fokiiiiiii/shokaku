#[allow(dead_code)]
mod common;

use shokaku::{
    login::{Region, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    player::state::PlayerState,
    proto::{Cs23001, Cs23003, Cs23005, Cs23007, Cs23009, Cs23011, Cs23013, Cs23015},
};

#[test]
fn playroom_create_list_refresh_switch_and_join() {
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
    let commander = Commander(profile.commander_id);

    let created = shokaku::minigame::playroom::create_room(
        &ctx,
        commander,
        Cs23005 {
            r#type: 1,
            game_type: 101,
        },
    )
    .unwrap();
    assert_eq!(created.result, 0);
    assert_eq!(created.room.unwrap().id, commander.0);

    let listed =
        shokaku::minigame::playroom::room_list(&ctx, commander, Cs23001 { arg: 1 }).unwrap();
    assert_eq!(listed.room_list.len(), 1);
    assert_eq!(listed.room_list[0].game_type, 101);

    let refreshed =
        shokaku::minigame::playroom::room_info(&ctx, commander, Cs23003 { arg: 1 }).unwrap();
    assert_eq!(refreshed.result, 0);
    assert_eq!(refreshed.room.unwrap().id, commander.0);

    let switched = shokaku::minigame::playroom::create_room(
        &ctx,
        commander,
        Cs23005 {
            r#type: 2,
            game_type: 101,
        },
    )
    .unwrap();
    assert_eq!(switched.result, 0);
    assert_eq!(switched.room.unwrap().r#type, 2);

    let joined = shokaku::minigame::playroom::join_room(
        &ctx,
        commander,
        Cs23007 {
            room_id: commander.0,
        },
    )
    .unwrap();
    assert_eq!(joined.result, 0);
    assert_eq!(joined.room.unwrap().id, commander.0);

    let quick_match =
        shokaku::minigame::playroom::join_room(&ctx, commander, Cs23007 { room_id: 0 }).unwrap();
    assert_eq!(
        quick_match.result,
        shokaku::minigame::playroom::RESULT_QUICK_MATCH_FAILED
    );
}

#[test]
fn playroom_lifecycle_routes_switch_ready_kick_and_exit() {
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
    let commander = Commander(profile.commander_id);

    let created = shokaku::minigame::playroom::create_room(
        &ctx,
        commander,
        Cs23005 {
            r#type: 1,
            game_type: 101,
        },
    )
    .unwrap();
    assert_eq!(created.result, 0);
    assert_eq!(
        shokaku::minigame::playroom::switch_viewer(&ctx, commander, Cs23009 { team_id: 4 })
            .unwrap()
            .result,
        0
    );
    assert_eq!(
        shokaku::minigame::playroom::ready(&ctx, commander, Cs23015 { arg: 1 })
            .unwrap()
            .result,
        0
    );
    let room = shokaku::minigame::playroom::room_info(&ctx, commander, Cs23003 { arg: 1 })
        .unwrap()
        .room
        .unwrap();
    assert_eq!(room.team_list.len(), 4);
    assert_eq!(room.team_list[3].user_id_list, [commander.0]);
    assert_eq!(room.ready_list, [commander.0]);
    assert_eq!(
        shokaku::minigame::playroom::kick(&ctx, commander, Cs23013 { user_id: 42 })
            .unwrap()
            .result,
        shokaku::minigame::playroom::RESULT_INVALID
    );
    assert_eq!(
        shokaku::minigame::playroom::exit_room(&ctx, commander, Cs23011 { arg: 1 })
            .unwrap()
            .time,
        0
    );
    assert!(
        shokaku::minigame::playroom::room_list(&ctx, commander, Cs23001 { arg: 1 })
            .unwrap()
            .room_list
            .is_empty()
    );
}
