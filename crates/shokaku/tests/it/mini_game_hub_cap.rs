use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs26101, Sc26102},
    protocol::read_frame,
};

#[test]
fn mini_game_hub_initial_tickets_respect_reward_goal() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let data_path = state_path.with_extension("data");
    std::fs::create_dir_all(&data_path).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        (
            "mini_game_hub",
            r#"{"3":{"reborn_times":5,"reward_need":2}}"#,
        ),
    ] {
        std::fs::write(data_path.join(format!("{name}.json")), value).unwrap();
    }
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data_path));
    common::login(&mut auth);
    for index in [11, 12] {
        common::send(
            &mut auth,
            26101,
            index,
            &Cs26101 { r#type: 1 }.encode_to_vec(),
        );
        let frame = read_frame(&mut auth).unwrap().unwrap();
        let hubs = Sc26102::decode(frame.payload.as_slice()).unwrap().hubs;
        assert_eq!(hubs.len(), 1);
        assert_eq!(
            (hubs[0].id, hubs[0].available_cnt, hubs[0].used_cnt),
            (3, Some(2), Some(0))
        );
    }
    let state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(state["mini_games"]["hubs"]["3"]["available_cnt"], 2);
    drop((auth, server));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data_path).unwrap();
}
