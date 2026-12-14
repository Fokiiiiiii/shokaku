use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs26103, Sc26104},
    protocol::read_frame,
};

#[test]
fn shrine_wishes_and_cards_survive_restart() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    state["inventory"] = serde_json::json!({"deltas": [{"kind":"Resource", "id":1, "amount":10}]});
    crate::support::state::write(&state_path, serde_json::to_vec(&state).unwrap()).unwrap();
    let data_path = state_path.with_extension("shrine-data");
    std::fs::create_dir_all(&data_path).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        (
            "mini_game",
            r#"{"7":{"hub_id":3,"type":3,"config_data":{"1":1,"2":{},"3":2}},"8":{"hub_id":3,"type":5,"config_data":{"1":0,"2":{},"3":2}}}"#,
        ),
    ] {
        std::fs::write(data_path.join(format!("{name}.json")), value).unwrap();
    }
    for (args, expected, card) in [
        (vec![7, 1], vec![2, 0], None),
        (vec![7, 2], vec![1], None),
        (vec![7, 1], vec![1, 1], None),
        (vec![8, 1], vec![2], None),
        (vec![8, 2, 42, 3, 9], vec![], Some((3, 9))),
        (vec![8, 1], vec![1], Some((3, 9))),
    ] {
        let (server, unauth, mut auth) = common::launch(&path, &state_path, Some(&data_path));
        common::login(&mut auth);
        common::send(
            &mut auth,
            26103,
            1,
            &Cs26103 {
                hubid: 3,
                cmd: 3,
                args1: args.clone(),
            }
            .encode_to_vec(),
        );
        let response =
            Sc26104::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
        assert_eq!(response.result, 0, "{args:?}");
        assert_eq!(response.hub.unwrap().id, 3);
        let data = response.data.unwrap();
        assert_eq!(data.datas, expected);
        if let Some((key, value)) = card {
            assert_eq!(
                (
                    data.date1_key_value_list[0].value_list[0].key,
                    data.date1_key_value_list[0].value_list[0].value
                ),
                (key, value)
            );
        }
        drop((server, unauth, auth));
    }
    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(saved["inventory"]["deltas"][0]["amount"], 9);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data_path).unwrap();
}
