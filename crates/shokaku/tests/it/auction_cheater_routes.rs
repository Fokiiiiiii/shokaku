use crate::common;

use shokaku::{
    login::{Region, snapshot::Snapshot},
    minigame::auctiongame_packets::{self, AuctionGameState},
    minigame::playroom_extended,
    network::router::{Commander, Ctx, FixedClock},
    player::state::PlayerState,
    proto::{Cs23106, Cs23109, Cs23113, Cs23402, Cs23405},
};

#[test]
fn cheater_reconnect_and_delegate_cancel_return_ui_state_and_persist() {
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

    assert_eq!(
        playroom_extended::cheater_solo(&ctx, commander, Cs23109 { bot_num: 1 })
            .unwrap()
            .response
            .result,
        0
    );
    let reconnect =
        playroom_extended::cheater_reconnect(&ctx, commander, Cs23106 { r#type: 1 }).unwrap();
    assert_eq!(reconnect.result, 0);
    assert_eq!(reconnect.player_list[0].user_id, commander.0);

    let cancelled =
        playroom_extended::cheater_cancel_delegate(&ctx, commander, Cs23113 { r#type: 1 }).unwrap();
    assert_eq!(cancelled.response.result, 0);
    assert_eq!(cancelled.pushes[0].packet_id, 23115);
    let delegate_active = state
        .read(Some(commander.0), |document| {
            document.cheater_tavern.as_ref().unwrap().delegate_active
        })
        .unwrap();
    assert!(!delegate_active);
}

#[test]
fn auction_event_and_bid_routes_accept_valid_actions_and_save_player_progress() {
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

    let event =
        auctiongame_packets::select_event(&ctx, commander, Cs23402 { event_id: 201 }).unwrap();
    assert_eq!(event.response.result, 0);
    assert_eq!(event.response.public_event_effect.event_id, 201);
    let bid = auctiongame_packets::bid(&ctx, commander, Cs23405 { price: 1000 }).unwrap();
    assert_eq!(bid.response.result, 0);
    assert_eq!(
        state
            .read(Some(commander.0), |document| {
                document.auction_game.as_ref().unwrap().bids.clone()
            })
            .unwrap(),
        vec![1000]
    );
    assert!(
        AuctionGameState {
            selected_events: vec![201],
            bids: vec![1000],
            ..Default::default()
        }
        .valid()
    );
}
