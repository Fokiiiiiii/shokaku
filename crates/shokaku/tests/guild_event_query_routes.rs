#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs61005, Cs61023, Cs61025, Cs61027, Cs61029, Cs61031, Cs61033, Cs61035, Cs61037,
        EventPerformance, Sc61006, Sc61024, Sc61026, Sc61028, Sc61030, Sc61032, Sc61034, Sc61036,
        Sc61038,
    },
    protocol::read_frame,
};

#[test]
fn guild_event_refresh_animation_boss_and_rank_queries_follow_lua_flow() {
    let Some(path) = common::rewrite_fixture(100, 0, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut document: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    document["guild_membership"] = serde_json::json!("joined");
    document["guild_requests"] = serde_json::json!({
        "operations": {
            "chapter_id": 1,
            "capital": 19000,
            "active_event_count": 1,
            "started_at": 1000
        }
    });
    std::fs::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);

    common::send(
        &mut auth,
        61023,
        51,
        &Cs61023 { event_tid: 1001 }.encode_to_vec(),
    );
    let mission =
        Sc61024::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(mission.result, 0);
    assert_eq!(mission.event_info.unwrap().event_id, 1001);

    common::send(
        &mut auth,
        61025,
        52,
        &Cs61025 {
            perf: vec![EventPerformance {
                event_id: 1001,
                index: 2,
            }],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc61026::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );

    common::send(&mut auth, 61005, 53, &Cs61005 { r#type: 0 }.encode_to_vec());
    let operation =
        Sc61006::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(operation.result, 0);
    let operation = operation.operation.unwrap();
    assert_eq!(operation.perfs[0].index, 2);
    assert_eq!(operation.boss_event.unwrap().boss_id, 90001);

    common::send(&mut auth, 61027, 54, &Cs61027 { r#type: 0 }.encode_to_vec());
    let boss = Sc61028::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(boss.result, 0);
    assert_eq!(boss.boss_event.boss_id, 90001);

    common::send(&mut auth, 61029, 55, &Cs61029 { r#type: 0 }.encode_to_vec());
    assert!(
        Sc61030::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .list
            .is_empty()
    );

    drop((server, auth));
    let stored: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert_eq!(stored["guild_requests"]["mission_perfs"]["1001"], 2);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn guild_event_join_recommendation_and_report_rank_follow_lua_flow() {
    let Some(path) = common::rewrite_fixture(100, 0, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut document: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    document["guild_membership"] = serde_json::json!("joined");
    document["guild_requests"] = serde_json::json!({
        "operations": {
            "chapter_id": 1,
            "capital": 19000,
            "active_event_count": 1,
            "started_at": 1000
        }
    });
    std::fs::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);

    common::send(&mut auth, 61031, 61, &Cs61031 { r#type: 0 }.encode_to_vec());
    assert_eq!(
        Sc61032::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        61033,
        62,
        &Cs61033 {
            recommend_uid: 190001,
            recommend_shipid: 123,
            cmd: 0,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc61034::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(&mut auth, 61035, 63, &Cs61035 { r#type: 0 }.encode_to_vec());
    let recommendations =
        Sc61036::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(recommendations.recommends.len(), 1);
    assert_eq!(recommendations.recommends[0].ship_id, 123);
    common::send(&mut auth, 61037, 64, &Cs61037 { id: 42 }.encode_to_vec());
    assert!(
        Sc61038::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .list
            .is_empty()
    );

    drop((server, auth));
    let stored: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert_eq!(stored["guild_requests"]["joined_operation_at"], 1000);
    assert_eq!(
        stored["guild_requests"]["recommended_assault_ships"][0]["ship_id"],
        123
    );
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn guild_boss_ranks_read_the_matching_saved_operation() {
    let Some(path) = common::rewrite_fixture(100, 0, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut document: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    document["guild_membership"] = serde_json::json!("joined");
    document["guild_requests"] = serde_json::json!({
        "operations": {"chapter_id": 1, "capital": 19000, "active_event_count": 1, "started_at": 1000},
        "operation_boss_damage": {"1000": {"190001": 100, "190002": 300, "190003": 0}, "900": {"190001": 50}},
        "event_reports": [
            {"id": 42, "event_id": 90001, "event_type": 2, "operation_started_at": 900, "score": 1, "status": 0},
            {"id": 43, "event_id": 1001, "event_type": 1, "operation_started_at": 1000, "score": 1, "status": 0}
        ]
    });
    std::fs::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);
    common::send(&mut auth, 61029, 1, &Cs61029 { r#type: 0 }.encode_to_vec());
    let rank = Sc61030::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(
        rank.list
            .iter()
            .map(|r| (r.user_id, r.damage))
            .collect::<Vec<_>>(),
        [(190002, 300), (190001, 100)]
    );
    for (id, expected) in [(42, vec![(190001, 50)]), (43, vec![]), (44, vec![])] {
        common::send(&mut auth, 61037, 2, &Cs61037 { id }.encode_to_vec());
        let rank =
            Sc61038::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
        assert_eq!(
            rank.list
                .iter()
                .map(|r| (r.user_id, r.damage))
                .collect::<Vec<_>>(),
            expected
        );
    }
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}
