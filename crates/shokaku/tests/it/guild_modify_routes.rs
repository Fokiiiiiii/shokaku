use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs60026, Sc60027, Sc60030},
    protocol::read_frame,
};

#[test]
fn guild_modify_updates_persisted_base_info_and_pushes_update() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let state_path = crate::support::temp_dir()
        .join(format!("shokaku-guild-modify-{}.json", std::process::id()));
    crate::support::state::write(
        &state_path,
        serde_json::json!({
            "region": "JP",
            "account_id": 190001,
            "commander_id": 190001,
            "exercise": {
                "score": 0, "rank": 0, "fight_count": 5, "fight_count_reset_time": 0,
                "flash_target_count": 3, "vanguard_ship_id_list": [], "main_ship_id_list": [], "target_list": []
            },
            "guild_membership": "joined",
            "guild": {
                "id": 190001,
                "faction": 1,
                "policy": 1,
                "name": "Fleet",
                "manifesto": "Ready",
                "created_at": 100,
                "commander_name": "Admiral",
                "commander_level": 1,
                "commander_adv": "",
                "chat": []
            }
        })
        .to_string(),
    )
    .unwrap();
    let (_server, unauth, mut auth) = common::launch(&snapshot_path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);
    let request = Cs60026 {
        r#type: 3,
        int: Some(2),
        str: None,
    }
    .encode_to_vec();
    common::send(&mut auth, 60026, 77, &request);
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (60027, 77));
    assert_eq!(
        Sc60027::decode(response.payload.as_slice()).unwrap().result,
        0
    );
    let update = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((update.packet_id, update.packet_index), (60030, 0));
    assert_eq!(
        Sc60030::decode(update.payload.as_slice())
            .unwrap()
            .guild
            .policy,
        2
    );
    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(saved["guild"]["policy"], 2);
    std::fs::remove_file(state_path).unwrap();
}
