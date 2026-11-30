use crate::common;

use prost::Message;
use shokaku::{
    educate::lifecycle as educate_lifecycle,
    educate::plans_and_site_progress as educate_actions,
    educate::{ending_collection, home_events, plan_submission},
    login::{Region, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    operations::challenge_requests,
    player::gamedata::GameData,
    player::state::PlayerState,
    proto::{
        ChildInfo, ChildPlanCell, ChildPlanVal, ChildTime, Cs27000, Cs27002, Cs27004, Cs27006,
        Cs27008, Cs27010, Cs27012, Cs27014, Cs27016, Cs27027,
    },
};

#[test]
fn educate_actions_progress_and_persist_a_playthrough() {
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
    let gamedata = GameData::load(
        std::env::var_os("SHOKAKU_TEST_GAMEDATA")
            .expect("SHOKAKU_TEST_GAMEDATA is required for old educate config"),
    )
    .unwrap();
    let ctx = Ctx {
        grant: None,
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: Some(&gamedata),
        clock: &clock,
    };
    let commander = Commander(190001);

    assert_eq!(
        challenge_requests::educate_request(&ctx, commander, Cs27000 { r#type: 1 })
            .unwrap()
            .result,
        0
    );
    let schedule = vec![ChildPlanCell {
        day: 1,
        index: 1,
        value: vec![ChildPlanVal {
            plan_id: Some(1101),
            event_id: None,
            spec_event_id: None,
        }],
    }];
    assert_eq!(
        plan_submission::submit_plans(&ctx, commander, Cs27012 { plans: schedule },)
            .unwrap()
            .result,
        0
    );
    let executed = educate_actions::execute_plans(&ctx, commander, Cs27002 { r#type: 1 }).unwrap();
    assert_eq!(executed.result, 0);
    assert_eq!(executed.plan_results.len(), 18);
    assert_eq!(executed.plan_results[0].plan_drops.len(), 2);
    let after_plan = state
        .read(Some(commander.0), |document| {
            ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap()
        })
        .unwrap();
    assert_eq!(after_plan.plans.len(), 0);
    assert_eq!(after_plan.plan_history.len(), 1);
    assert_eq!(
        (
            after_plan.plan_history[0].plan_id,
            after_plan.plan_history[0].count
        ),
        (1101, 1)
    );
    assert_eq!(
        after_plan
            .attrs
            .iter()
            .find(|attr| attr.id == 101)
            .unwrap()
            .val,
        3
    );

    for (experience, result, expected) in [(49, 1, 49), (75, 0, 0), (125, 0, 25), (200, 0, 0)] {
        let level: u32 = if experience == 200 { 6 } else { 3 };
        state
            .write(Some(commander.0), |document| {
                let mut child = ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap();
                child.favor.lv = level;
                child.favor.exp = experience;
                document.educate = Some(child.encode_to_vec());
                Ok::<_, ()>(())
            })
            .and_then(Result::ok)
            .unwrap();
        let upgrade =
            educate_actions::upgrade_favor(&ctx, commander, Cs27006 { r#type: 0 }).unwrap();
        assert_eq!(upgrade.result, result);
        let child = challenge_requests::educate_request(&ctx, commander, Cs27000 { r#type: 1 })
            .unwrap()
            .child;
        assert_eq!(
            (child.favor.lv, child.favor.exp),
            (level + u32::from(result == 0), expected)
        );
        if result == 0 {
            assert!(
                upgrade
                    .drops
                    .iter()
                    .all(|drop| (drop.r#type, drop.id) == (2, 4))
            );
            let adjustment = upgrade.drops.iter().map(|drop| drop.number).sum::<i32>();
            let lua_cost = if level == 6 { 999_999 } else { 100 };
            assert_eq!(experience as i32 + adjustment - lua_cost, expected as i32);
        }
    }

    while state
        .read(Some(commander.0), |document| {
            let child = ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap();
            (child.cur_time.month, child.cur_time.week) < (4, 3)
        })
        .unwrap()
    {
        assert_eq!(
            educate_actions::execute_plans(&ctx, commander, Cs27002 { r#type: 1 })
                .unwrap()
                .result,
            0
        );
    }

    let inspect = || {
        challenge_requests::educate_request(&ctx, commander, Cs27000 { r#type: 1 })
            .unwrap()
            .child
    };
    let before_visit = inspect();
    let assisted = educate_actions::map_site(
        &ctx,
        commander,
        Cs27004 {
            siteid: 111,
            optionid: 1112,
        },
    )
    .unwrap();
    assert_eq!((assisted.result, assisted.branch_id), (0, 11120));
    assert_eq!(
        assisted.drops,
        [shokaku::proto::ChildDrop {
            r#type: 2,
            id: 1,
            number: 40
        }]
    );
    let after_visit = inspect();
    assert_eq!(after_visit.mood, before_visit.mood - 1);
    assert_eq!(after_visit.money, before_visit.money + 40);
    assert_eq!(after_visit.site_number, before_visit.site_number - 1);

    let stroll = educate_actions::map_site(
        &ctx,
        commander,
        Cs27004 {
            siteid: 110,
            optionid: 1103,
        },
    )
    .unwrap();
    assert_eq!(stroll.result, 0);
    let before_invalid_map = state
        .read(Some(commander.0), |document| {
            ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap()
        })
        .unwrap();
    assert_eq!(
        educate_actions::map_site(
            &ctx,
            commander,
            Cs27004 {
                siteid: 120,
                optionid: 1103,
            },
        )
        .unwrap()
        .result,
        1
    );
    let after_invalid_map = state
        .read(Some(commander.0), |document| {
            ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap()
        })
        .unwrap();
    assert_eq!(
        after_invalid_map.site_number,
        before_invalid_map.site_number
    );
    assert_eq!(
        after_invalid_map.option_records,
        before_invalid_map.option_records
    );
    while state
        .read(Some(commander.0), |document| {
            let child = ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap();
            (
                child.cur_time.month,
                child.cur_time.week,
                child.cur_time.day,
            ) < (14, 4, 7)
        })
        .unwrap()
    {
        assert_eq!(
            educate_actions::execute_plans(&ctx, commander, Cs27002 { r#type: 1 })
                .unwrap()
                .result,
            0
        );
    }
    assert_eq!(
        educate_actions::trigger_end(
            &ctx,
            commander,
            Cs27008 {
                ending_id: 11,
                qualified_id: vec![11],
            },
        )
        .unwrap()
        .result,
        0
    );

    drop(state);
    let state = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    let reloaded_ctx = Ctx {
        grant: None,
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: Some(&gamedata),
        clock: &clock,
    };
    let resumed =
        challenge_requests::educate_request(&reloaded_ctx, commander, Cs27000 { r#type: 1 })
            .unwrap();
    assert_eq!(resumed.result, 0);
    assert_eq!(
        (
            resumed.child.plan_history[0].plan_id,
            resumed.child.plan_history[0].count
        ),
        (1101, 1)
    );
    assert_eq!(
        (
            resumed.child.is_ending,
            resumed.child.cur_time.month,
            resumed.child.cur_time.week,
            resumed.child.cur_time.day
        ),
        (1, 14, 4, 7)
    );

    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn educate_special_and_home_events_follow_reference_state_rules() {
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
    let gamedata = GameData::load(
        std::env::var_os("SHOKAKU_TEST_GAMEDATA")
            .expect("SHOKAKU_TEST_GAMEDATA is required for old educate config"),
    )
    .unwrap();
    let ctx = Ctx {
        grant: None,
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: Some(&gamedata),
        clock: &clock,
    };
    let commander = Commander(190001);
    assert_eq!(
        challenge_requests::educate_request(&ctx, commander, Cs27000 { r#type: 1 })
            .unwrap()
            .result,
        0
    );
    assert!(matches!(
        state.write(Some(commander.0), |document| {
            let mut child = ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap();
            child.cur_time = ChildTime {
                month: 10,
                week: 2,
                day: 6,
            };
            for attr in child
                .attrs
                .iter_mut()
                .filter(|attr| matches!(attr.id, 201 | 202))
            {
                attr.val = 10;
            }
            document.educate = Some(child.encode_to_vec());
            Ok::<_, ()>(())
        }),
        Some(Ok(()))
    ));
    assert_eq!(
        educate_lifecycle::trigger_spec_event(
            &ctx,
            commander,
            Cs27027 {
                spec_events_id: 135
            },
        )
        .unwrap()
        .result,
        1
    );
    let plan = plan_submission::submit_plans(
        &ctx,
        commander,
        Cs27012 {
            plans: vec![ChildPlanCell {
                day: 6,
                index: 1,
                value: vec![ChildPlanVal {
                    plan_id: None,
                    event_id: None,
                    spec_event_id: Some(114),
                }],
            }],
        },
    )
    .unwrap();
    assert_eq!(plan.result, 0);
    assert_ne!(
        educate_actions::execute_plans(&ctx, commander, Cs27002 { r#type: 1 })
            .unwrap()
            .result,
        0
    );
    assert!(matches!(
        state.write(Some(commander.0), |document| {
            let mut child = ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap();
            child.cur_time.day = 7;
            document.educate = Some(child.encode_to_vec());
            Ok::<_, ()>(())
        }),
        Some(Ok(()))
    ));
    assert_eq!(
        educate_lifecycle::trigger_spec_event(
            &ctx,
            commander,
            Cs27027 {
                spec_events_id: 135
            },
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        educate_lifecycle::trigger_spec_event(
            &ctx,
            commander,
            Cs27027 {
                spec_events_id: 135
            },
        )
        .unwrap()
        .result,
        1
    );
    assert!(matches!(
        state.write(Some(commander.0), |document| {
            let mut child = ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap();
            child.home_events = vec![114];
            child.cur_time.week = 3;
            child.cur_time.day = 7;
            document.educate = Some(child.encode_to_vec());
            Ok::<_, ()>(())
        }),
        Some(Ok(()))
    ));
    let home = home_events::trigger_event(&ctx, commander, Cs27016 { eventid: 114 }).unwrap();
    assert_eq!((home.result, home.drops.len()), (0, 0));
    assert_eq!(
        home_events::trigger_event(&ctx, commander, Cs27016 { eventid: 114 })
            .unwrap()
            .result,
        1
    );
    assert_eq!(
        educate_actions::execute_plans(&ctx, commander, Cs27002 { r#type: 1 })
            .unwrap()
            .result,
        0
    );
    assert!(matches!(
        state.write(Some(commander.0), |document| {
            let child = ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap();
            assert_eq!(child.spec_events, vec![135, 114]);
            Ok::<_, ()>(())
        }),
        Some(Ok(()))
    ));
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn educate_queries_save_schedule_and_consume_home_event() {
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
    let empty = ending_collection::get_endings(&ctx, commander, Cs27010 { r#type: 0 }).unwrap();
    assert!(empty.endings.is_empty());
    assert!(empty.qualifieds.is_empty());
    assert!(empty.encode_to_vec().is_empty());
    let initial =
        challenge_requests::educate_request(&ctx, commander, Cs27000 { r#type: 1 }).unwrap();
    assert_eq!(initial.result, 0);
    assert_eq!(initial.child.target, 0);
    assert!(initial.child.tasks.is_empty());
    assert!(matches!(
        state.write(Some(commander.0), |document| {
            let mut child = ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap();
            child.target = 99;
            child.money = 42;
            child.cur_time.month = 99;
            child.site_number = 999;
            document.educate = Some(child.encode_to_vec());
            Ok::<_, ()>(())
        }),
        Some(Ok(()))
    ));
    let repaired =
        challenge_requests::educate_request(&ctx, commander, Cs27000 { r#type: 1 }).unwrap();
    assert_eq!((repaired.child.target, repaired.child.money), (0, 42));
    assert_eq!(
        (
            repaired.child.cur_time.month,
            repaired.child.cur_time.week,
            repaired.child.cur_time.day,
            repaired.child.site_number
        ),
        (2, 4, 7, 4)
    );
    assert_eq!(
        challenge_requests::educate_request(&ctx, commander, Cs27000 { r#type: 1 })
            .unwrap()
            .child
            .target,
        0
    );

    let endings = ending_collection::get_endings(&ctx, commander, Cs27010 { r#type: 0 }).unwrap();
    assert!(endings.endings.is_empty());
    assert!(endings.qualifieds.is_empty());
    let schedule = vec![ChildPlanCell {
        day: 1,
        index: 1,
        value: vec![ChildPlanVal {
            plan_id: Some(1101),
            event_id: None,
            spec_event_id: None,
        }],
    }];
    let submitted = plan_submission::submit_plans(
        &ctx,
        commander,
        Cs27012 {
            plans: schedule.clone(),
        },
    )
    .unwrap();
    assert_eq!(submitted.result, 0);
    assert_eq!(submitted.plans, schedule);
    assert_eq!(
        home_events::get_events(&ctx, commander, Cs27014 { r#type: 0 })
            .unwrap()
            .result,
        0
    );
    assert!(
        state
            .write(Some(commander.0), |document| {
                let mut child = ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap();
                child.home_events = vec![11011];
                document.educate = Some(child.encode_to_vec());
                Ok::<_, ()>(())
            })
            .is_some_and(|result| result.is_ok())
    );
    assert_eq!(
        home_events::get_events(&ctx, commander, Cs27014 { r#type: 0 })
            .unwrap()
            .events,
        vec![11011]
    );
    assert_eq!(
        home_events::trigger_event(&ctx, commander, Cs27016 { eventid: 11011 })
            .unwrap()
            .result,
        0
    );

    std::fs::remove_file(state_path).unwrap();
}
