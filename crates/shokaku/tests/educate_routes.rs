#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    educate::actions as educate_actions,
    educate::queries as educate_queries,
    login::{Region, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    operations::challenge_requests,
    player::state::PlayerState,
    proto::{
        ChildInfo, ChildPlanCell, ChildPlanVal, ChildTime, Cs27000, Cs27002, Cs27004, Cs27006,
        Cs27008, Cs27010, Cs27012, Cs27014, Cs27016,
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
    let executed = educate_actions::execute_plans(&ctx, commander, Cs27002 { r#type: 1 }).unwrap();
    assert_eq!(executed.result, 0);
    assert_eq!(executed.plan_results.len(), 6);

    assert_eq!(
        educate_actions::map_site(
            &ctx,
            commander,
            Cs27004 {
                siteid: 1,
                optionid: 1103,
            },
        )
        .unwrap()
        .result,
        0
    );
    for _ in 0..2 {
        assert_eq!(
            educate_actions::execute_plans(&ctx, commander, Cs27002 { r#type: 1 },)
                .unwrap()
                .result,
            0
        );
    }
    assert_eq!(
        educate_actions::upgrade_favor(&ctx, commander, Cs27006 { r#type: 0 },)
            .unwrap()
            .result,
        0
    );

    assert!(
        state
            .write(Some(commander.0), |document| {
                let mut child = ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap();
                child.cur_time = ChildTime {
                    month: 14,
                    week: 4,
                    day: 7,
                };
                document.educate = Some(child.encode_to_vec());
                Ok::<_, ()>(())
            })
            .is_some_and(|result| result.is_ok())
    );
    assert_eq!(
        educate_actions::trigger_end(
            &ctx,
            commander,
            Cs27008 {
                ending_id: 1,
                qualified_id: vec![1],
            },
        )
        .unwrap()
        .result,
        0
    );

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
    let empty = educate_queries::get_endings(&ctx, commander, Cs27010 { r#type: 0 }).unwrap();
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
            document.educate = Some(child.encode_to_vec());
            Ok::<_, ()>(())
        }),
        Some(Ok(()))
    ));
    let repaired =
        challenge_requests::educate_request(&ctx, commander, Cs27000 { r#type: 1 }).unwrap();
    assert_eq!((repaired.child.target, repaired.child.money), (0, 42));
    assert_eq!(
        challenge_requests::educate_request(&ctx, commander, Cs27000 { r#type: 1 })
            .unwrap()
            .child
            .target,
        0
    );

    let endings = educate_queries::get_endings(&ctx, commander, Cs27010 { r#type: 0 }).unwrap();
    assert!(endings.endings.is_empty());
    assert!(endings.qualifieds.contains(&11));
    let schedule = vec![ChildPlanCell {
        day: 1,
        index: 1,
        value: vec![ChildPlanVal {
            plan_id: Some(1101),
            event_id: None,
            spec_event_id: None,
        }],
    }];
    let submitted = educate_queries::submit_plans(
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
        educate_queries::get_events(&ctx, commander, Cs27014 { r#type: 0 })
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
        educate_queries::get_events(&ctx, commander, Cs27014 { r#type: 0 })
            .unwrap()
            .events,
        vec![11011]
    );
    assert_eq!(
        educate_queries::trigger_event(&ctx, commander, Cs27016 { eventid: 11011 })
            .unwrap()
            .result,
        0
    );

    std::fs::remove_file(state_path).unwrap();
}
