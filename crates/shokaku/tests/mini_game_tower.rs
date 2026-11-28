#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs26103, Sc26104},
    protocol::read_frame,
};

#[test]
fn tower_operations_restore_saved_data_after_restart() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let data_path = state_path.with_extension("tower-data");
    std::fs::create_dir_all(&data_path).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        ("mini_game", r#"{"7":{"hub_id":3,"type":4}}"#),
    ] {
        std::fs::write(data_path.join(format!("{name}.json")), value).unwrap();
    }
    for (operation, best, map) in [
        (vec![7, 2, 12, 34], 0, 0),
        (vec![7, 3, 420, 2], 420, 0),
        (vec![7, 4, 230, 2], 420, 230),
        (vec![7, 4, 100, 2], 420, 230),
        (vec![7, 1], 420, 230),
    ] {
        let (server, unauth, mut auth) = common::launch(&path, &state_path, Some(&data_path));
        common::login(&mut auth);
        common::send(
            &mut auth,
            26103,
            88,
            &Cs26103 {
                hubid: 3,
                cmd: 3,
                args1: operation,
            }
            .encode_to_vec(),
        );
        let frame = read_frame(&mut auth).unwrap().unwrap();
        let response = Sc26104::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(response.result, 0);
        assert_eq!(response.hub.unwrap().id, 3);
        let data = response.data.unwrap();
        assert_eq!(data.id, 7);
        assert_eq!(data.datas, [12, 34]);
        if best != 0 {
            assert_eq!(
                data.date1_key_value_list[0].value_list[1].value2,
                Some(best)
            );
            assert_eq!(data.date1_key_value_list[1].value_list[1].value, map);
        }
        drop((server, unauth, auth));
    }
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data_path).unwrap();
}
