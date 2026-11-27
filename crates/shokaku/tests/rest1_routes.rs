#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    gamedata::GameData,
    login::{Region, snapshot::Snapshot},
    player::state::PlayerState,
    proto::*,
    protocol::Frame,
    router::{Clock, Ctx, FixedClock, Router, SystemClock},
    routes,
    session::Session,
};

fn dispatch(router: &Router, ctx: &Ctx<'_>, id: u16, request: impl Message) -> Vec<Frame> {
    let mut session = Session::new("127.0.0.1:1".parse().unwrap());
    session.authenticated = Some(190001);
    router
        .dispatch_all(
            ctx,
            &session,
            &Frame {
                marker: 0,
                packet_id: id,
                packet_index: 23,
                payload: request.encode_to_vec(),
            },
        )
        .unwrap()
}

fn request<R: Message + Default>(
    router: &Router,
    ctx: &Ctx<'_>,
    id: u16,
    input: impl Message,
) -> R {
    R::decode(dispatch(router, ctx, id, input)[0].payload.as_slice()).unwrap()
}

fn exercise_status(router: &Router, ctx: &Ctx<'_>) -> Sc18002 {
    request(router, ctx, 18001, Cs18001 { r#type: 0 })
}

#[test]
fn fleet_power_matches_the_player_row_and_self_rank() {
    let (Some(snapshot_path), Some(data_path)) = (
        std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE"),
        std::env::var_os("SHOKAKU_TEST_GAMEDATA"),
    ) else {
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let (server, path, _, _) = common::start(&snapshot_path, &snapshot);
    drop(server);
    let data = GameData::load(data_path).unwrap();
    let state = PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    let ctx = Ctx {
        player_state: Some(&state),
        grant: None,
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &FixedClock(100),
    };
    let router = routes::router();
    let page: Sc18202 = request(
        &router,
        &ctx,
        18201,
        Cs18201 {
            page: 1,
            r#type: 1,
            act_id: None,
        },
    );
    let own: Sc18204 = request(
        &router,
        &ctx,
        18203,
        Cs18203 {
            r#type: 1,
            act_id: None,
        },
    );
    assert_eq!(page.list.len(), 1);
    assert_eq!(page.list[0].user_id, profile.commander_id);
    assert!(own.point > 0);
    assert_eq!((page.list[0].point, own.rank), (own.point, 1));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn exercise_npcs_refresh_and_persist_win_loss_score_and_attempts() {
    let (Some(snapshot_path), Some(data_path)) = (
        std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE"),
        std::env::var_os("SHOKAKU_TEST_GAMEDATA"),
    ) else {
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let (server, path, _, _) = common::start(&snapshot_path, &snapshot);
    drop(server);
    let data = GameData::load(data_path).unwrap();
    let state = PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    let clock = FixedClock(SystemClock.unix_seconds());
    let ctx = Ctx {
        player_state: Some(&state),
        grant: None,
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &clock,
    };
    let router = shokaku::exercise_npc::router(routes::router());
    let initial = exercise_status(&router, &ctx);
    assert_eq!(initial.target_list.len(), 4);
    assert!(initial.fight_count_reset_time > clock.0);
    assert!(
        initial.target_list.iter().all(|rival| {
            !rival.vanguard_ship_list.is_empty() && !rival.main_ship_list.is_empty()
        })
    );
    let refreshed: Sc18004 = request(&router, &ctx, 18003, Cs18003 { r#type: 0 });
    assert_eq!(refreshed.result, 0);
    let opponent = &refreshed.target_list[0];
    assert_ne!(initial.target_list[0].id, opponent.id);
    let detail: Sc18105 = request(&router, &ctx, 18104, Cs18104 { id: opponent.id });
    assert_eq!(detail.info, *opponent);

    let ship = *snapshot.owned_ship_ids().iter().next().unwrap();
    let mut opponent = opponent.id;
    let start_score = exercise_status(&router, &ctx).score;
    for (index, score) in [4, 1].into_iter().enumerate() {
        let begin: Sc40002 = request(
            &router,
            &ctx,
            40001,
            Cs40001 {
                data: opponent,
                ship_id_list: vec![ship],
                system: 3,
                ..Default::default()
            },
        );
        assert_eq!(begin.result, 0);
        let frames = dispatch(
            &router,
            &ctx,
            40003,
            Cs40003 {
                data: opponent,
                key: begin.key.unwrap(),
                score: Some(score),
                statistics: vec![Statisticsinfo {
                    ship_id: ship,
                    damage_cause: 500,
                    ..Default::default()
                }],
                system: 3,
                ..Default::default()
            },
        );
        let result = Sc40004::decode(frames[0].payload.as_slice()).unwrap();
        assert_eq!(result.result, 0);
        assert_eq!(result.drop_info[0].number, if score == 4 { 50 } else { 25 });
        assert_eq!(result.ship_exp_list[0].ship_id, ship);
        assert_eq!(frames[1].packet_id, 18005);
        let status = exercise_status(&router, &ctx);
        assert_eq!(status.fight_count, initial.fight_count - index as u32 - 1);
        assert_eq!(status.score, start_score + 25);
        assert_ne!(status.target_list[0].id, opponent);
        opponent = status.target_list[0].id;
    }

    drop(state);
    let state = PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    let ctx = Ctx {
        player_state: Some(&state),
        grant: None,
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &clock,
    };
    let saved = exercise_status(&router, &ctx);
    assert_eq!(saved.target_list[0].id, opponent);
    assert_eq!(saved.fight_count, initial.fight_count - 2);
    assert_eq!(saved.flash_target_count, 1);
    let doc: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(doc["exercise_npc"]["attacks"], 2);
    assert_eq!(doc["exercise_npc"]["wins"], 1);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn world_intro_retreat_persists_events_and_training_victory_opens_port() {
    let (Some(snapshot_path), Some(data_path)) = (
        std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE"),
        std::env::var_os("SHOKAKU_TEST_GAMEDATA"),
    ) else {
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let (server, path, _, _) = common::start(&snapshot_path, &snapshot);
    drop(server);
    let clock = FixedClock(SystemClock.unix_seconds());
    let data = GameData::load(data_path).unwrap();
    let ship = *snapshot.owned_ship_ids().iter().next().unwrap();
    {
        let state =
            PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
        let world = serde_json::from_value(serde_json::json!({
            "map_id": 200, "enter_map_id": 1, "camp": 1, "action_power": 200,
            "action_power_extra": 0, "last_recover_timestamp": clock.0,
            "exchange_count": 0, "row": 2, "column": 8, "active_fleet": 1,
            "ship_ids": [ship], "world_fleets": {"1": [ship]}
        }))
        .unwrap();
        assert!(
            state
                .write(Some(190001), |doc| {
                    doc.world = Some(world);
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );
        let ctx = Ctx {
            player_state: Some(&state),
            grant: None,
            snapshot: Some(&snapshot),
            gamedata: Some(&data),
            clock: &clock,
        };
        let retreat: Sc33104 = request(
            &routes::router(),
            &ctx,
            33103,
            Cs33103 {
                act: 14,
                group_id: 1,
                ..Default::default()
            },
        );
        assert_eq!(retreat.result, 0);
        assert_eq!(
            retreat.ai_act_list[0].move_path[0],
            Chaptercellpos { row: 2, column: 7 }
        );
        assert!(
            retreat
                .pos_list
                .iter()
                .flat_map(|cell| &cell.item_list)
                .any(|item| item.effect_list.first() == Some(&200033))
        );
    }

    let state = PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    let ctx = Ctx {
        player_state: Some(&state),
        grant: None,
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &clock,
    };
    let router = routes::router();
    let op = |act, row, column| {
        request::<Sc33104>(
            &router,
            &ctx,
            33103,
            Cs33103 {
                act,
                group_id: 1,
                act_arg_1: (act == 1).then_some(row),
                act_arg_2: (act == 1).then_some(column),
                pos_list: vec![Chaptercellpos { row, column }],
            },
        )
    };
    for id in [200033, 200034, 200036] {
        let event = op(10, 2, 7);
        assert_eq!((event.result, event.event_id), (0, id));
    }
    assert_eq!(op(1, 5, 5).result, 0);
    assert_eq!(op(10, 5, 5).event_id, 201200);
    assert_eq!(op(10, 5, 5).id.unwrap().random_id, 202);
    assert_eq!(op(1, 4, 6).result, 0);
    let begin: Sc40002 = request(
        &router,
        &ctx,
        40001,
        Cs40001 {
            system: 51,
            data: 312020,
            ship_id_list: vec![ship],
            ..Default::default()
        },
    );
    assert_eq!(begin.result, 0);
    let settled: Sc40004 = request(
        &router,
        &ctx,
        40003,
        Cs40003 {
            system: 51,
            data: 312020,
            score: Some(4),
            key: begin.key.unwrap(),
            statistics: vec![Statisticsinfo {
                ship_id: ship,
                hp_rest: 9000,
                ..Default::default()
            }],
            ..Default::default()
        },
    );
    assert_eq!(settled.result, 0);
    assert_eq!(settled.drop_info[0].number, 20);
    for id in [202010, 202011, 202012] {
        let event = op(10, 7, 2);
        assert_eq!((event.result, event.event_id), (0, id));
    }
    let status: Sc33001 = request(&router, &ctx, 33000, Cs33000 { r#type: 0 });
    let world = status.world.unwrap();
    assert_eq!(world.map_id, 1);
    assert_eq!(world.chapter_list[0].template_id, 1001001);
    assert_eq!(status.count_info.task_progress, 10);
    assert_eq!(world.item_list[0].count, 20);
    let port: Sc33402 = request(&router, &ctx, 33401, Cs33401 { map_id: 1 });
    assert_eq!(port.port.unwrap().port_id, 1);
    std::fs::remove_file(path).unwrap();
}
