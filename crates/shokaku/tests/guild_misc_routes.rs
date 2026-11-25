#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs60010, Cs62024, Sc60011, Sc62025},
    protocol::read_frame,
};

#[test]
fn guild_capital_reads_and_dissolve_persists_membership_cooldown() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let state_path =
        std::env::temp_dir().join(format!("shokaku-guild-misc-{}.json", std::process::id()));
    std::fs::write(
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

    common::send(&mut auth, 62024, 77, &Cs62024 { r#type: 0 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (62025, 77));
    let capital = Sc62025::decode(response.payload.as_slice()).unwrap();
    assert_eq!((capital.result, capital.capital), (0, 20_000));

    common::send(
        &mut auth,
        60010,
        78,
        &Cs60010 { id: 190002 }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (60011, 78));
    assert_eq!(
        Sc60011::decode(response.payload.as_slice()).unwrap().result,
        1
    );

    common::send(
        &mut auth,
        60010,
        79,
        &Cs60010 { id: 190001 }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (60011, 79));
    assert_eq!(
        Sc60011::decode(response.payload.as_slice()).unwrap().result,
        0
    );

    let saved: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert!(saved["guild"].is_null());
    assert_eq!(saved["guild_membership"], "not_joined");
    assert!(saved["guild_wait_until"].as_u64().unwrap() > 0);
    std::fs::remove_file(state_path).unwrap();
}
