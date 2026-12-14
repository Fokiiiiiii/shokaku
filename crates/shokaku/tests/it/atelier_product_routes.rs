use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs26051, Cs26053, Cs26055, Cs26060, Kvdata, Sc26052, Sc26054, Sc26056, Sc26061},
    protocol::read_frame,
};

#[test]
fn atelier_product_persists_after_synthesis() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (initial_server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((initial_server, unauth, auth));
    let mut state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    state["atelier"] =
        serde_json::json!({"act_id":50117,"materials":{"1":2},"recipes":{},"slots":{}});
    crate::support::state::write(&state_path, serde_json::to_vec(&state).unwrap()).unwrap();
    let data_path = state_path.with_extension("data");
    std::fs::create_dir_all(&data_path).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        (
            "activity_template",
            r#"{"50116":{"type":129},"50117":{"type":88}}"#,
        ),
        (
            "activity_ryza_recipe",
            r#"{"1":{"item_id":[1001,2],"item_num":-1,"recipe_circle":[1],"version":1}}"#,
        ),
        (
            "activity_ryza_item",
            r#"{"1":{"type":1,"prop":[1],"prop_level":1,"prop_type":0,"version":1},"2":{"type":1,"prop":[1],"prop_level":1,"prop_type":0,"version":1}}"#,
        ),
        (
            "activity_ryza_recipe_circle",
            r#"{"1":{"type":2,"prop":1,"prop_level":1,"prop_type":0,"ryza_item_id":0}}"#,
        ),
        ("activity_ninja_buff", "{}"),
    ] {
        std::fs::write(data_path.join(format!("{name}.json")), value).unwrap();
    }
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data_path));
    common::login(&mut auth);

    common::send(
        &mut auth,
        26051,
        7,
        &Cs26051 { act_id: 50117 }.encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (26052, 7));
    let response = Sc26052::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(response.items[0].key, 1);
    assert_eq!(response.items[0].value, 2);
    assert_eq!(response.recipes[0].key, 1);
    assert_eq!(response.recipes[0].value, 0);
    assert!(response.slots.is_empty());

    common::send(
        &mut auth,
        26053,
        7,
        &Cs26053 {
            act_id: 50117,
            recipe_id: 1,
            items: vec![Kvdata { key: 1, value: 1 }],
            times: 2,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let response = Sc26054::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(response.award_list[0].number, 2);

    common::send(
        &mut auth,
        26055,
        8,
        &Cs26055 {
            act_id: 50117,
            slots: Vec::new(),
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc26056::decode(frame.payload.as_slice()).unwrap().result, 0);

    common::send(
        &mut auth,
        26060,
        9,
        &Cs26060 { act_id: 50116 }.encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (26061, 9));
    let response = Sc26061::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    let info = response.info.unwrap();
    assert_eq!(info.cur_level, 1);
    assert_eq!(info.max_level, 0);
    assert_eq!(info.pt.b, 0);
    assert_eq!(info.pt.m, 0);
    assert_eq!(info.pt.k, 0);
    drop((auth, server));
    let state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert!(state["atelier"]["materials"].get("1").is_none());
    assert_eq!(state["atelier"]["recipes"]["1"], 2);
    assert_eq!(state["atelier"]["materials"]["2"], 2);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data_path).unwrap();
}
