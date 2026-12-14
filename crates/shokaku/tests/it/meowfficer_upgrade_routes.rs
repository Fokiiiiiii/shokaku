use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs25008, Cs25010, Cs25012, Sc25009, Sc25011, Sc25013},
    protocol::read_frame,
};

#[test]
fn feed_and_fetch_talents_update_and_reuse_commander_state() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let config_dir = crate::support::temp_dir().join(format!(
        "shokaku-meowfficer-upgrade-config-{}-{}",
        std::process::id(),
        profile.commander_id
    ));
    let state_path = crate::support::temp_dir().join(format!(
        "shokaku-meowfficer-upgrade-state-{}-{}.json",
        std::process::id(),
        profile.commander_id
    ));
    std::fs::create_dir_all(&config_dir).unwrap();
    std::fs::write(
        config_dir.join("commander_data_template.json"),
        r#"{"10011":{"id":10011,"rarity":5,"skill_id":10011,"max_level":30,"ability_refresh_type":0,"ability_show":[],"nationality":1},"11011":{"id":11011,"rarity":3,"skill_id":11011,"max_level":30,"ability_refresh_type":0,"ability_show":[],"nationality":1},"20001":{"id":20001,"rarity":5,"skill_id":10011,"max_level":30,"ability_refresh_type":1,"ability_show":[141,142,143],"nationality":1}}"#,
    )
    .unwrap();
    std::fs::write(
        config_dir.join("commander_ability_template.json"),
        r#"{"101":{"id":101,"group_id":10,"worth":1,"next":102,"cost":0,"add":[]},"102":{"id":102,"group_id":10,"worth":2,"next":103,"cost":250,"add":[]},"103":{"id":103,"group_id":10,"worth":3,"next":0,"cost":0,"add":[]},"111":{"id":111,"group_id":11,"worth":1,"next":112,"cost":0,"add":[]},"112":{"id":112,"group_id":11,"worth":2,"next":113,"cost":0,"add":[]},"113":{"id":113,"group_id":11,"worth":3,"next":0,"cost":0,"add":[]},"121":{"id":121,"group_id":12,"worth":1,"next":122,"cost":0,"add":[]},"122":{"id":122,"group_id":12,"worth":2,"next":123,"cost":0,"add":[]},"123":{"id":123,"group_id":12,"worth":3,"next":0,"cost":0,"add":[]},"131":{"id":131,"group_id":13,"worth":1,"next":132,"cost":0,"add":[]},"132":{"id":132,"group_id":13,"worth":2,"next":133,"cost":0,"add":[]},"133":{"id":133,"group_id":13,"worth":3,"next":0,"cost":0,"add":[]},"141":{"id":141,"group_id":14,"worth":1,"next":142,"cost":0,"add":[]},"142":{"id":142,"group_id":14,"worth":2,"next":143,"cost":0,"add":[]},"143":{"id":143,"group_id":14,"worth":3,"next":0,"cost":0,"add":[]}}"#,
    )
    .unwrap();
    std::fs::write(
        config_dir.join("commander_ability_group.json"),
        r#"{"10":{"id":10,"ability_list":[101,102,103]},"11":{"id":11,"ability_list":[111,112,113]},"12":{"id":12,"ability_list":[121,122,123]},"13":{"id":13,"ability_list":[131,132,133]},"14":{"id":14,"ability_list":[141,142,143]}}"#,
    )
    .unwrap();
    std::fs::write(
        config_dir.join("commander_skill_template.json"),
        r#"{"10011":{"id":10011,"exp":1,"next_id":10012},"10012":{"id":10012,"exp":3,"next_id":10013},"10013":{"id":10013,"exp":0,"next_id":0}}"#,
    )
    .unwrap();
    for name in [
        "gameset.json",
        "ship_data_statistics.json",
        "ship_skin_template.json",
        "item_data_statistics.json",
    ] {
        std::fs::write(config_dir.join(name), "{}").unwrap();
    }
    crate::support::state::write(
        &state_path,
        serde_json::json!({
            "region": "JP", "account_id": 190001, "commander_id": profile.commander_id,
            "exercise": { "score": 0, "rank": 0, "fight_count": 5, "fight_count_reset_time": 0,
                "flash_target_count": 3, "vanguard_ship_id_list": [], "main_ship_id_list": [], "target_list": [] },
            "guild_membership": "not_joined",
            "inventory": { "deltas": [{"kind":"Resource","id":1,"amount":10000}] },
            "meowfficer": { "commanders": {
                "7001": { "template_id":10011,"level":5,"exp":0,"is_locked":0,
                    "ability":[101],"ability_origin":[101],"ability_time":0,"skill":[{"id":10011,"level":0,"exp":0}],
                    "used_pt":0,"name":"","rename_time":0,"home_clean_time":null,"home_play_time":null,"home_feed_time":null },
                "7002": { "template_id":10011,"level":2,"exp":0,"is_locked":0,
                    "ability":[111],"ability_origin":[111],"ability_time":0,"skill":[{"id":10011,"level":0,"exp":0}],
                    "used_pt":0,"name":"","rename_time":0,"home_clean_time":null,"home_play_time":null,"home_feed_time":null },
                "7004": { "template_id":11011,"level":2,"exp":0,"is_locked":0,
                    "ability":[111],"ability_origin":[111],"ability_time":0,"skill":[{"id":11011,"level":0,"exp":0}],
                    "used_pt":0,"name":"","rename_time":0,"home_clean_time":null,"home_play_time":null,"home_feed_time":null },
                "7003": { "template_id":20001,"level":5,"exp":0,"is_locked":0,
                    "ability":[111],"ability_origin":[111],"ability_time":0,"skill":[{"id":10011,"level":0,"exp":0}],
                    "used_pt":0,"name":"","rename_time":0,"home_clean_time":null,"home_play_time":null,"home_feed_time":null }
            }, "boxes":[],"usage_count":0,"presets":[],"home":null }
        })
        .to_string(),
    )
    .unwrap();
    let (server, _unauthenticated, mut client) =
        common::launch(&snapshot_path, &state_path, Some(&config_dir));
    common::login(&mut client);
    let gold_before: i64 = serde_json::from_slice::<serde_json::Value>(
        &crate::support::state::read(&state_path).unwrap(),
    )
    .unwrap()["inventory"]["deltas"][0]["amount"]
        .as_i64()
        .unwrap();
    common::send(
        &mut client,
        25008,
        21,
        &Cs25008 {
            targetid: 7001,
            materialid: vec![7002, 7004],
        }
        .encode_to_vec(),
    );
    let feed_frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!((feed_frame.packet_id, feed_frame.packet_index), (25009, 21));
    assert_eq!(
        Sc25009::decode(feed_frame.payload.as_slice())
            .unwrap()
            .result,
        0
    );

    let state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert!(state["meowfficer"]["commanders"]["7002"].is_null());
    assert!(state["meowfficer"]["commanders"]["7004"].is_null());
    assert!(
        state["meowfficer"]["commanders"]["7001"]["exp"]
            .as_u64()
            .unwrap()
            > 0
    );
    assert_eq!(state["inventory"]["deltas"][0]["amount"], gold_before - 86);
    assert_eq!(
        state["meowfficer"]["commanders"]["7001"]["skill"][0]["id"],
        10012
    );

    common::send(
        &mut client,
        25010,
        22,
        &Cs25010 { commanderid: 7001 }.encode_to_vec(),
    );
    let first = read_frame(&mut client).unwrap().unwrap();
    assert_eq!((first.packet_id, first.packet_index), (25011, 22));
    let first = Sc25011::decode(first.payload.as_slice()).unwrap();
    assert_eq!(first.result, 0);
    assert_eq!(first.abilityid.len(), 4);
    assert!(first.abilityid.contains(&102));
    assert!(
        first
            .abilityid
            .iter()
            .all(|id| [102, 111, 121, 131].contains(id))
    );
    common::send(
        &mut client,
        25010,
        23,
        &Cs25010 { commanderid: 7001 }.encode_to_vec(),
    );
    let second =
        Sc25011::decode(read_frame(&mut client).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(second.abilityid, first.abilityid);

    common::send(
        &mut client,
        25012,
        26,
        &Cs25012 {
            commanderid: 7001,
            targetid: 143,
            replaceid: 0,
        }
        .encode_to_vec(),
    );
    let rejected =
        Sc25013::decode(read_frame(&mut client).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_ne!(rejected.result, 0);

    common::send(
        &mut client,
        25012,
        25,
        &Cs25012 {
            commanderid: 7001,
            targetid: 102,
            replaceid: 0,
        }
        .encode_to_vec(),
    );
    let learned =
        Sc25013::decode(read_frame(&mut client).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(learned.result, 0);
    let state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let cat = &state["meowfficer"]["commanders"]["7001"];
    assert_eq!(cat["ability"], serde_json::json!([102]));
    assert_eq!(cat["used_pt"], 1);
    assert_eq!(cat["talent_choices"], serde_json::json!([]));
    assert_eq!(
        state["inventory"]["deltas"][0]["amount"],
        gold_before - 86 - 250
    );

    common::send(
        &mut client,
        25010,
        24,
        &Cs25010 { commanderid: 7003 }.encode_to_vec(),
    );
    let fixed =
        Sc25011::decode(read_frame(&mut client).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(fixed.result, 0);
    assert_eq!(fixed.abilityid, [142]);

    drop(server);
    let _ = std::fs::remove_file(state_path);
    let _ = std::fs::remove_dir_all(config_dir);
}
