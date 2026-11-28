#[allow(dead_code)]
mod common;

use shokaku::{
    login::{Region, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    player::state::PlayerState,
    proto::{Cs12022, Cs12034, Cs12040},
    ship::lock as ship_lock,
    ship::preference as ship_preference,
    ship::rename as ship_rename,
};

#[test]
fn routes_validate_and_persist_ship_changes() {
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
    let id = *snapshot.owned_ship_ids().iter().next().unwrap();
    assert_eq!(
        ship_lock::route(
            &ctx,
            commander,
            Cs12022 {
                ship_id_list: vec![id, u32::MAX],
                is_locked: 1
            }
        )
        .unwrap()
        .result,
        1
    );
    assert!(
        ship_lock::route(
            &ctx,
            commander,
            Cs12022 {
                ship_id_list: vec![id],
                is_locked: 2
            }
        )
        .is_none()
    );
    assert_eq!(
        ship_lock::route(
            &ctx,
            commander,
            Cs12022 {
                ship_id_list: vec![id],
                is_locked: 1
            }
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        ship_preference::route(
            &ctx,
            commander,
            Cs12040 {
                ship_id: id,
                flag: 2
            }
        )
        .unwrap()
        .result,
        1
    );
    assert_eq!(
        ship_preference::route(
            &ctx,
            commander,
            Cs12040 {
                ship_id: u32::MAX,
                flag: 0
            }
        )
        .unwrap()
        .result,
        1
    );
    assert_eq!(
        ship_preference::route(
            &ctx,
            commander,
            Cs12040 {
                ship_id: id,
                flag: 1
            }
        )
        .unwrap()
        .result,
        0
    );
    assert_eq!(
        ship_rename::route(
            &ctx,
            commander,
            Cs12034 {
                ship_id: u32::MAX,
                name: "name".into()
            }
        )
        .unwrap()
        .result,
        1
    );
    if let Some((&id, _)) = snapshot.ship_rename_info().iter().find(|(id, info)| {
        info.proposed
            && snapshot.owned_ship_ids().contains(id)
            && info.rename_time <= 3_000_000 - ship_rename::RENAME_COOLDOWN
    }) {
        assert_eq!(
            ship_rename::route(
                &ctx,
                commander,
                Cs12034 {
                    ship_id: id,
                    name: "name".into()
                }
            )
            .unwrap()
            .result,
            0
        );
        assert_eq!(
            ship_rename::route(
                &ctx,
                commander,
                Cs12034 {
                    ship_id: id,
                    name: "name".into()
                }
            )
            .unwrap()
            .result,
            4
        );
    }
    std::fs::remove_file(state_path).unwrap();
}
