use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs25002, Cs25004, Cs25034, Cs25037, Sc25003, Sc25005, Sc25035, Sc25038},
    protocol::read_frame,
};

#[test]
fn build_claim_and_sync_over_tcp() {
    let Some(snapshot) =
        common::rewrite_fixture_custom(10, 2, false, |p| p.commander_bag_max = 250)
    else {
        return;
    };
    let profile = Snapshot::load(&snapshot, Region::Jp, 190001)
        .unwrap()
        .authenticated_profile(190001)
        .unwrap();
    let root =
        crate::support::temp_dir().join(format!("shokaku-build-test-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    for name in [
        "gameset",
        "ship_data_statistics",
        "ship_skin_template",
        "item_data_statistics",
    ] {
        std::fs::write(root.join(format!("{name}.json")), "{}").unwrap();
    }
    std::fs::write(
        root.join("commander_data_create_material.json"),
        r#"{"1":{"id":1,"use_item":15009,"number_1":1}}"#,
    )
    .unwrap();
    std::fs::write(
        root.join("commander_data_template.json"),
        r#"{"22021":{"id":22021,"rarity":3,"skill_id":22021}}"#,
    )
    .unwrap();
    let state = root.join("state.json");
    let commanders: serde_json::Map<String, serde_json::Value> = (1..=200)
        .map(|id| {
            (
                id.to_string(),
                serde_json::json!({ "template_id": 22021, "level": 1, "exp": 0,
                    "is_locked": 0, "ability": [], "ability_origin": [], "ability_time": 0,
                    "skill": [], "used_pt": 0, "name": "", "rename_time": 0,
                    "home_clean_time": null, "home_play_time": null, "home_feed_time": null }),
            )
        })
        .collect();
    crate::support::state::write(&state, serde_json::json!({"region":"JP", "account_id":190001, "commander_id":profile.commander_id, "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]}, "guild_membership":"not_joined", "inventory":{"deltas":[{"kind":"Item","id":20010,"amount":5}]}, "meowfficer":{"commanders":commanders,"boxes":[{"id":1,"pool_id":1,"begin_time":1,"finish_time":2,"selected_template":22021}]}}).to_string()).unwrap();
    let (server, _, mut client) = common::launch(&snapshot, &state, Some(&root));
    common::login(&mut client);
    common::send(&mut client, 25004, 3, &Cs25004 { boxid: 1 }.encode_to_vec());
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(frame.packet_id, 25005);
    let claim = Sc25005::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(
        (
            claim.result,
            claim.commander.id,
            claim.commander.template_id
        ),
        (0, 201, 22021)
    );
    common::send(&mut client, 25002, 4, &Cs25002 { boxid: 1 }.encode_to_vec());
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(frame.packet_id, 25003);
    let built = Sc25003::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(
        (built.result, built.r#box.id, built.r#box.pool_id),
        (0, 1, 1)
    );
    assert_eq!(built.r#box.finish_time - built.r#box.begin_time, 5940);
    common::send(
        &mut client,
        25037,
        6,
        &Cs25037 {
            item_cnt: 5,
            finish_cnt: 1,
            affect_cnt: 1,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(frame.packet_id, 25038);
    assert_eq!(Sc25038::decode(frame.payload.as_slice()).unwrap().result, 0);
    common::send(
        &mut client,
        25034,
        5,
        &Cs25034 { r#type: 0 }.encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    let boxes = Sc25035::decode(frame.payload.as_slice()).unwrap();
    assert!(boxes.box_list[0].finish_time < built.r#box.finish_time);
    assert!(built.r#box.finish_time - boxes.box_list[0].finish_time >= 5900);
    assert!(boxes.box_list[0].finish_time >= built.r#box.begin_time);
    drop(server);
    std::fs::remove_file(snapshot).unwrap();
    std::fs::remove_dir_all(root).unwrap();
}
