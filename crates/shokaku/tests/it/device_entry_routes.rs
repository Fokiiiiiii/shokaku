use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs21202, Sc11003, Sc11200, Sc21203},
    protocol::read_frame,
};

#[test]
fn exercise_season_is_announced_in_login_activities() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let base = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state, _, auth) = common::start(&path, &base);
    drop(auth);
    drop(server);

    let data = common::gamedata_dir();
    std::fs::write(data.join("activity_template.json"), r#"{"7":{"type":7}}"#).unwrap();
    let (_server, _, mut auth) = common::launch(&path, &state, Some(&data));
    common::login(&mut auth);
    common::send(&mut auth, 11001, 3, &[8, 0]);
    let activities = loop {
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_ne!(frame.packet_id, 11002);
        if frame.packet_id == 11200 {
            break Sc11200::decode(frame.payload.as_slice()).unwrap();
        }
    };
    let mut exercises = activities.activity_list.iter().filter(|row| row.id == 7);
    let exercise = exercises.next().unwrap();
    assert!(exercises.next().is_none());
    let now = shokaku::network::router::Clock::unix_seconds(&shokaku::network::router::SystemClock);
    let start = exercise.data1.unwrap();
    assert!(start <= now && now <= exercise.stop_time);
    assert_eq!(exercise.stop_time - start, 14 * 86_400 - 1);
}

#[test]
fn initial_island_entry_lists_the_commander_as_a_player() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let base = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = Sc11003::decode(base.payload(11003).unwrap()).unwrap();
    let (_server, _, _, mut auth) = common::start(&path, &base);
    common::login(&mut auth);
    common::send(
        &mut auth,
        21202,
        3,
        &Cs21202 {
            island_id: profile.id,
            code: Some("0".into()),
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (21203, 3));
    let entry = Sc21203::decode(response.payload.as_slice()).unwrap();
    assert_eq!(entry.result, 0);
    let [player] = entry.player_list.as_slice() else {
        panic!("expected the island owner in the player list");
    };
    assert_eq!(player.id, profile.id);
    assert_eq!(player.name, profile.name);
    assert_eq!(player.level, profile.level);
}

#[test]
fn daily_s_rank_grants_rewards_records_attempt_and_completes_challenge_task() {
    use shokaku::{
        network::router::{Ctx, FixedClock},
        network::routes,
        network::session::Session,
        player::gamedata::GameData,
        player::state::PlayerState,
        proto::{Cs40003, Sc20003, Sc40004},
        protocol::Frame,
    };
    let (Some(path), Some(data)) = (
        std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE"),
        std::env::var_os("SHOKAKU_TEST_GAMEDATA"),
    ) else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state = PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
    let data = GameData::load(data).unwrap();
    let ctx = Ctx {
        player_state: Some(&state),
        grant: None,
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &FixedClock(1_795_774_223),
    };
    let router = routes::router();
    let mut session = Session::new("127.0.0.1:1".parse().unwrap());
    session.authenticated = Some(profile.commander_id);
    let finish = |score| {
        let frames = router
            .dispatch_all(
                &ctx,
                &session,
                &Frame {
                    marker: 0,
                    packet_id: 40003,
                    packet_index: 3,
                    payload: Cs40003 {
                        system: 2,
                        data: 6000,
                        score: Some(score),
                        ..Default::default()
                    }
                    .encode_to_vec(),
                },
            )
            .unwrap();
        assert_eq!(frames[0].packet_id, 40004);
        let response = Sc40004::decode(frames[0].payload.as_slice()).unwrap();
        assert_eq!(response.result, 0);
        (response, frames)
    };

    let (loss, frames) = finish(1);
    assert!(loss.drop_info.is_empty());
    assert_eq!(frames.len(), 1);
    let (win, frames) = finish(4);
    assert!(win.drop_info.iter().any(|drop| drop.id == 15008));
    let push = frames.iter().find(|push| push.packet_id == 20003).unwrap();
    let tasks = Sc20003::decode(push.payload.as_slice()).unwrap();
    assert!(
        tasks
            .info
            .iter()
            .any(|task| task.id == 7204 && task.progress == 1)
    );
    state
        .read(Some(profile.commander_id), |doc| {
            let attempts = doc.battle_packets.as_ref().unwrap();
            assert_eq!(
                attempts.quick_counts.values().copied().collect::<Vec<_>>(),
                [1]
            );
            assert!(attempts.quick_stages.contains(&6000));
            let kind = shokaku::inventory::ledger::DropKind::Item;
            let initial = shokaku::inventory::ledger::Inventory::import_packets(
                snapshot.payload(11003).unwrap(),
                snapshot.payload(15001).unwrap(),
            )
            .unwrap()
            .balance(kind.clone(), 15008);
            let received: u64 = win
                .drop_info
                .iter()
                .filter(|drop| drop.id == 15008 && drop.r#type == 2)
                .map(|drop| u64::from(drop.number))
                .sum();
            assert!(received > 0);
            let current = doc.inventory.as_ref().unwrap().current.as_ref().unwrap();
            assert_eq!(current.balance(kind, 15008), initial + received);
        })
        .unwrap();
}
