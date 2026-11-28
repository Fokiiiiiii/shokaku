#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    educate::packets as educate_packets,
    educate::queries as educate_queries,
    inventory::ledger::{Delta, DropKind, Ledger},
    login::{Region, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    operations::challenge_requests,
    player::state::PlayerState,
    proto::{ChildInfo, ChildPolaroid, Cs27000, Cs27010, Cs27047, Cs27049},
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
        educate_packets::refresh(&ctx, commander, Cs27047 { r#type: 1 })
            .unwrap()
            .result,
        0
    );
    assert_eq!(
        educate_packets::refresh(&ctx, commander, Cs27047 { r#type: 0 })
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
            educate_packets::buy_collect(&ctx, commander, Cs27049 { r#type, ids })
                .unwrap()
                .result,
            0
        );
    }
    assert_eq!(
        educate_packets::buy_collect(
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
    assert_eq!(
        educate_queries::get_endings(&ctx, commander, Cs27010 { r#type: 0 })
            .unwrap()
            .endings,
        vec![1]
    );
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
}
