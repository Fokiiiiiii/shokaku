use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs60102, Sc60103},
    protocol::read_frame,
};
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn public_shop_ship_purchase_is_pushed_and_persisted_for_nonmembers() {
    use shokaku::proto::{Cs60033, Cs60035, GuildShopInfo, Resource, Sc12042, Sc60034, Sc60036};
    let Some(data) = std::env::var_os("SHOKAKU_TEST_GAMEDATA").map(std::path::PathBuf::from) else {
        return;
    };
    let Some(path) = common::rewrite_fixture_custom(100, 0, false, |profile| {
        profile
            .resource_list
            .retain(|resource| resource.r#type != 8);
        profile.resource_list.push(Resource {
            r#type: 8,
            num: 400,
        });
    }) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let (server, unauth, mut auth) = common::launch(&path, &state_path, Some(&data));
    drop(unauth);
    common::login(&mut auth);

    common::send(&mut auth, 60033, 41, &Cs60033 { r#type: 2 }.encode_to_vec());
    let shop = Sc60034::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((shop.result, shop.info.refresh_count), (0, 1));
    let good = shop
        .info
        .good_list
        .iter()
        .find(|good| good.id == 202)
        .unwrap();
    let order = Cs60035 {
        goodsid: good.id,
        index: good.index,
        selected: vec![GuildShopInfo {
            id: 101091,
            count: 1,
        }],
    };
    common::send(&mut auth, 60035, 42, &order.encode_to_vec());
    let reply =
        Sc60036::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(reply.result, 0);
    assert_eq!(
        (reply.drop_list[0].r#type, reply.drop_list[0].id),
        (4, 101091)
    );
    let push = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(push.packet_id, 12042);
    let ships = Sc12042::decode(push.payload.as_slice()).unwrap().ship_list;
    assert_eq!(ships[0].template_id, 101091);
    drop((server, auth));
    let saved: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert!(
        saved["support_shop"]["ships"]
            .get(ships[0].id.to_string())
            .is_some()
    );
    std::fs::remove_file(&state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}

#[test]
fn guild_user_info_returns_persisted_daily_donations() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path =
        crate::support::temp_dir().join(format!("shokaku-guild-user-{}.json", std::process::id()));
    let day = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let day = (day + 9 * 3_600) / 86_400;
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
    common::send(
        &mut auth,
        60033,
        42,
        &shokaku::proto::Cs60033 { r#type: 1 }.encode_to_vec(),
    );
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let shop = shokaku::proto::Sc60034::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(shop.result, 0);
    assert_eq!(shop.info.good_list.len(), 10);
    assert_eq!(
        shop.info.good_list[7..]
            .iter()
            .map(|good| good.id)
            .collect::<Vec<_>>(),
        [201, 202, 203]
    );
    std::fs::remove_file(state_path).unwrap();
}
