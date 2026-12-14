use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    protocol::read_frame,
    shop::charge_list::{ChargeListRequest, ChargeListResponse},
};

#[test]
fn charge_list_returns_configured_packages() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state =
        crate::support::temp_dir().join(format!("charge-config-{}.json", std::process::id()));
    let data = common::gamedata_dir();
    std::fs::write(data.join("shop_template.json"), r#"{"12":{"genre":"gift_package"},"13":{"genre":"new_server_shop"},"14":{"genre":"shopping_street"}}"#).unwrap();
    crate::support::state::write(&state, serde_json::json!({"region":"JP","account_id":190001,"commander_id":profile.commander_id,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}).to_string()).unwrap();
    let (_server, _unauth, mut client) = common::launch(&path, &state, Some(&data));
    common::login(&mut client);
    common::send(
        &mut client,
        16104,
        3,
        &ChargeListRequest { r#type: Some(0) }.encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(frame.packet_id, 16105);
    let reply = ChargeListResponse::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(
        reply
            .normal_list
            .iter()
            .map(|row| (row.shop_id, row.pay_count))
            .collect::<Vec<_>>(),
        vec![(Some(12), Some(0)), (Some(13), Some(0))]
    );
    std::fs::remove_file(state).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
