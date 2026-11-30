use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    minigame::{auctiongame_economy, auctiongame_social, playroom_extended},
    network::router::{Commander, Ctx, FixedClock},
    player::state::PlayerState,
    proto::{Cs23027, Cs23409, Cs23413, Cs23416, Cs23418, Cs23426, Sc23400, Sc23412},
};

#[test]
fn auctiongame_social_routes_start_match_manage_emojis_and_forfeit() {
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

    let rejected = auctiongame_social::quick_match(&ctx, commander, Cs23418 { r#type: 2 }).unwrap();
    assert_eq!(rejected.response.result, auctiongame_social::RESULT_INVALID);
    assert!(rejected.pushes.is_empty());
    assert_eq!(
        auctiongame_economy::get_relief(&ctx, commander, Cs23426 { arg: 1 })
            .unwrap()
            .result,
        0
    );
    let matched = auctiongame_social::quick_match(&ctx, commander, Cs23418 { r#type: 2 }).unwrap();
    assert_eq!(matched.response.result, 0);
    assert_eq!(matched.pushes.len(), 1);
    assert_eq!(matched.pushes[0].packet_id, 23400);
    let match_push = Sc23400::decode(matched.pushes[0].payload.as_slice()).unwrap();
    assert_eq!(match_push.player_list[0].user_id, commander.0);
    assert_eq!(
        state.read(Some(commander.0), |doc| doc
            .auction_game_economy
            .as_ref()
            .unwrap()
            .currency),
        Some(495_000)
    );
    assert_eq!(
        playroom_extended::scene_load(&ctx, commander, Cs23027 { progress: 100 })
            .unwrap()
            .response
            .result,
        0
    );

    let sent = auctiongame_social::emoji(
        &ctx,
        commander,
        Cs23413 {
            expression_id: 2001,
        },
    )
    .unwrap();
    assert_eq!(sent.response.result, 0);
    assert_eq!(sent.pushes[0].packet_id, 23415);
    assert_eq!(
        auctiongame_social::emoji(
            &ctx,
            commander,
            Cs23413 {
                expression_id: 2001
            }
        )
        .unwrap()
        .response
        .result,
        auctiongame_social::RESULT_INVALID
    );
    assert_eq!(
        auctiongame_social::switch_emoji(&ctx, commander, Cs23416 { switch: 1 })
            .unwrap()
            .result,
        0
    );
    assert_eq!(
        auctiongame_social::emoji(
            &ctx,
            commander,
            Cs23413 {
                expression_id: 2001
            }
        )
        .unwrap()
        .response
        .result,
        auctiongame_social::RESULT_INVALID
    );

    let later_clock = FixedClock(3_000_005);
    let later_ctx = Ctx {
        grant: None,
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: None,
        clock: &later_clock,
    };
    assert_eq!(
        auctiongame_social::switch_emoji(&later_ctx, commander, Cs23416 { switch: 0 })
            .unwrap()
            .result,
        0
    );
    assert_eq!(
        auctiongame_social::emoji(
            &later_ctx,
            commander,
            Cs23413 {
                expression_id: 2001
            }
        )
        .unwrap()
        .response
        .result,
        0
    );
    let forfeited = auctiongame_social::forfeit(&later_ctx, commander, Cs23409 { arg: 1 }).unwrap();
    assert_eq!(forfeited.response.result, 0);
    assert_eq!(forfeited.pushes[0].packet_id, 23412);
    let notice = Sc23412::decode(forfeited.pushes[0].payload.as_slice()).unwrap();
    assert_eq!(
        (notice.round, notice.opt_type, notice.user_id),
        (1, 3, commander.0)
    );
    let repeated = auctiongame_social::forfeit(&later_ctx, commander, Cs23409 { arg: 1 }).unwrap();
    assert_eq!(repeated.response.result, auctiongame_social::RESULT_INVALID);
    assert!(repeated.pushes.is_empty());
    assert_eq!(
        state
            .read(Some(commander.0), |document| {
                let social = document.auction_game_social.as_ref().unwrap();
                (social.session_id, social.forfeited, social.emoji_switch)
            })
            .unwrap(),
        (Some(2), true, 0)
    );
}
