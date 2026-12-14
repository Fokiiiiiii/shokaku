use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs11013, Resource, Sc11003, Sc11004, Sc11014},
    protocol::{encode_frame, read_frame},
};
use std::fs;

#[test]
fn harvest_resource_uses_saved_guild_technology_capacity() {
    let Some(snapshot_path) = common::rewrite_fixture_custom(100, 0, false, |player| {
        player.resource_list = vec![
            Resource {
                r#type: 1,
                num: 100,
            },
            Resource {
                r#type: 2,
                num: 120,
            },
            Resource { r#type: 5, num: 60 },
            Resource {
                r#type: 7,
                num: 310,
            },
        ];
    }) else {
        return;
    };
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path = crate::support::temp_dir().join("harvest-guild-technology.json");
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
            "guild_weekly_technology": {
                "weekly_task_id": 0, "weekly_task_progress": 0, "weekly_task_monday_0clock": 0,
                "active_technology_id": 0, "technology_change_day": 0, "technology_changes_today": 0,
                "technology_levels": {"2": 2001, "3": 3001}
            }
        })
        .to_string(),
    )
    .unwrap();
    let gamedata = common::gamedata_dir();
    fs::write(
        gamedata.join("user_level.json"),
        r#"{"100":{"max_gold":100,"max_oil":120}}"#,
    )
    .unwrap();
    fs::write(
        gamedata.join("guild_technology_template.json"),
        r#"{"2001":{"num":300},"3001":{"num":50}}"#,
    )
    .unwrap();
    let (server, unauth, mut auth) = common::launch(&snapshot_path, &state_path, Some(&gamedata));
    drop(unauth);
    common::login(&mut auth);

    for (kind, field, capacity) in [(1, 7, 400), (2, 5, 170)] {
        let request = Cs11013 {
            r#type: kind,
            number: 0,
        }
        .encode_to_vec();
        common::send(&mut auth, 11013, 1, &request);
        let response = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(response.packet_id, 11014);
        assert_eq!(
            Sc11014::decode(response.payload.as_slice()).unwrap().result,
            0
        );
        let push = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(push.packet_id, 11004);
        let resources = Sc11004::decode(push.payload.as_slice())
            .unwrap()
            .resource_list;
        let balance = |id| resources.iter().find(|row| row.r#type == id).unwrap().num;
        assert_eq!((balance(kind), balance(field)), (capacity, 10));

        common::send(&mut auth, 11013, 2, &request);
        let response = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(response.packet_id, 11014);
        assert_eq!(
            Sc11014::decode(response.payload.as_slice()).unwrap().result,
            111
        );
    }

    drop((auth, server));
    fs::remove_file(state_path).unwrap();
    fs::remove_file(snapshot_path).unwrap();
    fs::remove_dir_all(gamedata).unwrap();
}

#[test]
fn harvest_resource_transfers_to_level_capacity_and_persists() {
    let Some(source) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let source = std::path::PathBuf::from(source);
    let snapshot = Snapshot::load(&source, Region::Jp, 190001).unwrap();
    let level = Sc11003::decode(snapshot.frame(11003).unwrap().payload.as_slice())
        .unwrap()
        .level;
    let snapshot_path = crate::support::temp_dir().join(format!(
        "shokaku-harvest-snapshot-{}-{}.frames",
        std::process::id(),
        level
    ));
    let input = fs::read(&source).unwrap();
    let mut input = input.as_slice();
    let mut output = Vec::new();
    while let Some(mut frame) = read_frame(&mut input).unwrap() {
        if frame.packet_id == 11003 {
            let mut player = Sc11003::decode(frame.payload.as_slice()).unwrap();
            player.resource_list = vec![
                Resource { r#type: 1, num: 95 },
                Resource { r#type: 2, num: 20 },
                Resource { r#type: 5, num: 35 },
                Resource { r#type: 7, num: 45 },
            ];
            frame.payload = player.encode_to_vec();
        }
        output.extend(encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap());
    }
    fs::write(&snapshot_path, output).unwrap();
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path = crate::support::temp_dir().join(format!(
        "shokaku-harvest-state-{}-{}.json",
        std::process::id(),
        level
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
            "guild_membership": "not_joined"
        }).to_string(),
    )
    .unwrap();
    let gamedata = common::gamedata_dir();
    fs::write(
        gamedata.join("user_level.json"),
        serde_json::json!({level.to_string(): {"max_gold": 100, "max_oil": 120}}).to_string(),
    )
    .unwrap();
    let (_server, mut unauth, mut auth) =
        common::launch(&snapshot_path, &state_path, Some(&gamedata));
    common::login(&mut auth);

    for (kind, expected) in [(1, [100, 20, 35, 40]), (2, [100, 55, 0, 40])] {
        common::send(
            &mut auth,
            11013,
            u16::try_from(kind).unwrap(),
            &Cs11013 {
                r#type: kind,
                number: 0,
            }
            .encode_to_vec(),
        );
        let response = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(response.packet_id, 11014);
        assert_eq!(
            Sc11014::decode(response.payload.as_slice()).unwrap().result,
            0
        );
        let push = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(push.packet_id, 11004);
        let resources = Sc11004::decode(push.payload.as_slice())
            .unwrap()
            .resource_list;
        let balances =
            [1, 2, 5, 7].map(|id| resources.iter().find(|row| row.r#type == id).unwrap().num);
        assert_eq!(balances, expected);
    }

    common::send(
        &mut auth,
        11013,
        3,
        &Cs11013 {
            r#type: 2,
            number: 0,
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc11014::decode(response.payload.as_slice()).unwrap().result,
        0
    );
    assert_eq!(read_frame(&mut auth).unwrap().unwrap().packet_id, 11004);

    let state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert!(state["inventory"]["deltas"].as_array().unwrap().len() >= 4);
    common::rejection_or_silence(
        &mut unauth,
        11013,
        &Cs11013 {
            r#type: 1,
            number: 0,
        }
        .encode_to_vec(),
    );

    drop(unauth);
    fs::remove_file(state_path).unwrap();
    fs::remove_file(snapshot_path).unwrap();
    fs::remove_dir_all(gamedata).unwrap();
}
