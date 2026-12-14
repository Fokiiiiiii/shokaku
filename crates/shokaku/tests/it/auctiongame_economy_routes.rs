use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    minigame::auctiongame_economy::{self, AuctionGameEconomyState},
    network::router::{Commander, Ctx, FixedClock},
    player::state::PlayerState,
    proto::{Cs23420, Cs23422, Cs23424, Cs23426, Cs23430, Sc23423},
};

#[test]
fn auctiongame_economy_preorder_open_warning_and_daily_relief() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["auction_game_economy"] = serde_json::to_value(AuctionGameEconomyState {
        currency: 0,
        ..AuctionGameEconomyState::default()
    })
    .unwrap();
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state =
        PlayerState::load(&state_path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    let commander = Commander(profile.commander_id);
    let now = 2_980_000;
    let clock = FixedClock(now);
    let ctx = Ctx {
        grant: None,
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: None,
        clock: &clock,
    };

    assert_eq!(
        auctiongame_economy::get_relief(&ctx, commander, Cs23426 { arg: 1 })
            .unwrap()
            .result,
        0
    );
    assert_eq!(
        auctiongame_economy::get_relief(&ctx, commander, Cs23426 { arg: 1 })
            .unwrap()
            .result,
        1
    );
    let ordered = auctiongame_economy::preorder_box(&ctx, commander, Cs23420 { arg: 1 }).unwrap();
    assert_eq!(ordered.result, 0);
    assert_eq!(ordered.timestamp, (now / 86_400 + 1) * 86_400);
    assert_eq!(
        auctiongame_economy::preorder_box(&ctx, commander, Cs23420 { arg: 1 })
            .unwrap()
            .result,
        1
    );
    assert_eq!(
        auctiongame_economy::open_box(&ctx, commander, Cs23422 { arg: 1 })
            .unwrap()
            .result,
        1
    );
    assert_eq!(
        auctiongame_economy::show_match_warning(&ctx, commander, Cs23424 { arg: 1 })
            .unwrap()
            .result,
        0
    );

    let next_day = FixedClock(ordered.timestamp);
    let next_ctx = Ctx {
        clock: &next_day,
        ..ctx
    };
    assert_eq!(
        shokaku::minigame::auctiongame_status::init(&ctx, commander, Cs23430 { arg: 1 })
            .unwrap()
            .get_relief_num,
        1
    );
    assert_eq!(
        shokaku::minigame::auctiongame_status::init(&next_ctx, commander, Cs23430 { arg: 1 })
            .unwrap()
            .get_relief_num,
        0
    );
    let opened = auctiongame_economy::open_box(&next_ctx, commander, Cs23422 { arg: 1 }).unwrap();
    assert_eq!(opened.result, 0);
    assert_eq!(opened.line, auctiongame_economy::ORDERED_BOX_LINE_COUNT);
    assert_eq!(opened.item_list.len(), 1);
    let decoded = Sc23423::decode(opened.encode_to_vec().as_slice()).unwrap();
    assert_eq!(
        decoded.item_list[0].id,
        auctiongame_economy::ORDERED_BOX_ITEM_ID
    );
    assert_eq!(
        auctiongame_economy::get_relief(&next_ctx, commander, Cs23426 { arg: 1 })
            .unwrap()
            .result,
        1
    );
    let midnight = ordered.timestamp - 9 * 3600;
    let before_midnight = FixedClock(midnight - 1);
    let before_midnight_ctx = Ctx {
        clock: &before_midnight,
        ..ctx
    };
    let at_midnight = FixedClock(midnight);
    let at_midnight_ctx = Ctx {
        clock: &at_midnight,
        ..ctx
    };
    assert!(matches!(
        state.write(Some(commander.0), |document| {
            let economy = document.auction_game_economy.as_mut().unwrap();
            economy.currency = 0;
            economy.relief_count = auctiongame_economy::RELIEF_DAILY_COUNT;
            economy.relief_day = midnight / 86_400;
            Ok::<(), ()>(())
        }),
        Some(Ok(()))
    ));
    assert_eq!(
        shokaku::minigame::auctiongame_status::init(
            &before_midnight_ctx,
            commander,
            Cs23430 { arg: 1 }
        )
        .unwrap()
        .get_relief_num,
        3
    );
    assert_eq!(
        auctiongame_economy::get_relief(&before_midnight_ctx, commander, Cs23426 { arg: 1 })
            .unwrap()
            .result,
        1
    );
    assert_eq!(
        shokaku::minigame::auctiongame_status::init(
            &at_midnight_ctx,
            commander,
            Cs23430 { arg: 1 }
        )
        .unwrap()
        .get_relief_num,
        0
    );
    assert_eq!(
        auctiongame_economy::get_relief(&at_midnight_ctx, commander, Cs23426 { arg: 1 })
            .unwrap()
            .result,
        0
    );
}
