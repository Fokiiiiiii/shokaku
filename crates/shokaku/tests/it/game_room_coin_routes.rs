use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs26122, Cs26124, Cs26128, Sc26120, Sc26123, Sc26125, Sc26129},
    protocol::read_frame,
};

#[test]
fn game_room_coin_routes_persist_and_reject_replays() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path =
        crate::support::temp_dir().join(format!("game-room-coin-{}.json", std::process::id()));
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("gameset.json"),
        r#"{"game_coin_max":{"key_value":40},"game_coin_initial":{"key_value":10}}"#,
    )
    .unwrap();
    crate::support::state::write(&state_path, serde_json::json!({"region":"JP","account_id":190001,"commander_id":profile.commander_id,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined","game_room_push":Sc26120::default().encode_to_vec()}).to_string()).unwrap();
    let (_server, _unauth, mut client) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut client);
    for (id, payload) in [
        (26128, Cs26128 { r#type: 0 }.encode_to_vec()),
        (26122, Cs26122 { r#type: 0 }.encode_to_vec()),
    ] {
        common::send(&mut client, id, 1, &payload);
        let response = read_frame(&mut client).unwrap().unwrap();
        let result = if id == 26128 {
            Sc26129::decode(response.payload.as_slice()).unwrap().result
        } else {
            Sc26123::decode(response.payload.as_slice()).unwrap().result
        };
        assert_eq!(result, 0);
        let before = crate::support::state::read(&state_path).unwrap();
        common::send(&mut client, id, 2, &payload);
        let response = read_frame(&mut client).unwrap().unwrap();
        let result = if id == 26128 {
            Sc26129::decode(response.payload.as_slice()).unwrap().result
        } else {
            Sc26123::decode(response.payload.as_slice()).unwrap().result
        };
        assert_ne!(result, 0);
        assert_eq!(crate::support::state::read(&state_path).unwrap(), before);
    }
    common::send(&mut client, 26124, 3, &Cs26124 { times: 0 }.encode_to_vec());
    assert_ne!(
        Sc26125::decode(read_frame(&mut client).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
