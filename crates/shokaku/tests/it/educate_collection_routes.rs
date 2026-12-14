use crate::common;

use prost::Message;
use shokaku::{
    educate::ending_collection,
    educate::lifecycle as educate_lifecycle,
    educate::plans_and_site_progress as educate_actions,
    educate::{child_preferences, collection_shop},
    inventory::ledger::{Delta, DropKind, Ledger},
    login::{Region, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    operations::challenge_requests,
    player::state::PlayerState,
    proto::{
        ChildInfo, ChildPolaroid, ChildTime, Cs27000, Cs27008, Cs27010, Cs27029, Cs27047, Cs27049,
    },
};

#[test]
fn educate_refresh_and_collect_purchases_persist() {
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
        child_preferences::refresh(&ctx, commander, Cs27047 { r#type: 1 })
            .unwrap()
            .result,
        0
    );
    assert_eq!(
        child_preferences::refresh(&ctx, commander, Cs27047 { r#type: 0 })
            .unwrap()
            .result,
        1
    );
    assert_eq!(
        challenge_requests::educate_request(&ctx, commander, Cs27000 { r#type: 1 })
            .unwrap()
            .result,
        0
    );
    assert!(matches!(
        state.write(Some(commander.0), |document| {
            let mut child = ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap();
            child.new_game_plus_count = 2;
            child.polaroids.push(ChildPolaroid {
                id: 2,
                time: child.cur_time.clone(),
            });
            document.educate = Some(child.encode_to_vec());
            document.inventory = Some(Ledger {
                current: None,
                deltas: vec![Delta {
                    kind: DropKind::Resource,
                    id: 1,
                    amount: 10_000,
                }],
            });
            Ok::<_, ()>(())
        }),
        Some(Ok(()))
    ));
    for (r#type, ids) in [(1, 1), (2, 101), (3, 1)] {
        assert_eq!(
            collection_shop::buy_collect(&ctx, commander, Cs27049 { r#type, ids })
                .unwrap()
                .result,
            0
        );
    }
    assert_eq!(
        collection_shop::buy_collect(
            &ctx,
            commander,
            Cs27049 {
                r#type: 2,
                ids: 101
            }
        )
        .unwrap()
        .result,
        1
    );
    let before_restart =
        challenge_requests::educate_request(&ctx, commander, Cs27000 { r#type: 1 })
            .unwrap()
            .child;
    state
        .write(Some(commander.0), |document| {
            let mut child = ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap();
            child.cur_time = ChildTime {
                month: 5,
                week: 2,
                day: 7,
            };
            child.money = 123;
            child.attrs[0].val = 45;
            document.educate = Some(child.encode_to_vec());
            Ok::<_, ()>(())
        })
        .and_then(Result::ok)
        .unwrap();
    assert_eq!(
        child_preferences::refresh(&ctx, commander, Cs27047 { r#type: 1 })
            .unwrap()
            .result,
        0
    );
    let restarted = challenge_requests::educate_request(&ctx, commander, Cs27000 { r#type: 1 })
        .unwrap()
        .child;
    assert_eq!(
        (
            restarted.cur_time.month,
            restarted.cur_time.week,
            restarted.money
        ),
        (2, 4, 20)
    );
    assert_eq!(restarted.attrs[0].val, 0);
    assert_eq!(
        restarted.new_game_plus_count,
        before_restart.new_game_plus_count
    );
    assert_eq!(restarted.memorys, before_restart.memorys);
    assert_eq!(restarted.polaroids, before_restart.polaroids);
    let endings =
        || ending_collection::get_endings(&ctx, commander, Cs27010 { r#type: 0 }).unwrap();
    assert!(endings().endings.is_empty());
    assert_eq!(endings().qualifieds, vec![1]);
    state.read(Some(commander.0), |document| {
        let child = ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap();
        assert_eq!(child.memorys, vec![101]);
        assert_eq!(
            child
                .polaroids
                .iter()
                .map(|item| item.id)
                .collect::<Vec<_>>(),
            vec![2, 1]
        );
        assert_eq!(child.ending_buy_count, 1);
        assert_eq!(child.memory_buy_count, 1);
        assert_eq!(child.polaroid_buy_count, 1);
        assert_eq!(document.inventory.as_ref().unwrap().deltas[0].amount, 5_000);
    });

    state
        .write(Some(commander.0), |document| {
            let mut child = ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap();
            child.cur_time = ChildTime {
                month: 14,
                week: 4,
                day: 7,
            };
            child.money = 9_000;
            document.educate = Some(child.encode_to_vec());
            Ok::<_, ()>(())
        })
        .and_then(Result::ok)
        .unwrap();
    assert_eq!(
        educate_actions::trigger_end(
            &ctx,
            commander,
            Cs27008 {
                ending_id: 11,
                qualified_id: vec![10, 11]
            },
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(endings().endings, vec![11]);
    assert_eq!(endings().qualifieds, vec![1, 10, 11]);
    assert_eq!(
        educate_lifecycle::reset(&ctx, commander, Cs27029 { r#type: 1 })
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
    let ctx = Ctx {
        grant: None,
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: None,
        clock: &clock,
    };
    let fresh = challenge_requests::educate_request(&ctx, commander, Cs27000 { r#type: 1 })
        .unwrap()
        .child;
    assert_eq!(
        (fresh.is_ending, fresh.new_game_plus_count, fresh.money),
        (0, 3, 20)
    );
    assert_eq!(fresh.memorys, vec![101]);
    assert_eq!(
        fresh
            .polaroids
            .iter()
            .map(|photo| photo.id)
            .collect::<Vec<_>>(),
        vec![2, 1]
    );
    assert_eq!(
        (
            fresh.ending_buy_count,
            fresh.memory_buy_count,
            fresh.polaroid_buy_count
        ),
        (1, 1, 1)
    );
    let persisted = ending_collection::get_endings(&ctx, commander, Cs27010 { r#type: 0 }).unwrap();
    assert_eq!(persisted.endings, vec![11]);
    assert_eq!(persisted.qualifieds, vec![1, 10, 11]);
    std::fs::remove_file(state_path).unwrap();
}
