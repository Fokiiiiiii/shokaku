use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs63001, Cs63003, Cs63005, Cs63007, Cs63009, Cs63013, Cs63015, Sc63002, Sc63004, Sc63006,
        Sc63008, Sc63010, Sc63014, Sc63016,
    },
    protocol::read_frame,
};

fn research_login(auth: &mut std::net::TcpStream) -> shokaku::proto::Sc63000 {
    common::send(auth, 11001, 90, &[8, 1]);
    let mut research = None;
    loop {
        let frame = read_frame(auth).unwrap().unwrap();
        match frame.packet_id {
            63000 => {
                research = Some(shokaku::proto::Sc63000::decode(frame.payload.as_slice()).unwrap())
            }
            11002 => return research.unwrap(),
            _ => {}
        }
    }
}

fn route<R: Message + Default>(auth: &mut std::net::TcpStream, id: u16, body: impl Message) -> R {
    common::send(auth, id, 40, &body.encode_to_vec());
    let frame = read_frame(auth).unwrap().unwrap();
    assert_eq!(frame.packet_id, id + 1);
    R::decode(frame.payload.as_slice()).unwrap()
}

#[test]
fn development_and_item_unlock_share_roster_without_blocking_other_development() {
    use shokaku::proto::*;
    let Some(path) = common::rewrite_fixture(100, 5, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let (data, _) = common::grant_fixture(&[10, 11, 12]);
    for (name, contents) in [
        (
            "ship_data_blueprint",
            r#"{"10":{"strengthen_effect":[110],"strengthen_item":15009},"11":{"strengthen_effect":[111],"strengthen_item":15009,"gain_item_id":[15009],"price":1,"is_pursuing":1},"12":{"blueprint_version":1,"unlock_task":[[99901,0]]}}"#,
        ),
        (
            "ship_strengthen_blueprint",
            r#"{"110":{"lv":1,"need_lv":1,"need_exp":1,"effect_breakout":12013},"111":{"lv":1,"need_exp":1}}"#,
        ),
        (
            "ship_data_template",
            r#"{"12010":{"group_type":10,"energy":150,"max_level":70},"12011":{"group_type":11,"energy":150},"12012":{"group_type":12,"energy":150},"12013":{"group_type":10,"energy":150,"max_level":80,"buff_list":[17]}}"#,
        ),
        (
            "ship_data_group",
            r#"{"10":{"group_type":10,"handbook_type":2},"11":{"group_type":11,"handbook_type":2},"12":{"group_type":12,"handbook_type":2}}"#,
        ),
        (
            "item_data_statistics",
            r#"{"15009":{"name":"Blueprint","usage_arg":[1]}}"#,
        ),
        (
            "gameset",
            r#"{"blueprint_pursue_discount_ssr":{"key_value":0,"description":[[1,0]]},"technology_catchup_itemid":{"key_value":0,"description":[[15009,10000]]}}"#,
        ),
        (
            "task_data_template",
            r#"{"99901":{"target_num":10000,"sub_type":0,"award_display":[[2,15009,1]]}}"#,
        ),
    ] {
        std::fs::write(data.join(format!("{name}.json")), contents).unwrap();
    }
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["technology_research"] = serde_json::json!({
        "tech_id": 0, "refresh_id": 0, "finish_time": 0,
        "queue": [{"id": 1, "finish_time": u32::MAX}]
    });
    doc["tasks"]["entries"]["99901"] =
        serde_json::json!({"progress":0,"accept_time":1,"submit_time":0});
    crate::support::state::write(&state_path, doc.to_string()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    let started: Sc63201 = route(&mut auth, 63200, Cs63200 { blueprint_id: 10 });
    assert_eq!(started.result, 0);
    let developed: Sc63203 = route(&mut auth, 63202, Cs63202 { blueprint_id: 10 });
    assert_eq!(developed.result, 0);
    let developed = developed.ship.unwrap().id;
    let upgraded: Sc63205 = route(
        &mut auth,
        63204,
        Cs63204 {
            ship_id: developed,
            count: 1,
        },
    );
    assert_eq!(upgraded.result, 0);
    let unlocked: Sc63215 = route(
        &mut auth,
        63214,
        Cs63214 {
            group: 11,
            itemid: 15009,
        },
    );
    assert_eq!(unlocked.result, 0);
    let unlocked = unlocked.ship.unwrap().id;
    assert_ne!(developed, unlocked);
    let pursued: Sc63213 = route(
        &mut auth,
        63212,
        Cs63212 {
            ship_id: unlocked,
            count: 1,
        },
    );
    assert_eq!(pursued.result, 0);
    drop((server, auth));
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["technology_research"]["blueprint_cold_time"] = 0.into();
    crate::support::state::write(&state_path, doc.to_string()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    let started: Sc63201 = route(&mut auth, 63200, Cs63200 { blueprint_id: 12 });
    assert_eq!(started.result, 0);
    drop((server, auth));
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["technology_research"]["blueprint_started_at"] = (started.time - 60).into();
    crate::support::state::write(&state_path, doc.to_string()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    let accelerated: Sc63211 = route(
        &mut auth,
        63210,
        Cs63210 {
            blueprintid: 12,
            itemid: 15009,
            number: 1,
            task_id: 99901,
        },
    );
    assert_eq!(accelerated.result, 0);
    let progress = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(progress.packet_id, 20002);
    assert_eq!(
        Sc20002::decode(progress.payload.as_slice()).unwrap().info[0].progress,
        10000
    );
    let tasks: Sc20006 = route(
        &mut auth,
        20005,
        Cs20005 {
            id: 99901,
            choice_award: vec![],
        },
    );
    assert_eq!(tasks.result, 0);
    let stopped: Sc63207 = route(&mut auth, 63206, Cs63206 { blueprint_id: 12 });
    assert_eq!(stopped.result, 0);
    common::send(&mut auth, 11001, 90, &[8, 1]);
    let mut ships = Vec::new();
    let mut blueprints = None;
    loop {
        let frame = read_frame(&mut auth).unwrap().unwrap();
        match frame.packet_id {
            12001 => ships.extend(Sc12001::decode(frame.payload.as_slice()).unwrap().shiplist),
            12010 => ships.extend(Sc12010::decode(frame.payload.as_slice()).unwrap().ship_list),
            63100 => blueprints = Some(Sc63100::decode(frame.payload.as_slice()).unwrap()),
            11002 => break,
            _ => {}
        }
    }
    let upgraded = ships.iter().find(|ship| ship.id == developed).unwrap();
    assert_eq!(upgraded.template_id, 12013);
    assert_eq!(upgraded.max_level, 80);
    assert!(
        upgraded
            .skill_id_list
            .iter()
            .any(|skill| skill.skill_id == 17)
    );
    assert!(ships.iter().any(|ship| ship.id == unlocked));
    let blueprints = blueprints.unwrap();
    for (id, ship) in [(10, developed), (11, unlocked)] {
        assert!(blueprints.blueprint_list.iter().any(|row| (
            row.id,
            row.ship_id,
            row.blue_print_level
        ) == (id, ship, 1)));
    }
    assert!(blueprints.blueprint_list.iter().any(|row| row.id == 12
        && row.start_time == 0
        && row.start_duration.is_some_and(|time| time >= 60)));
    assert_eq!(blueprints.daily_catchup_strengthen, 1);
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}

#[test]
fn completed_research_is_claimed_once_and_saves_reward() {
    let Some(path) = common::rewrite_fixture(100, 0, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path = crate::support::temp_dir().join(format!(
        "shokaku-technology-claim-{}-{}.json",
        std::process::id(),
        profile.commander_id
    ));
    crate::support::state::write(
        &state_path,
        serde_json::json!({
            "region": "JP",
            "account_id": 190001,
            "commander_id": profile.commander_id,
            "exercise": {
                "score": 0, "rank": 0, "fight_count": 5, "fight_count_reset_time": 0,
                "flash_target_count": 3, "vanguard_ship_id_list": [], "main_ship_id_list": [], "target_list": []
            },
            "guild_membership": "not_joined",
            "technology_research": {
                "tech_id": 1, "refresh_id": 2, "finish_time": 1,
                "focus": 0, "refreshed_day": 0, "candidate_cursor": 0, "offers": []
            }
        })
        .to_string(),
    )
    .unwrap();
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("technology_data_template.json"),
        r#"{"1":{"time":21600,"drop_client":[[2,42001,1],[2,59001,1]]}}"#,
    )
    .unwrap();
    std::fs::write(
        data.join("item_data_statistics.json"),
        r#"{"42001":{"name":"Blueprint","type":12}}"#,
    )
    .unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, Some(&data));
    drop(unauth);
    common::login(&mut auth);
    let restored = research_login(&mut auth);
    assert_eq!(restored.queue.len(), 1);
    assert_eq!((restored.queue[0].id, restored.queue[0].time), (1, 1));
    assert!(
        restored
            .refresh_list
            .iter()
            .flat_map(|pool| &pool.technologys)
            .all(|offer| offer.time == 0)
    );

    common::send(
        &mut auth,
        63003,
        5,
        &Cs63003 {
            tech_id: 1,
            refresh_id: 2,
        }
        .encode_to_vec(),
    );
    let claimed =
        Sc63004::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(claimed.result, 0);
    assert!(
        claimed
            .common_list
            .iter()
            .any(|drop| drop.r#type == 1 && drop.id == 1 && drop.number == 600)
    );
    assert!(
        claimed
            .common_list
            .iter()
            .any(|drop| drop.r#type == 2 && drop.id == 42001 && drop.number == 3)
    );
    assert_eq!(claimed.refresh_list[0].technologys.len(), 5);

    common::send(
        &mut auth,
        63003,
        6,
        &Cs63003 {
            tech_id: 1,
            refresh_id: 2,
        }
        .encode_to_vec(),
    );
    let duplicate =
        Sc63004::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_ne!(duplicate.result, 0);
    assert!(duplicate.common_list.is_empty());

    let stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(stored["technology_research"]["tech_id"], 0);
    assert!(
        stored["inventory"]["deltas"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["id"] == 1 && row["amount"] == 600)
    );
    drop((server, auth));
    let mut stored = stored;
    stored["technology_research"]["tech_id"] = 1.into();
    stored["technology_research"]["refresh_id"] = 2.into();
    stored["technology_research"]["finish_time"] = 2.into();
    stored["technology_research"]["queue"] = serde_json::json!([{"id": 1, "finish_time": 1}]);
    crate::support::state::write(&state_path, stored.to_string()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    assert_eq!(research_login(&mut auth).queue.len(), 2);
    let claimed: Sc63016 = route(&mut auth, 63015, Cs63015 { id: 1 });
    assert_eq!(claimed.result, 0);
    assert_eq!(claimed.drops.len(), 2);
    let duplicate: Sc63016 = route(&mut auth, 63015, Cs63015 { id: 1 });
    assert_ne!(duplicate.result, 0);
    assert!(duplicate.drops.is_empty());
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}

#[test]
fn focused_research_candidates_and_active_timer_survive_login() {
    use shokaku::proto::{Cs63011, Sc63012};
    let Some(path) = common::rewrite_fixture(100, 0, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("technology_data_template.json"),
        r#"{"1":{"blueprint_version":1},"1801":{"blueprint_version":9},"1802":{"blueprint_version":9},"1803":{"blueprint_version":9},"1804":{"blueprint_version":9},"1805":{"blueprint_version":9}}"#,
    ).unwrap();
    std::fs::write(
        data.join("ship_data_blueprint.json"),
        r#"{"89904":{"blueprint_version":7,"strengthen_item":42070}}"#,
    )
    .unwrap();
    std::fs::write(
        data.join("technology_catchup_template.json"),
        r#"{"7":{"char_choice":[89904],"ur_char":[],"obtain_max":300}}"#,
    )
    .unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, Some(&data));
    drop(unauth);
    common::login(&mut auth);
    common::send(
        &mut auth,
        63009,
        1,
        &Cs63009 { id: 2, target: 9 }.encode_to_vec(),
    );
    assert_eq!(
        Sc63010::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let before = research_login(&mut auth);
    assert_eq!(
        before
            .refresh_list
            .iter()
            .find(|pool| pool.id == 2)
            .unwrap()
            .target,
        9
    );
    common::send(
        &mut auth,
        63011,
        2,
        &Cs63011 {
            version: 7,
            target: 89904,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc63012::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(&mut auth, 63007, 3, &Cs63007 { r#type: 1 }.encode_to_vec());
    let offers =
        Sc63008::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(offers.result, 0);
    assert_eq!(offers.refresh_list[0].technologys.len(), 5);
    assert!(
        offers.refresh_list[0]
            .technologys
            .iter()
            .all(|row| (1801..=1805).contains(&row.id))
    );
    common::send(
        &mut auth,
        63001,
        4,
        &Cs63001 {
            tech_id: 1801,
            refresh_id: 2,
        }
        .encode_to_vec(),
    );
    let started =
        Sc63002::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(started.result, 0);
    drop((server, auth));
    let (server, unauth, mut auth) = common::launch(&path, &state_path, Some(&data));
    drop(unauth);
    common::login(&mut auth);
    let after = research_login(&mut auth);
    assert_eq!(after.refresh_flag, 1);
    assert_eq!((after.catchup.version, after.catchup.target), (7, 89904));
    assert!(
        after
            .catchup
            .pursuings
            .iter()
            .any(|row| row.version == 7 && row.number == 0)
    );
    let offers = &after
        .refresh_list
        .iter()
        .find(|pool| pool.id == 2)
        .unwrap()
        .technologys;
    assert!(offers.iter().any(|row| row.id == 1801));
    assert!(offers.iter().all(|row| row.time == 0));
    assert_eq!(after.queue.len(), 1);
    assert_eq!(
        (after.queue[0].id, after.queue[0].time),
        (1801, started.time)
    );
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}

#[test]
fn research_refresh_focus_start_and_stop_follow_lua_flow() {
    let Some(path) = common::rewrite_fixture(100, 0, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, mut auth) = common::start(&path, &snapshot);
    drop(unauth);
    common::login(&mut auth);

    common::send(&mut auth, 63007, 1, &Cs63007 { r#type: 1 }.encode_to_vec());
    let refreshed =
        Sc63008::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(refreshed.result, 0);
    assert_eq!(refreshed.refresh_list[0].id, 2);
    assert_eq!(refreshed.refresh_list[0].technologys.len(), 5);

    common::send(
        &mut auth,
        63009,
        2,
        &Cs63009 { id: 2, target: 1 }.encode_to_vec(),
    );
    let focused =
        Sc63010::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(focused.result, 0);

    common::send(
        &mut auth,
        63001,
        9,
        &Cs63001 {
            tech_id: 999_999,
            refresh_id: 2,
        }
        .encode_to_vec(),
    );
    let rejected =
        Sc63002::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_ne!(rejected.result, 0);
    let chosen = refreshed.refresh_list[0].technologys[0].id;
    common::send(
        &mut auth,
        63001,
        3,
        &Cs63001 {
            tech_id: chosen,
            refresh_id: 2,
        }
        .encode_to_vec(),
    );
    let started =
        Sc63002::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(started.result, 0);

    common::send(
        &mut auth,
        63005,
        4,
        &Cs63005 {
            tech_id: chosen,
            refresh_id: 2,
        }
        .encode_to_vec(),
    );
    let stopped =
        Sc63006::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(stopped.result, 0);

    drop((server, auth));
    let stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(stored["technology_research"]["tech_id"], 0);
    assert_eq!(stored["technology_research"]["focus"], 1);
    assert_eq!(
        stored["technology_research"]["offers"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn queue_moves_running_research_and_delays_next_project() {
    let Some(path) = common::rewrite_fixture(100, 0, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, mut auth) = common::start(&path, &snapshot);
    drop(unauth);
    common::login(&mut auth);
    common::send(
        &mut auth,
        63001,
        1,
        &Cs63001 {
            tech_id: 1,
            refresh_id: 2,
        }
        .encode_to_vec(),
    );
    let first =
        Sc63002::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(first.result, 0);
    common::send(
        &mut auth,
        63013,
        2,
        &Cs63013 {
            tech_id: 1,
            refresh_id: 2,
        }
        .encode_to_vec(),
    );
    let queued =
        Sc63014::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(queued.result, 0);
    let chosen = queued.refresh_list[0].technologys[0].id;
    common::send(
        &mut auth,
        63001,
        3,
        &Cs63001 {
            tech_id: chosen,
            refresh_id: 2,
        }
        .encode_to_vec(),
    );
    let second =
        Sc63002::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(second.result, 0);
    assert_eq!(second.time, first.time + 21_600);
    drop((server, auth));
    let stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(stored["technology_research"]["queue"][0]["id"], 1);
    assert_eq!(
        stored["technology_research"]["queue"][0]["finish_time"],
        first.time
    );
    assert_eq!(stored["technology_research"]["tech_id"], chosen);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}
