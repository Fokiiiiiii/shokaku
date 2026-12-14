use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs26101, Sc26102},
    protocol::read_frame,
};

#[test]
fn newly_added_hub_receives_only_initial_daily_count() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    state["mini_games"] = serde_json::json!({
        "hub_day": 1,
        "hubs": {"2": {"available_cnt": 0, "used_cnt": 0, "ultimate": 0, "maxscores": []}}
    });
    crate::support::state::write(&state_path, serde_json::to_vec(&state).unwrap()).unwrap();
    let data_path = state_path.with_extension("data");
    std::fs::create_dir_all(&data_path).unwrap();
    for (name, value) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        (
            "mini_game_hub",
            r#"{"2":{"reborn_times":2,"reward_need":14},"3":{"reborn_times":2,"reward_need":14}}"#,
        ),
    ] {
        std::fs::write(data_path.join(format!("{name}.json")), value).unwrap();
    }
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data_path));
    common::login(&mut auth);
    common::send(&mut auth, 26101, 11, &Cs26101 { r#type: 1 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let hubs = Sc26102::decode(frame.payload.as_slice()).unwrap().hubs;
    assert_eq!(
        hubs.iter().find(|hub| hub.id == 2).unwrap().available_cnt,
        Some(14)
    );
    assert_eq!(
        hubs.iter().find(|hub| hub.id == 3).unwrap().available_cnt,
        Some(2)
    );
    drop((auth, server));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data_path).unwrap();
}
