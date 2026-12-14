use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs26126, Sc26120, Sc26127},
    protocol::read_frame,
};

#[test]
fn game_room_settlement_persists_and_rejects_invalid_request() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path =
        crate::support::temp_dir().join(format!("game-room-state-{}.json", std::process::id()));
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("gameset.json"),
        r#"{"game_ticket_month":{"key_value":10000},"game_room_remax":{"key_value":50000}}"#,
    )
    .unwrap();
    std::fs::write(data.join("game_room_template.json"), r#"{"1":{"unlock_time":{"1":{"1":2022,"2":4,"3":18},"2":{"1":0,"2":0,"3":0}},"coin_max":5,"add_base":200,"add_type":12,"add_num":{"1":{"1":31,"2":1.3},"2":{"1":0,"2":0.9}}}}"#).unwrap();
    crate::support::state::write(&state_path, serde_json::json!({"region":"JP","account_id":190001,"commander_id":profile.commander_id,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined","inventory":{"deltas":[{"kind":"Resource","id":11,"amount":5}]},"game_room_push":Sc26120::default().encode_to_vec()}).to_string()).unwrap();
    let (_server, _unauth, mut client) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut client);
    let req = Cs26126 {
        roomid: 1,
        times: 2,
        score: 3101,
    };
    common::send(&mut client, 26126, 1, &req.encode_to_vec());
    let response =
        Sc26127::decode(read_frame(&mut client).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(response.drop_list[0].number, 520);
    let before = crate::support::state::read(&state_path).unwrap();
    common::send(
        &mut client,
        26126,
        2,
        &Cs26126 { times: 0, ..req }.encode_to_vec(),
    );
    let response =
        Sc26127::decode(read_frame(&mut client).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_ne!(response.result, 0);
    assert_eq!(crate::support::state::read(&state_path).unwrap(), before);
    let doc: serde_json::Value = serde_json::from_slice(&before).unwrap();
    let push: Vec<u8> = serde_json::from_value(doc["game_room_push"].clone()).unwrap();
    let push = Sc26120::decode(push.as_slice()).unwrap();
    assert_eq!(push.monthly_ticket, 520);
    assert_eq!(push.rooms[0].max_score, 3101);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
