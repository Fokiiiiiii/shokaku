use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    network::router::{Clock, Ctx, FixedClock, Router, SystemClock},
    network::routes,
    network::session::Session,
    player::gamedata::GameData,
    player::state::PlayerState,
    proto::*,
    protocol::Frame,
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
fn cooperative_boss_settles_experience_rewards_and_costs_once() {
    use shokaku::inventory::ledger::{Drop, DropKind, Inventory};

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
        clock: &FixedClock(1_773_200_000),
    };
    let router = routes::router();
    let inventory = Inventory::import_packets(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap();
    let (ship, ticket, stage) = (
        *snapshot.owned_ship_ids().iter().next().unwrap(),
        2003,
        1260001,
    );
    assert!(
        state
            .write(Some(190001), |doc| {
                doc.inventory = Some(
                    inventory
                        .grant(
                            &doc.inventory.clone().unwrap_or_default(),
                            &[
                                Drop {
                                    kind: DropKind::Resource,
                                    id: 2,
                                    count: 1_000,
                                },
                                Drop {
                                    kind: DropKind::Resource,
                                    id: ticket,
                                    count: 2,
                                },
                            ],
                        )
                        .unwrap(),
                );
                Ok::<_, ()>(())
            })
            .unwrap()
            .is_ok()
    );
    let balances = || {
        state
            .read(Some(190001), |doc| {
                inventory.effective(&doc.inventory.clone().unwrap_or_default())
            })
            .unwrap()
    };
    let oil = |inv: &Inventory| inv.balance(DropKind::Resource, 2);
    let before = balances();
    let start = Cs40001 {
        system: 9,
        data: stage,
        ship_id_list: vec![ship],
        ..Default::default()
    };
    let finish = Cs40003 {
        system: 9,
        data: stage,
        score: Some(4),
        statistics: vec![Statisticsinfo {
            ship_id: ship,
            damage_cause: 1_000,
            ..Default::default()
        }],
        enemy_info: vec![Enemyinfo {
            enemy_id: 1,
            damage_taken: 40_000,
            total_hp: 100_000,
        }],
        ..Default::default()
    };
    let rejected: Sc40004 = request(&router, &ctx, 40003, finish.clone());
    assert_ne!(rejected.result, 0);
    let begin: Sc40002 = request(&router, &ctx, 40001, start.clone());
    assert_eq!(begin.result, 0);
    let started = balances();
    assert!(oil(&started) < oil(&before));
    assert_eq!(
        started.balance(DropKind::Resource, ticket) + 1,
        before.balance(DropKind::Resource, ticket)
    );
    let repeated: Sc40002 = request(&router, &ctx, 40001, start.clone());
    assert_eq!(repeated, begin);
    assert_eq!(balances(), started);
    let finish = Cs40003 {
        key: begin.key.unwrap(),
        ..finish
    };
    let settled: Sc40004 = request(&router, &ctx, 40003, finish.clone());
    assert_eq!((settled.result, settled.mvp), (0, ship));
    assert_eq!(settled.ship_exp_list[0].ship_id, ship);
    assert!(settled.ship_exp_list[0].exp > 0);
    assert!(settled.player_exp > 0);
    assert!(
        settled
            .drop_info
            .iter()
            .any(|drop| drop.id == 1 && drop.number > 0)
    );
    assert!(
        settled
            .drop_info
            .iter()
            .any(|drop| drop.id >= 2000 && drop.number == 40)
    );
    let after = balances();
    assert!(oil(&after) < oil(&started));
    for drop in settled.drop_info {
        let kind = DropKind::from_lua(drop.r#type);
        assert_eq!(
            after.balance(kind.clone(), drop.id) - started.balance(kind, drop.id),
            u64::from(drop.number)
        );
    }
    let repeated: Sc40004 = request(&router, &ctx, 40003, finish.clone());
    assert_ne!(repeated.result, 0);
    assert_eq!(balances(), after);
    let begin: Sc40002 = request(&router, &ctx, 40001, start);
    assert_eq!(begin.result, 0);
    let started = balances();
    let lost: Sc40004 = request(
        &router,
        &ctx,
        40003,
        Cs40003 {
            score: Some(1),
            key: begin.key.unwrap(),
            ..finish
        },
    );
    assert_eq!(lost.result, 0);
    assert!(lost.drop_info.is_empty());
    assert_eq!(balances(), started);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn cooperative_boss_persists_selected_commander_experience() {
    use shokaku::inventory::ledger::{Drop, DropKind, Inventory};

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
        clock: &FixedClock(1_777_000_000),
    };
    let router = routes::router();
    let inventory = Inventory::import_packets(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap();
    let commander_id = 1;
    let commander_template_id = data.commander_templates().next().unwrap().id;
    let ship = *snapshot.owned_ship_ids().iter().next().unwrap();
    let stage = 2059003;
    assert!(
        state
            .write(Some(190001), |doc| {
                doc.meowfficer = Some(shokaku::player::document::MeowfficerState {
                    commanders: std::collections::BTreeMap::from([(
                        commander_id,
                        shokaku::player::document::Meowfficer {
                            template_id: commander_template_id,
                            level: 1,
                            exp: 0,
                            ..Default::default()
                        },
                    )]),
                    ..Default::default()
                });
                doc.inventory = Some(
                    inventory
                        .grant(
                            &doc.inventory.clone().unwrap_or_default(),
                            &[
                                Drop {
                                    kind: DropKind::Resource,
                                    id: 2,
                                    count: 1_000,
                                },
                                Drop {
                                    kind: DropKind::Resource,
                                    id: 2027,
                                    count: 2,
                                },
                            ],
                        )
                        .unwrap(),
                );
                Ok::<_, ()>(())
            })
            .unwrap()
            .is_ok()
    );

    let begin: Sc40002 = request(
        &router,
        &ctx,
        40001,
        Cs40001 {
            system: 9,
            data: stage,
            ship_id_list: vec![ship],
            ..Default::default()
        },
    );
    assert_eq!(begin.result, 0);
    let finish: Sc40004 = request(
        &router,
        &ctx,
        40003,
        Cs40003 {
            system: 9,
            data: stage,
            key: begin.key.unwrap(),
            score: Some(4),
            commander_id_list: vec![commander_id],
            statistics: vec![Statisticsinfo {
                ship_id: ship,
                damage_cause: 1_000,
                ..Default::default()
            }],
            enemy_info: vec![Enemyinfo {
                enemy_id: 1,
                damage_taken: 40_000,
                total_hp: 100_000,
            }],
            ..Default::default()
        },
    );
    assert_eq!(finish.result, 0);
    assert_eq!(
        finish.commander_exp,
        vec![CommanderExp {
            commander_id,
            exp: 2,
        }]
    );
    let persisted = state
        .read(Some(190001), |doc| {
            let commander = doc.meowfficer.as_ref()?.commanders.get(&commander_id)?;
            Some((commander.level, commander.exp))
        })
        .unwrap()
        .unwrap();
    assert_ne!(persisted, (1, 0));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn cooperative_boss_rejects_snapshot_fleet_after_saved_formation_changes() {
    use shokaku::inventory::ledger::{Drop, DropKind, Inventory};

    let (Some(snapshot_path), Some(data_path)) = (
        std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE"),
        std::env::var_os("SHOKAKU_TEST_GAMEDATA"),
    ) else {
        return;
    };
    let original_path = std::path::PathBuf::from(snapshot_path);
    let original = Snapshot::load(&original_path, Region::Jp, 190001).unwrap();
    let profile = original.authenticated_profile(190001).unwrap();
    let data = GameData::load(data_path).unwrap();
    let activity_id = data
        .world_configs("activity_template")
        .find_map(|(id, row)| {
            (row["type"].as_u64() == Some(52) && row["config_id"].as_u64() == Some(15))
                .then_some(id)
        })
        .unwrap();
    let ship = *original.owned_ship_ids().iter().next().unwrap();
    let stage = 2059003;
    let mut encoded_snapshot = Vec::new();
    for frame in original.frames() {
        let payload = if frame.packet_id == 11200 {
            let mut info = Sc11200::decode(frame.payload.as_slice()).unwrap();
            info.activity_list
                .retain(|activity| activity.id != activity_id);
            info.activity_list.push(Activityinfo {
                id: activity_id,
                data1_list: vec![stage],
                group_list: vec![Groupinfo {
                    id: 1,
                    ship_list: vec![ship],
                    ..Default::default()
                }],
                ..Default::default()
            });
            info.encode_to_vec()
        } else {
            frame.payload.clone()
        };
        encoded_snapshot.extend(
            shokaku::protocol::encode_frame(frame.packet_id, frame.packet_index, &payload).unwrap(),
        );
    }
    let temp_path = std::env::temp_dir().join(format!(
        "shokaku-cooperative-fleet-{}-{}.frames",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::write(&temp_path, encoded_snapshot).unwrap();
    let snapshot = Snapshot::load(&temp_path, Region::Jp, 190001).unwrap();
    let (server, path, _, _) = common::start(&temp_path, &snapshot);
    drop(server);
    let state = PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    let ctx = Ctx {
        player_state: Some(&state),
        grant: None,
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &FixedClock(1_777_000_000),
    };
    let router = routes::router();
    let inventory = Inventory::import_packets(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap();
    let saved = Activityinfo {
        id: activity_id,
        group_list: vec![Groupinfo {
            id: 3,
            ship_list: vec![u32::MAX],
            ..Default::default()
        }],
        ..Default::default()
    };
    assert!(
        state
            .write(Some(190001), |doc| {
                doc.activity_permanent = Some(shokaku::activity::permanent::PermanentState {
                    fleets: std::collections::BTreeMap::from([(
                        activity_id,
                        saved.encode_to_vec(),
                    )]),
                    ..Default::default()
                });
                doc.inventory = Some(
                    inventory
                        .grant(
                            &doc.inventory.clone().unwrap_or_default(),
                            &[
                                Drop {
                                    kind: DropKind::Resource,
                                    id: 2,
                                    count: 1_000,
                                },
                                Drop {
                                    kind: DropKind::Resource,
                                    id: 2027,
                                    count: 2,
                                },
                            ],
                        )
                        .unwrap(),
                );
                Ok::<_, ()>(())
            })
            .unwrap()
            .is_ok()
    );
    let before = state
        .read(Some(190001), |doc| {
            inventory.effective(&doc.inventory.clone().unwrap_or_default())
        })
        .unwrap();
    let begin: Sc40002 = request(
        &router,
        &ctx,
        40001,
        Cs40001 {
            system: 9,
            data: stage,
            ship_id_list: vec![ship],
            ..Default::default()
        },
    );
    assert_eq!(begin.result, 1);
    let after = state
        .read(Some(190001), |doc| {
            inventory.effective(&doc.inventory.clone().unwrap_or_default())
        })
        .unwrap();
    assert_eq!(before, after);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_file(temp_path).unwrap();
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
    let boundary = 1_606_057_200 + 150 * 14 * 86_400;
    let clock = FixedClock(boundary - 1);
    let ctx = Ctx {
        player_state: Some(&state),
        grant: None,
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &clock,
    };
    let router = shokaku::operations::exercise_npc::router(routes::router());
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
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&path).unwrap()).unwrap();
    assert_eq!(doc["exercise_npc"]["attacks"], 2);
    assert_eq!(doc["exercise_npc"]["wins"], 1);
    let clock = FixedClock(boundary);
    let ctx = Ctx {
        clock: &clock,
        ..ctx
    };
    let begin: Sc40002 = request(
        &router,
        &ctx,
        40001,
        Cs40001 {
            data: opponent,
            system: 3,
            ..Default::default()
        },
    );
    assert_eq!(begin.result, 0);
    let rolled = exercise_status(&router, &ctx);
    assert_eq!(rolled.fight_count, (saved.fight_count + 5).min(10));
    assert_eq!(rolled.score, 0);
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
    assert_eq!(settled.player_exp, 65);
    assert_eq!(settled.ship_exp_list[0].ship_id, ship);
    assert!(settled.ship_exp_list[0].exp > 0);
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
    assert!(matches!(
        state.write(Some(190001), |doc| {
            let world = doc.world.as_mut().unwrap();
            world.map_id = 2;
            world.enter_map_id = 2;
            world.map_template = 1002001;
            world.world_items.insert(101, 2);
            Ok::<_, ()>(())
        }),
        Some(Ok(()))
    ));
    let port: Sc33402 = request(&router, &ctx, 33401, Cs33401 { map_id: 2 });
    let port = port.port.unwrap();
    assert_eq!(port.port_id, 2);
    assert!(!port.goods_list.is_empty());
    assert!(port.goods_list.iter().all(|goods| goods.id / 10_000 == 2));
    let buy = |shop_id| {
        request::<Sc33404>(
            &router,
            &ctx,
            33403,
            Cs33403 {
                shop_id,
                shop_type: 1,
                count: 1,
            },
        )
    };
    assert_ne!(buy(10101).result, 0);
    assert_eq!(buy(20101).result, 0);
    assert_ne!(buy(20102).result, 0);
    assert_eq!(
        state.read(Some(190001), |doc| doc
            .world
            .as_ref()
            .unwrap()
            .port_goods
            .clone()),
        Some([(20101, 0)].into())
    );
    std::fs::remove_file(path).unwrap();
}

#[test]
fn new_server_shop_grants_jp_rewards_and_projects_them_on_relogin() {
    let (Some(snapshot_path), Some(data_path)) = (
        std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE"),
        std::env::var_os("SHOKAKU_TEST_GAMEDATA"),
    ) else {
        return;
    };
    use serde_json::json;
    use shokaku::protocol::{encode_frame, read_frame};
    let actual = GameData::load(data_path).unwrap();
    let dir = common::gamedata_dir();
    let file = |name, value: serde_json::Value| {
        std::fs::write(dir.join(format!("{name}.json")), value.to_string()).unwrap();
    };
    let linked = actual
        .world_config("item_virtual_data_statistics", 59347)
        .unwrap();
    let goods = |id| actual.world_config("newserver_shop_template", id).unwrap();
    let act = 8010;
    let build_act = 8011;
    let equipment = 11240;
    file(
        "newserver_shop_template",
        json!({"1": goods(1), "2": goods(2), "3": goods(3)}),
    );
    file("item_virtual_data_statistics", json!({"59347": linked}));
    file(
        "equip_data_statistics",
        json!({"11240": actual.world_config("equip_data_statistics", equipment).unwrap()}),
    );
    file(
        "activity_template",
        json!({"8010":{"type":83,"config_data":[1,2,3]}, "8011":{"type":85,"config_data":[2]}}),
    );
    file(
        "ship_data_statistics",
        json!({"305051":{"name":"Nagato","nationality":3},"101":{"name":"Test","nationality":1}}),
    );
    file(
        "ship_data_template",
        json!({"305051":{"group_type":30505,"energy":150},"101":{"group_type":10,"energy":150}}),
    );
    file(
        "ship_data_group",
        json!({"30505":{"group_type":30505},"10":{"group_type":10,"description":"light"}}),
    );
    file(
        "ship_data_create_material",
        json!({
            "2":{"name":"light","use_gold":600,"use_item":20001,"number_1":1},
            "3":{"name":"heavy","use_gold":600,"use_item":20001,"number_1":1}
        }),
    );
    file("ship_level", json!({"125":{"level":125}}));
    file("intimacy_template", json!({"7":{"upper_bound":20000}}));

    let original = Snapshot::load(snapshot_path, Region::Jp, 190001).unwrap();
    let mut bytes = Vec::new();
    for frame in original.frames() {
        let payload = if frame.packet_id == 11200 {
            Sc11200 {
                activity_list: vec![
                    Activityinfo {
                        id: act,
                        stop_time: u32::MAX,
                        ..Default::default()
                    },
                    Activityinfo {
                        id: build_act,
                        stop_time: u32::MAX,
                        data1: Some(3),
                        ..Default::default()
                    },
                ],
                ..Default::default()
            }
            .encode_to_vec()
        } else if frame.packet_id == 12024 {
            Sc12024::default().encode_to_vec()
        } else {
            frame.payload.clone()
        };
        bytes.extend(encode_frame(frame.packet_id, frame.packet_index, &payload).unwrap());
    }
    let snapshot_path = dir.join("shop.frames");
    std::fs::write(&snapshot_path, bytes).unwrap();
    let snapshot = Snapshot::load(snapshot_path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let path = dir.join("player.json");
    std::fs::write(
        &path,
        json!({
            "region":"JP","account_id":190001,"commander_id":profile.commander_id,
            "exercise": shokaku::player::exercise::ExerciseData::default(),
            "guild_membership":"not_joined",
            "inventory":{"deltas":[{"kind":"Resource","id":249,"amount":10000}]}
        })
        .to_string(),
    )
    .unwrap();
    let data = GameData::load(&dir).unwrap();
    let state = PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    let clock = FixedClock(2_000_000_000);
    let ctx = Ctx {
        player_state: Some(&state),
        grant: None,
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &clock,
    };
    let router = routes::router();
    let buy = |goodsid, itemid| {
        dispatch(
            &router,
            &ctx,
            26043,
            Cs26043 {
                act_id: act,
                goodsid,
                selected: vec![ActGoodsBuy { itemid, count: 1 }],
            },
        )
    };
    for (goodsid, kind, itemid) in [(1, 4, 305051), (2, 8, 59347), (3, 3, equipment)] {
        let frames = buy(goodsid, itemid);
        let reply = Sc26044::decode(frames[0].payload.as_slice()).unwrap();
        assert_eq!(reply.result, 0, "goods {goodsid}");
        assert_eq!(
            reply.drop_list,
            vec![Dropinfo {
                r#type: kind,
                id: itemid,
                number: 1
            }]
        );
        if kind == 4 {
            assert_eq!(frames[1].packet_id, 12042);
        }
    }
    let before = crate::support::state::read(&path).unwrap();
    assert_ne!(
        Sc26044::decode(buy(1, 305051)[0].payload.as_slice())
            .unwrap()
            .result,
        0
    );
    assert_eq!(crate::support::state::read(&path).unwrap(), before);
    let rejected: Sc12003 = request(
        &router,
        &ctx,
        12002,
        Cs12002 {
            id: 3,
            count: 1,
            costtype: 1,
        },
    );
    assert_ne!(rejected.result, 0);
    assert_eq!(crate::support::state::read(&path).unwrap(), before);
    let built: Sc12003 = request(
        &router,
        &ctx,
        12002,
        Cs12002 {
            id: 2,
            count: 4,
            costtype: 1,
        },
    );
    assert_eq!(built.result, 0);
    assert_eq!(built.build_info.len(), 4);
    let after = crate::support::state::read(&path).unwrap();
    let before_doc: serde_json::Value = serde_json::from_slice(&before).unwrap();
    let after_doc: serde_json::Value = serde_json::from_slice(&after).unwrap();
    assert_eq!(before_doc["inventory"], after_doc["inventory"]);
    let rejected: Sc12003 = request(
        &router,
        &ctx,
        12002,
        Cs12002 {
            id: 2,
            count: 1,
            costtype: 1,
        },
    );
    assert_ne!(rejected.result, 0);
    assert_eq!(crate::support::state::read(&path).unwrap(), after);
    drop(state);
    let state = PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    let login = Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 1,
        payload: vec![8, 1],
    };
    let projected = state
        .read(Some(190001), |doc| {
            shokaku::login::projection::project(&snapshot, 190001, &login, doc, clock.0)
        })
        .unwrap()
        .unwrap();
    let mut bytes = projected.as_slice();
    let mut frames = Vec::new();
    while let Some(frame) = read_frame(&mut bytes).unwrap() {
        frames.push(frame);
    }
    let frame = |id| {
        frames
            .iter()
            .find(|frame| frame.packet_id == id)
            .unwrap()
            .payload
            .as_slice()
    };
    let activities = Sc11200::decode(frame(11200)).unwrap();
    assert_eq!(
        activities
            .activity_list
            .iter()
            .find(|info| info.id == build_act)
            .unwrap()
            .data1,
        Some(0)
    );
    let original_bag = Sc14001::decode(snapshot.payload(14001).unwrap()).unwrap();
    let count = |bag: &Sc14001| {
        bag.equip_list
            .iter()
            .find(|item| item.id == equipment)
            .map_or(0, |item| item.count)
    };
    assert_eq!(
        count(&Sc14001::decode(frame(14001)).unwrap()),
        count(&original_bag) + 1
    );
    assert!(
        frames
            .iter()
            .filter(|frame| matches!(frame.packet_id, 12001 | 12010))
            .any(|frame| {
                Sc12001::decode(frame.payload.as_slice()).is_ok_and(|dock| {
                    dock.shiplist.iter().any(|ship| {
                        ship.template_id == 305051 && !snapshot.owned_ship_ids().contains(&ship.id)
                    })
                })
            })
    );
    let ctx = Ctx {
        player_state: Some(&state),
        grant: None,
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &clock,
    };
    let stock: Sc26042 = request(&router, &ctx, 26041, Cs26041 { act_id: act });
    assert_eq!(
        stock.goods.iter().find(|item| item.id == 1).unwrap().count,
        0
    );
    let clock = FixedClock(
        built
            .build_info
            .iter()
            .map(|entry| entry.finish_time)
            .max()
            .unwrap(),
    );
    let ctx = Ctx {
        clock: &clock,
        ..ctx
    };
    let collected: Sc12026 = request(
        &router,
        &ctx,
        12025,
        Cs12025 {
            r#type: 1,
            pos_list: vec![1],
        },
    );
    assert_eq!(collected.result, 0);
    assert_eq!(collected.ship_list[0].template_id, 101);
    drop(state);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn repair_box_uses_each_ships_durability_and_persists_the_result() {
    let Some(snapshot_path) = common::rewrite_fixture(100, 0, false) else {
        return;
    };
    use serde_json::json;
    let dir = common::gamedata_dir();
    for (name, value) in [
        (
            "ship_data_statistics",
            json!({
                "1001":{"name":"First","nationality":1,"attrs":[2000]},
                "1002":{"name":"Second","nationality":1,"attrs":[3700]}
            }),
        ),
        (
            "ship_data_template",
            json!({"1001":{"group_type":10},"1002":{"group_type":11}}),
        ),
        (
            "ship_data_group",
            json!({"11":{"group_type":11,"handbook_type":2}}),
        ),
        (
            "ship_data_blueprint",
            json!({"11":{"strengthen_effect":[42]}}),
        ),
        (
            "ship_strengthen_blueprint",
            json!({"42":{"lv":1,"effect_attr":[["durability",300]]}}),
        ),
        (
            "world_item_data_template",
            json!({"2000009":{"usage":"usage_world_healing_value","usage_arg":[1,1000]}}),
        ),
    ] {
        std::fs::write(dir.join(format!("{name}.json")), value.to_string()).unwrap();
    }
    let data = GameData::load(&dir).unwrap();
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let first = *snapshot.owned_ship_ids().iter().next().unwrap();
    let second = snapshot.owned_ship_ids().last().unwrap() + 1;
    let ids = vec![first, second];
    let path = dir.join("player.json");
    std::fs::write(
        &path,
        json!({
            "region":"JP","account_id":190001,"commander_id":profile.commander_id,
            "exercise": shokaku::player::exercise::ExerciseData::default(),
            "guild_membership":"not_joined"
        })
        .to_string(),
    )
    .unwrap();
    {
        let state =
            PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
        assert!(matches!(
            state.write(Some(190001), |doc| {
                let mut world = shokaku::world::state::WorldProgress::default();
                world.map_id = 1;
                world.enter_map_id = 1;
                world.ship_ids.clone_from(&ids);
                world.ship_hp.extend([(first, 2000), (second, 2000)]);
                world.world_items.insert(2000009, 2);
                doc.world = Some(world);
                doc.support_shop
                    .get_or_insert_with(Default::default)
                    .ships
                    .insert(
                        second,
                        Shipinfo {
                            id: second,
                            template_id: 1002,
                            strength_list: vec![StrengthInfo { id: 1, exp: 0 }],
                            ..Default::default()
                        }
                        .encode_to_vec(),
                    );
                Ok::<_, ()>(())
            }),
            Some(Ok(()))
        ));
        let ctx = Ctx {
            player_state: Some(&state),
            grant: None,
            snapshot: Some(&snapshot),
            gamedata: Some(&data),
            clock: &FixedClock(1_900_000_000),
        };
        let router = routes::router();
        for &id in &ids {
            let used: Sc33302 = request(
                &router,
                &ctx,
                33301,
                Cs33301 {
                    id: 2000009,
                    count: 1,
                    arg: vec![id],
                },
            );
            assert_eq!(used.result, 0);
        }
        assert_eq!(
            state.read(Some(190001), |doc| doc
                .world
                .as_ref()
                .unwrap()
                .ship_hp
                .clone()),
            Some([(first, 7000), (second, 4500)].into())
        );
    }
    let state = PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    assert_eq!(
        state.read(Some(190001), |doc| doc
            .world
            .as_ref()
            .unwrap()
            .ship_hp
            .clone()),
        Some([(first, 7000), (second, 4500)].into())
    );
    drop(state);
    std::fs::remove_file(snapshot_path).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}
