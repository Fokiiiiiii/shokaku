#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    inventory::ledger::{Drop, DropKind, Inventory, Ledger},
    login::{Region, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    player::state::PlayerState,
    proto::{Cs12008, Cs12020},
    ship::development as ship_development,
};

#[test]
fn quick_finish_and_maintenance_use_client_packet_shapes() {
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
    let inventory = Inventory::from_login(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap();
    let seeded = state.write(Some(190001), |doc| {
        doc.inventory = Some(
            inventory
                .grant(
                    &Ledger::default(),
                    &[Drop {
                        kind: DropKind::Item,
                        id: 15_003,
                        count: 1,
                    }],
                )
                .unwrap(),
        );
        doc.ship_builds.push(shokaku::ship::packets::BuildEntry {
            finish_time: 3_000_100,
            build_id: 1,
        });
        Ok::<_, ()>(())
    });
    assert!(matches!(seeded, Some(Ok(()))));
    let clock = FixedClock(3_000_000);
    let ctx = Ctx {
        grant: None,
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: None,
        clock: &clock,
    };
    let baseline_count = snapshot
        .frames()
        .find(|frame| frame.packet_id == 12024)
        .and_then(|frame| shokaku::proto::Sc12024::decode(frame.payload.as_slice()).ok())
        .map_or(0, |state| state.worklist_list.len());
    let pos = baseline_count as u32 + 1;
    let response = ship_development::quick_finish(
        &ctx,
        Commander(190001),
        Cs12008 {
            r#type: 1,
            pos_list: vec![pos],
        },
    )
    .unwrap();
    assert_eq!((response.result, response.pos_list), (0, vec![pos]));
    let ship_id = *snapshot.owned_ship_ids().iter().next().unwrap();
    assert_eq!(
        ship_development::ship_maintenance(&ctx, Commander(190001), Cs12020 { ship_id })
            .unwrap()
            .result,
        0
    );
    assert_eq!(
        state
            .read(Some(190001), |doc| doc.ship_builds[0].finish_time)
            .unwrap(),
        3_000_000
    );
    std::fs::remove_file(state_path).unwrap();
}
