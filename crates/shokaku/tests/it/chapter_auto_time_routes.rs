use crate::common;

use prost::Message;
use shokaku::{
    chapter::auto::{self, AutoOps},
    login::{Region, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    player::{gamedata::GameData, state::PlayerState},
    proto::{Cs13014, Cs13016, Cs13018, Sc13017},
    protocol::read_frame,
    world::state::WorldProgress,
};

#[test]
fn chapter_auto_time_rejects_empty_selection_and_missing_fields() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    let request = Cs13016 {
        ticket_num_1: 0,
        ticket_num_3: 0,
    }
    .encode_to_vec();
    common::rejection_or_silence(&mut unauth, 13016, &request);
    common::login(&mut auth);
    common::rejection_or_silence(&mut auth, 13016, &[8, 1]);
    common::send(&mut auth, 13016, 42, &request);
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (13017, 42));
    assert_ne!(
        Sc13017::decode(response.payload.as_slice()).unwrap().result,
        0
    );
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn world_chapter_auto_spends_reserve_first_and_caps_refunded_normal_power() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let data = GameData::load(std::path::PathBuf::from(
        std::env::var_os("SHOKAKU_TEST_GAMEDATA").unwrap(),
    ))
    .unwrap();
    let path = std::path::PathBuf::from(path);
    let commander = Commander(190001);
    let snapshot = Snapshot::load(&path, Region::Jp, commander.0).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let state = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(commander.0).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    let clock = FixedClock(1_800_000_000);
    let ctx = Ctx {
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        grant: None,
        clock: &clock,
    };
    let seed = |normal, reserve| {
        state
            .write(Some(commander.0), |doc| {
                let mut world = WorldProgress::default();
                world.action_power = normal;
                world.action_power_extra = reserve;
                doc.world = Some(world);
                doc.chapter_auto_ops = Some(AutoOps {
                    day: 0,
                    time_used: 0,
                    oil: 0,
                    battles: Vec::new(),
                    delegated_maps: Default::default(),
                });
                Ok::<_, ()>(())
            })
            .unwrap()
            .ok()
            .unwrap();
    };
    let balances = || {
        state
            .read(Some(commander.0), |doc| {
                let world = doc.world.as_ref().unwrap();
                (world.action_power, world.action_power_extra)
            })
            .unwrap()
    };
    for (normal, reserve, spent, restored) in [
        (40, 39, (40, 39), None),
        (40, 50, (10, 0), Some((90, 0))),
        (200, 100, (200, 20), Some((200, 100))),
    ] {
        seed(normal, reserve);
        let start = auto::start_world(
            &ctx,
            commander,
            Cs13018 {
                map_id_list: vec![11],
            },
        )
        .unwrap();
        assert_eq!(balances(), spent);
        if let Some(restored) = restored {
            assert_eq!(start.result, 0);
            assert_eq!(start.chapter_auto_battle_list[0].seconds, 900);
            let end = auto::end(&ctx, commander, Cs13014::default()).unwrap();
            assert_eq!((end.result, end.world_ap), (0, 80));
            assert_eq!(balances(), restored);
        } else {
            assert_eq!(start.result, 1);
            assert!(start.chapter_auto_battle_list.is_empty());
        }
    }
    std::fs::remove_file(state_path).unwrap();
}
