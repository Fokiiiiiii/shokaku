#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs60102, Sc60103},
    protocol::read_frame,
};
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn guild_user_info_returns_persisted_daily_donations() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path =
        std::env::temp_dir().join(format!("shokaku-guild-user-{}.json", std::process::id()));
    let day = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
        / 86_400;
    std::fs::write(
        &state_path,
        serde_json::json!({
            "region": "JP", "account_id": 190001, "commander_id": profile.commander_id,
            "guild_membership": "not_joined",
        "exercise": {"score": 0, "rank": 0, "fight_count": 5, "fight_count_reset_time": 0,
            "flash_target_count": 3, "vanguard_ship_id_list": [], "main_ship_id_list": [], "target_list": []},
            "guild_logistics": {"donate_day": day, "donate_count": 2, "donate_tasks": [1,2,3],
                "capital": 0, "capital_initialized": false, "benefit_finish_time": 0,
                "last_benefit_finish_time": 0, "supply_claim_day": 0,
                "supply_claim_count": 0, "capital_logs": []}
        })
        .to_string(),
    )
    .unwrap();
    let (_server, _unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(&mut auth, 60102, 41, &Cs60102 { r#type: 0 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(frame.packet_id, 60103);
    let info = Sc60103::decode(frame.payload.as_slice()).unwrap().user_info;
    assert_eq!(info.donate_count, 2);
    assert_eq!(info.donate_tasks, [1, 2, 3]);
    std::fs::remove_file(state_path).unwrap();
}
