#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs63001, Cs63003, Cs63005, Cs63007, Cs63009, Cs63013, Sc63002, Sc63004, Sc63006, Sc63008,
        Sc63010, Sc63014,
    },
    protocol::read_frame,
};

#[test]
fn completed_research_is_claimed_once_and_saves_reward() {
    let Some(path) = common::rewrite_fixture(100, 0, false) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path = std::env::temp_dir().join(format!(
        "shokaku-technology-claim-{}-{}.json",
        std::process::id(),
        profile.commander_id
    ));
    std::fs::write(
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
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert_eq!(stored["technology_research"]["tech_id"], 0);
    assert!(
        stored["inventory"]["deltas"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["id"] == 1 && row["amount"] == 600)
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
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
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
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert_eq!(stored["technology_research"]["queue"][0]["id"], 1);
    assert_eq!(
        stored["technology_research"]["queue"][0]["finish_time"],
        first.time
    );
    assert_eq!(stored["technology_research"]["tech_id"], chosen);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}
