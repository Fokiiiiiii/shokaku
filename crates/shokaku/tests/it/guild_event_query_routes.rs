use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs61005, Cs61007, Cs61023, Cs61025, Cs61027, Cs61029, Cs61031, Cs61033, Cs61035, Cs61037,
        EventPerformance, Sc61006, Sc61008, Sc61024, Sc61026, Sc61028, Sc61030, Sc61032, Sc61034,
        Sc61036, Sc61038,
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
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["guild_membership"] = serde_json::json!("joined");
    let started_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as u32;
    document["guild_requests"] = serde_json::json!({
        "operations": {
            "chapter_id": 1,
            "capital": 19000,
            "active_event_count": 1,
            "started_at": started_at
        }
    });
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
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
    let mission = mission.event_info.unwrap();
    assert_eq!(mission.event_id, 1001);
    assert_eq!(mission.complete_time, 0);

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
    assert_eq!(operation.base_events[0], mission);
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
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(stored["guild_requests"]["mission_perfs"]["1001"], 2);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn guild_event_join_recommendation_and_report_rank_follow_lua_flow() {
    let Some(path) = common::rewrite_fixture_custom(100, 0, false, |profile| {
        profile
            .resource_list
            .retain(|resource| resource.r#type != 2);
        profile.resource_list.push(shokaku::proto::Resource {
            r#type: 2,
            num: 100,
        });
    }) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["guild_membership"] = serde_json::json!("joined");
    let guild = shokaku::proto::Sc60000 {
        guild: shokaku::proto::GuildInfo {
            base: shokaku::proto::GuildBaseInfo {
                id: 42,
                ..Default::default()
            },
            member: vec![shokaku::proto::MemberInfo {
                id: 190001,
                liveness: 7,
                ..Default::default()
            }],
            ..Default::default()
        },
    };
    document["guild_info"] = serde_json::json!(guild.encode_to_vec());
    let ship_id = 77_777;
    assert!(!snapshot.owned_ship_ids().contains(&ship_id));
    let ship = shokaku::proto::Shipinfo {
        id: ship_id,
        template_id: 1001,
        level: 1,
        max_level: 125,
        ..Default::default()
    };
    document["regular_build_exchange_ships"] =
        serde_json::json!({ (ship_id.to_string()): ship.encode_to_vec() });
    let started_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as u32;
    document["guild_requests"] = serde_json::json!({
        "operations": {
            "chapter_id": 1,
            "capital": 19000,
            "active_event_count": 1,
            "started_at": started_at
        }
    });
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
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
    let mut stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(stored["guild_requests"]["joined_operation_at"], started_at);
    assert_eq!(stored["guild_requests"]["member_liveness"], 1);
    assert_eq!(stored["guild_logistics"]["operation_rank"]["total"], 1);
    stored["guild_logistics"]["liveness"] = serde_json::json!(5);
    crate::support::state::write(&state_path, serde_json::to_vec(&stored).unwrap()).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);
    common::send(&mut auth, 61005, 65, &Cs61005 { r#type: 0 }.encode_to_vec());
    let operation = Sc61006::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
        .unwrap()
        .operation
        .unwrap();
    assert_eq!((operation.is_participant, operation.join_times), (1, 1));
    assert!(operation.base_events[0].personship.is_empty());
    common::send(&mut auth, 61031, 81, &Cs61031 { r#type: 0 }.encode_to_vec());
    assert_ne!(
        Sc61032::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    use shokaku::proto::{Cs61011, Sc61012};
    common::send(&mut auth, 61011, 82, &Cs61011 { r#type: 0 }.encode_to_vec());
    let fleet =
        Sc61012::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(fleet.recommends, recommendations.recommends);

    use shokaku::proto::{Cs61003, Sc61004, ShipidPos};
    common::send(
        &mut auth,
        61003,
        80,
        &Cs61003 {
            ship_ids: vec![ShipidPos { ship_id, pos: 1 }],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc61004::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        61007,
        66,
        &Cs61007 {
            event_tid: 1001,
            ship_ids: vec![ship_id],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc61008::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(&mut auth, 61005, 67, &Cs61005 { r#type: 0 }.encode_to_vec());
    let operation = Sc61006::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
        .unwrap()
        .operation
        .unwrap();
    let dispatched = &operation.base_events[0];
    assert_eq!(dispatched.complete_time - dispatched.start_time, 3600);
    assert_eq!(dispatched.personship[0].ship_ids, [ship_id]);
    assert_eq!(dispatched.shipinevent.len(), 1);
    assert_eq!(
        (
            dispatched.shipinevent[0].user_id,
            dispatched.shipinevent[0].ship_id,
            dispatched.shipinevent[0].template_id
        ),
        (190001, ship_id, 1001),
    );
    assert_eq!(
        dispatched
            .eventnodes
            .iter()
            .map(|node| (node.position, node.status))
            .collect::<Vec<_>>(),
        [(20, 0), (50, 0), (80, 0)]
    );
    for index in 68..=69 {
        common::send(
            &mut auth,
            61023,
            index,
            &Cs61023 { event_tid: 1001 }.encode_to_vec(),
        );
        let response =
            Sc61024::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
        assert_eq!(response.event_info.as_ref(), Some(dispatched));
    }
    use shokaku::proto::{
        Bosseventfleet, Commandersinfo, Cs40001, Cs40003, Cs61013, Cs61017, Enemyinfo, Sc40002,
        Sc40004, Sc61014, Sc61018, TeamCell,
    };
    let fleet = Bosseventfleet {
        fleet_id: 1,
        ships: vec![TeamCell {
            user_id: 190001,
            ship_id,
        }],
        commanders: vec![Commandersinfo { pos: 1, id: 42 }],
    };
    common::send(
        &mut auth,
        61013,
        70,
        &Cs61013 {
            fleet: vec![fleet.clone()],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc61014::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let begin = Cs40001 {
        system: 5,
        data: 70001,
        ship_id_list: vec![ship_id],
        ..Default::default()
    };
    common::send(&mut auth, 40001, 71, &begin.encode_to_vec());
    assert_eq!(
        Sc40002::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(&mut auth, 40001, 83, &begin.encode_to_vec());
    assert_eq!(
        Sc40002::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let finish = Cs40003 {
        system: 5,
        data: 70001,
        score: Some(1),
        enemy_info: vec![Enemyinfo {
            enemy_id: 1,
            damage_taken: 12_345,
            total_hp: 100_000,
        }],
        ..Default::default()
    };
    for (index, expected) in [(72, 0), (73, 1)] {
        common::send(&mut auth, 40003, index, &finish.encode_to_vec());
        let battle =
            Sc40004::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
        assert_eq!(battle.result, expected);
        if expected == 0 {
            assert_eq!(battle.drop_info[0].id, 3000);
            assert!(battle.drop_info[0].number > 0);
        } else {
            assert!(battle.drop_info.is_empty());
        }
    }
    drop((server, auth));
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);
    common::send(&mut auth, 61005, 74, &Cs61005 { r#type: 0 }.encode_to_vec());
    let operation = Sc61006::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
        .unwrap()
        .operation
        .unwrap();
    assert_eq!(operation.fleets, [fleet]);
    assert_eq!(operation.daily_count, 1);
    assert_eq!(operation.boss_event.unwrap().damage, 12_345);
    common::send(&mut auth, 61027, 75, &Cs61027 { r#type: 0 }.encode_to_vec());
    assert_eq!(
        Sc61028::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .boss_event
            .damage,
        12_345
    );
    common::send(&mut auth, 61017, 76, &Cs61017 { index: 0 }.encode_to_vec());
    let reports = Sc61018::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
        .unwrap()
        .reports;
    assert_eq!(reports.len(), 1);
    assert_eq!((reports[0].event_id, reports[0].event_type), (90_001, 2));
    let initial_id = reports[0].id;
    assert_eq!(reports[0].status, 0);
    common::send(&mut auth, 60037, 88, &[8, 0]);
    let guild =
        shokaku::proto::Sc60000::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap();
    assert_eq!(guild.guild.member[0].liveness, 23);
    drop((server, auth));
    let mut saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(saved["guild_requests"]["member_liveness"], 11);
    saved["guild_requests"]["boss_day"] = serde_json::Value::Null;
    crate::support::state::write(&state_path, serde_json::to_vec(&saved).unwrap()).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);
    common::send(&mut auth, 40001, 84, &begin.encode_to_vec());
    assert_eq!(
        Sc40002::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let finish = Cs40003 {
        enemy_info: vec![Enemyinfo {
            enemy_id: 1,
            damage_taken: 100_000,
            total_hp: 100_000,
        }],
        ..finish
    };
    common::send(&mut auth, 40003, 85, &finish.encode_to_vec());
    assert_eq!(
        Sc40004::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        61017,
        86,
        &Cs61017 { index: initial_id }.encode_to_vec(),
    );
    let reports = Sc61018::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
        .unwrap()
        .reports;
    assert_eq!(reports.len(), 1);
    assert!(reports[0].id > initial_id);
    assert_eq!(reports[0].status, 1);
    for (id, damage) in [(initial_id, 12_345), (reports[0].id, 100_000)] {
        common::send(&mut auth, 61037, 87, &Cs61037 { id }.encode_to_vec());
        let rows = Sc61038::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .list;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].damage, damage);
    }
    drop((server, auth));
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
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["guild_membership"] = serde_json::json!("joined");
    let started_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as u32;
    document["guild_requests"] = serde_json::json!({
        "operations": {"chapter_id": 1, "capital": 19000, "active_event_count": 1, "started_at": started_at},
        "operation_boss_damage": {(started_at.to_string()): {"190001": 100, "190002": 300, "190003": 0}, "900": {"190001": 50}},
        "event_reports": [
            {"id": 42, "event_id": 90001, "event_type": 2, "operation_started_at": 900, "score": 1, "status": 0},
            {"id": 43, "event_id": 1001, "event_type": 1, "operation_started_at": started_at, "score": 1, "status": 0}
        ]
    });
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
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
