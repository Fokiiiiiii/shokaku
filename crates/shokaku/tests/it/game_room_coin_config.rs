use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs26124, Sc26120, Sc26125},
    protocol::read_frame,
};

#[test]
fn exchange_reads_configured_price_and_persists_charge() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path = crate::support::temp_dir()
        .join(format!("game-room-coin-config-{}.json", std::process::id()));
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("gameset.json"),
        r#"{"game_coin_max":{"key_value":40},"game_coin_initial":{"key_value":10},"game_coin_gold":{"key_value":0,"description":{"1":{"1":0,"2":123}}}}"#,
    )
    .unwrap();
    crate::support::state::write(&state_path, serde_json::json!({"region":"JP","account_id":190001,"commander_id":profile.commander_id,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined","inventory":{"deltas":[{"kind":"Resource","id":1,"amount":10000}]},"game_room_push":Sc26120::default().encode_to_vec()}).to_string()).unwrap();
    let (_server, _unauth, mut client) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut client);
    common::send(&mut client, 26124, 3, &Cs26124 { times: 2 }.encode_to_vec());
    assert_eq!(
        Sc26125::decode(read_frame(&mut client).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let deltas = document["inventory"]["deltas"].as_array().unwrap();
    assert!(deltas.iter().any(|v| v["id"] == 1 && v["amount"] == 9754));
    assert!(deltas.iter().any(|v| v["id"] == 11 && v["amount"] == 2));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
