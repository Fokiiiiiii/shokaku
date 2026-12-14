use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn world_meta_routes_respond_and_persist_world_star_claims() {
    let Some(path) = common::rewrite_fixture(100, 3, false) else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["world"] = serde_json::json!({
        "map_id": 0, "enter_map_id": 0, "camp": 0, "action_power": 0, "action_power_extra": 0,
        "last_recover_timestamp": 0, "exchange_count": 0, "row": 0, "column": 0
    });
    document["world_meta"] = serde_json::json!({"meta_points": {"970701": 300}});
    document["commission_runs"] = serde_json::json!({"1": {"finish_time": 1, "ship_ids": []}});
    crate::support::state::write(&state_path, document.to_string()).unwrap();
    let (data, _) = common::grant_fixture(&[970701]);
    for (name, rows) in [
        (
            "ship_data_statistics",
            r#"{"9707011":{"name":"META","nationality":97,"rarity":5}}"#,
        ),
        (
            "ship_data_template",
            r#"{"9707011":{"group_type":970701,"buff_list":[],"buff_list_display":[800040,800041,800042],"energy":150}}"#,
        ),
        ("ship_meta_breakout", r#"{"1":9707011}"#),
        (
            "task_meta_data_template",
            r#"{"2":{"sub_type":80,"target_id":"0","target_num":1}}"#,
        ),
        (
            "collection_template",
            r#"{"1":{"type":1,"time":10,"exp":0,"drop_display":[]}}"#,
        ),
        (
            "skill_data_template",
            r#"{"800040":{"max_level":10},"800041":{"max_level":10},"800042":{"max_level":10}}"#,
        ),
        (
            "ship_meta_skilltask",
            r#"{"1":{"skill_ID":800040,"level":1,"need_exp":4000,"skill_unlock":[[2,15009,1]],"skill_levelup_task":[[2,0,20]]},"2":{"skill_ID":800041,"level":1,"need_exp":4000,"skill_unlock":[[2,15009,1]]},"3":{"skill_ID":800042,"level":1,"need_exp":4000,"skill_unlock":[[2,15009,1]]}}"#,
        ),
    ] {
        std::fs::write(data.join(format!("{name}.json")), rows).unwrap();
    }
    std::fs::write(
        data.join("world_chapter_colormask.json"),
        r#"{"4":{"target_drop_show":{"1":{"1":1,"2":{"1":2,"2":61001,"3":3}}}},"11":{"target_drop_show":[[4,[12,2016,1]]]}}"#,
    )
    .unwrap();
    std::fs::write(
        data.join("ship_strengthen_meta.json"),
        r#"{"970701":{"type":1,"target":{"1":100,"2":300},"award_display":{"1":{"1":2,"2":61001,"3":1},"2":{"1":4,"2":9707011,"3":1}}}}"#,
    )
    .unwrap();
    let (_server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);

    common::send(&mut auth, 33509, 51, &Cs33509 { r#type: 1 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (33510, 51));
    assert_eq!(
        Sc33510::decode(response.payload.as_slice()).unwrap().result,
        0
    );

    let request = Cs33602 {
        list: vec![WorldtargetFetch {
            id: 4,
            star_list: vec![1],
        }],
    };
    common::send(&mut auth, 33602, 52, &request.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    let response_body = Sc33603::decode(response.payload.as_slice()).unwrap();
    assert_eq!((response.packet_id, response.packet_index), (33603, 52));
    assert_eq!(response_body.result, 0);
    assert_eq!(response_body.drops.len(), 1);
    assert_eq!(response_body.drops[0].id, 61001);

    common::send(&mut auth, 33602, 53, &request.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc33603::decode(response.payload.as_slice()).unwrap().result,
        1
    );

    let star = WorldtargetFetch {
        id: 11,
        star_list: vec![4],
    };
    common::send(
        &mut auth,
        33602,
        59,
        &Cs33602 {
            list: vec![star.clone()],
        }
        .encode_to_vec(),
    );
    let claim =
        Sc33603::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(claim.result, 0);
    assert_eq!((claim.drops[0].r#type, claim.drops[0].id), (12, 2016));
    common::send(&mut auth, 33000, 60, &Cs33000 { r#type: 0 }.encode_to_vec());
    let info = Sc33001::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert!(info.target_fetch_list.contains(&star));
    assert!(
        info.world
            .unwrap()
            .item_list
            .iter()
            .any(|item| item.id == 2016 && item.count == 1)
    );

    common::send(
        &mut auth,
        34001,
        54,
        &Cs34001 {
            group_id: vec![970701],
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (34002, 54));
    let meta = Sc34002::decode(response.payload.as_slice()).unwrap();
    assert_eq!(meta.meta_ship_list.len(), 1);
    assert_eq!(meta.meta_ship_list[0].group_id, 970701);
    assert_eq!(meta.meta_ship_list[0].pt, 300);

    common::send(
        &mut auth,
        34003,
        55,
        &Cs34003 {
            group_id: 970701,
            target_pt: 300,
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    let award = Sc34004::decode(response.payload.as_slice()).unwrap();
    assert_eq!(award.result, 0);
    assert_eq!(award.drop_list.len(), 2);
    assert_eq!(
        (award.drop_list[1].r#type, award.drop_list[1].id),
        (4, 9707011)
    );
    let notification = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(notification.packet_id, 12042);
    let ship = Sc12042::decode(notification.payload.as_slice())
        .unwrap()
        .ship_list
        .remove(0);
    assert_eq!(ship.template_id, 9707011);

    common::send(
        &mut auth,
        34003,
        56,
        &Cs34003 {
            group_id: 970701,
            target_pt: 300,
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc34004::decode(response.payload.as_slice()).unwrap().result,
        1
    );

    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(document["world_meta"]["world_claimed_stars"]["4"][0], 1);
    assert_eq!(
        document["world_meta"]["meta_claimed_targets"]["970701"],
        serde_json::json!([100, 300])
    );
    assert!(document["ship_rows"][ship.id.to_string()]["body"].is_array());
    for skill_id in [800040, 800041, 800042] {
        common::send(
            &mut auth,
            63311,
            57,
            &Cs63311 {
                ship_id: ship.id,
                skill_id,
                index: 1,
            }
            .encode_to_vec(),
        );
        let reply =
            Sc63312::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
        assert_eq!(reply.result, 0);
    }
    common::send(
        &mut auth,
        63313,
        58,
        &Cs63313 { ship_id: ship.id }.encode_to_vec(),
    );
    let tactics =
        Sc63314::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((tactics.switch_cnt, tactics.skill_id), (1, 800040));
    common::send(&mut auth, 13005, 61, &Cs13005 { id: 1 }.encode_to_vec());
    let commission =
        Sc13006::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(commission.result, 0);
    common::send(
        &mut auth,
        63313,
        62,
        &Cs63313 { ship_id: ship.id }.encode_to_vec(),
    );
    let tactics =
        Sc63314::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(
        (tactics.exp, tactics.double_exp, tactics.tasks[0].finish_cnt),
        (40, 20, 1)
    );
    drop((_server, auth));
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let base_count = Sc11003::decode(snapshot.payload(11003).unwrap())
        .unwrap()
        .collect_attack_count;
    assert_eq!(doc["commission_completion_count"], base_count + 1);
    let tactics = &mut doc["meta_tactics"][ship.id.to_string()];
    tactics["day"] = 1.into();
    tactics["day_exp"] = 1800.into();
    tactics["double_exp"] = 900.into();
    tactics["switches_used"] = 1.into();
    crate::support::state::write(&state_path, doc.to_string()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    for (skill_id, result) in [(800041, 0), (800042, 1)] {
        common::send(
            &mut auth,
            63307,
            59,
            &Cs63307 {
                ship_id: ship.id,
                skill_id,
            }
            .encode_to_vec(),
        );
        let reply =
            Sc63308::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
        assert_eq!((reply.result, reply.switch_cnt), (result, 0));
    }
    common::send(
        &mut auth,
        63313,
        60,
        &Cs63313 { ship_id: ship.id }.encode_to_vec(),
    );
    let tactics =
        Sc63314::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(
        (tactics.exp, tactics.double_exp, tactics.switch_cnt),
        (0, 0, 0)
    );
    drop((server, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
