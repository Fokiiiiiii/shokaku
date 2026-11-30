use crate::common;

use prost::Message;
use shokaku::{
    educate::{lifecycle as educate_lifecycle, new_lifecycle as new_educate_lifecycle},
    login::{Region, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    operations::challenge_requests,
    player::state::PlayerState,
    proto::{ChildInfo, Cs27000, Cs27019, Cs27023, Cs27029},
};

#[test]
fn educate_lifecycle_requests_update_persistent_state() {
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
    assert_eq!(
        educate_lifecycle::set_target(&ctx, commander, Cs27019 { id: 1 })
            .unwrap()
            .result,
        0
    );
    let submitted =
        educate_lifecycle::submit_task(&ctx, commander, Cs27023 { id: 102, system: 3 }).unwrap();
    assert_eq!(submitted.result, 0);
    assert_eq!(submitted.awards.len(), 1);
    assert_eq!(submitted.awards[0].id, 301);
    assert_eq!(submitted.awards[0].number, 2);
    let child = state
        .read(Some(commander.0), |document| {
            ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap()
        })
        .unwrap();
    assert_eq!(child.target, 1);
    assert_eq!(
        child
            .tasks
            .iter()
            .filter(|task| (1001..=1007).contains(&task.id))
            .map(|task| (task.id, task.progress))
            .collect::<Vec<_>>(),
        (1001..=1007).map(|id| (id, 0)).collect::<Vec<_>>()
    );
    assert_eq!(
        child.items.iter().find(|item| item.id == 301).unwrap().num,
        2
    );

    assert_eq!(
        educate_lifecycle::reset(&ctx, commander, Cs27029 { r#type: 1 })
            .unwrap()
            .result,
        0
    );
    let fresh = state
        .read(Some(commander.0), |document| {
            ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap()
        })
        .unwrap();
    assert_eq!(fresh.new_game_plus_count, child.new_game_plus_count + 1);
    assert_eq!(fresh.target, 0);

    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn new_educate_lifecycle_routes_reach_endings_for_both_characters() {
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

    for (id, attrs) in [(1, [101, 102, 103, 104]), (2, [301, 302, 303, 304])] {
        assert_eq!(
            new_educate_lifecycle::request(&ctx, commander, shokaku::proto::Cs29001 { id })
                .unwrap()
                .result,
            0
        );
        assert_eq!(
            new_educate_lifecycle::set_call(
                &ctx,
                commander,
                shokaku::proto::Cs29009 {
                    id,
                    name: format!("NewEducate{id}"),
                },
            )
            .unwrap()
            .result,
            0
        );
        assert!(
            state
                .write(Some(commander.0), |document| {
                    let character = document
                        .new_educate
                        .as_mut()
                        .unwrap()
                        .characters
                        .get_mut(&id)
                        .unwrap();
                    let mut tb = shokaku::proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
                    tb.round.round = 20;
                    for attribute in &mut tb.res.attrs {
                        if attrs.contains(&attribute.key) {
                            attribute.value = 1000;
                        }
                    }
                    character.tb = tb.encode_to_vec();
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );

        let event =
            new_educate_lifecycle::main_event(&ctx, commander, shokaku::proto::Cs29011 { id })
                .unwrap();
        assert_eq!(event.result, 0);
        assert_ne!(event.first_node, 0);
        assert!(
            state
                .write(Some(commander.0), |document| {
                    let character = document
                        .new_educate
                        .as_mut()
                        .unwrap()
                        .characters
                        .get_mut(&id)
                        .unwrap();
                    let mut tb = shokaku::proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
                    tb.fsm.system_no = 6;
                    character.tb = tb.encode_to_vec();
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );
        let assessment =
            new_educate_lifecycle::assess(&ctx, commander, shokaku::proto::Cs29013 { id, rank: 4 })
                .unwrap();
        assert_eq!(assessment.result, 0);
        assert_ne!(assessment.first_node, 0);
        let rank = shokaku::player::power_rank::self_rank(
            &ctx,
            commander,
            shokaku::proto::Cs18203 {
                r#type: 13,
                act_id: Some(id),
            },
        )
        .unwrap();
        assert_eq!((rank.rank, rank.point), (1, 4000));
        let page = shokaku::player::power_rank::page(
            &ctx,
            commander,
            shokaku::proto::Cs18201 {
                r#type: 13,
                page: 1,
                act_id: Some(id),
            },
        )
        .unwrap();
        assert_eq!(page.list.len(), 1);
        assert_eq!(page.list[0].point, rank.point);
        assert!(page.list[0].name.ends_with(&format!("|NewEducate{id}")));

        let endings =
            new_educate_lifecycle::get_endings(&ctx, commander, shokaku::proto::Cs29003 { id })
                .unwrap();
        assert_eq!(endings.result, 0);
        let ending_id = *endings.endings.first().unwrap();
        assert_eq!(
            new_educate_lifecycle::select_ending(
                &ctx,
                commander,
                shokaku::proto::Cs29005 { id, ending_id },
            )
            .unwrap()
            .result,
            0
        );
        assert_eq!(
            new_educate_lifecycle::request(&ctx, commander, shokaku::proto::Cs29001 { id })
                .unwrap()
                .result,
            0
        );
    }

    std::fs::remove_file(state_path).unwrap();
}
