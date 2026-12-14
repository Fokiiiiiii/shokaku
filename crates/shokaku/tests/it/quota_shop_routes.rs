use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs16201, Sc12042, Sc12201, Sc14001, Sc14101, Sc16202, Sc19001},
    protocol::read_frame,
};

fn commodity(commodity_type: u32, commodity_id: u32, quota: u64) -> serde_json::Value {
    serde_json::json!({
        "commodity_type": commodity_type,
        "commodity_id": commodity_id,
        "num": 1,
        "num_limit": 0,
        "limit_args": [["quota", quota]],
        "resource_category": 2,
        "resource_type": 59900,
        "resource_num": 1
    })
}

fn purchase(stream: &mut std::net::TcpStream, index: u16, id: u32) -> Sc16202 {
    common::send(
        stream,
        16201,
        index,
        &Cs16201 {
            r#type: 4,
            id,
            count: 1,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(stream).unwrap().unwrap();
    assert_eq!(frame.packet_id, 16202);
    Sc16202::decode(frame.payload.as_slice()).unwrap()
}

#[test]
fn quota_shop_counts_existing_equipment_furniture_and_skins_then_rejects_duplicates() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let equipment = Sc14001::decode(snapshot.payload(14001).unwrap()).unwrap();
    let furniture = Sc19001::decode(snapshot.payload(19001).unwrap()).unwrap();
    let equip_skin = Sc14101::decode(snapshot.payload(14101).unwrap()).unwrap();
    let ship_skins = Sc12201::decode(snapshot.payload(12201).unwrap()).unwrap();
    let equip_count = u64::from(
        equipment
            .equip_list
            .iter()
            .find(|row| row.id == 640)
            .map_or(0, |row| row.count),
    );
    let furniture_count = u64::from(
        furniture
            .furniture_id_list
            .iter()
            .find(|row| row.id == 283)
            .map_or(0, |row| row.count),
    );
    let skin_count = u64::from(
        equip_skin
            .equip_skin_list
            .iter()
            .find(|row| row.id == 960011)
            .map_or(0, |row| row.count),
    );
    let ship_skin_row = ship_skins.skin_list.iter().find(|skin| skin.id == 403041);
    let owned_ship_skin = ship_skin_row.is_some_and(|skin| {
        skin.time == 0
            || skin.time
                > std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs() as u32
    });
    let permanent_ship_skin = ship_skin_row.is_some_and(|skin| skin.time == 0);
    let data_path = common::gamedata_dir();
    let state_path =
        crate::support::temp_dir().join(format!("quota-shop-{}.json", std::process::id()));
    std::fs::write(
        data_path.join("equip_data_template.json"),
        r#"{"640":{"id":640,"group":640}}"#,
    )
    .unwrap();
    std::fs::write(
        data_path.join("quota_shop_template.json"),
        r#"{"1":{"shop_goods":[10500,10901,10910,10800]}}"#,
    )
    .unwrap();
    std::fs::write(
        data_path.join("activity_shop_template.json"),
        serde_json::json!({
            "10500": commodity(3, 640, equip_count + 2),
            "10901": commodity(
                7,
                403041,
                if owned_ship_skin { 2 } else { 1 },
            ),
            "10910": commodity(5, 283, furniture_count + 1),
            "10800": commodity(25, 960011, skin_count + 2)
        })
        .to_string(),
    )
    .unwrap();
    crate::support::state::write(
        &state_path,
        serde_json::json!({
            "region": "JP",
            "account_id": 190001,
            "commander_id": profile.commander_id,
            "exercise": {
                "score": 0, "rank": 0, "fight_count": 5, "fight_count_reset_time": 0,
                "flash_target_count": 3, "vanguard_ship_id_list": [], "main_ship_id_list": [], "target_list": []
            },
            "guild_membership": "not_joined",
            "inventory": {"deltas": [{"kind": "Item", "id": 59900, "amount": 10000}]},
            "equipment_inventory_deltas": {"640": 1},
            "equipment_skin_deltas": {"960011": 1}
        })
        .to_string(),
    )
    .unwrap();
    let (_server, _unauth, mut auth) =
        common::launch(&snapshot_path, &state_path, Some(&data_path));
    common::login(&mut auth);

    for (index, id) in [(1, 10500), (3, 10910), (5, 10800)] {
        let first = purchase(&mut auth, index, id);
        assert_eq!(first.result, 0, "first purchase for {id}");
        let duplicate = purchase(&mut auth, index + 1, id);
        assert_eq!(duplicate.result, 1, "duplicate purchase for {id}");
    }
    let ship_skin = purchase(&mut auth, 7, 10901);
    assert_eq!(ship_skin.result, if permanent_ship_skin { 1 } else { 0 });
    assert_eq!(purchase(&mut auth, 8, 10901).result, 1);

    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(
        saved["equipment"]["counts"]["640"].as_u64(),
        Some(equip_count + 2)
    );
    let row: Vec<u8> =
        serde_json::from_value(saved["equipment_skin_rows"]["960011"].clone()).unwrap();
    assert_eq!(
        u64::from(
            shokaku::proto::Equipskininfo::decode(row.as_slice())
                .unwrap()
                .count
        ),
        skin_count + 2
    );
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data_path).unwrap();
}

#[test]
fn activity_ship_goods_10027_and_11006_push_saved_shipinfo() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let data_path = common::gamedata_dir();
    let state_path =
        crate::support::temp_dir().join(format!("quota-shop-ships-{}.json", std::process::id()));
    std::fs::write(
        data_path.join("ship_data_statistics.json"),
        r#"{"1001":{"name":"base","nationality":1},"301091":{"name":"sham reward","nationality":1},"100021":{"name":"fragment reward","nationality":1}}"#,
    )
    .unwrap();
    std::fs::write(
        data_path.join("ship_data_template.json"),
        r#"{"1001":{"group_type":10,"star":1,"energy":150},"301091":{"group_type":30109,"star":1,"energy":150},"100021":{"group_type":10002,"star":1,"energy":150}}"#,
    )
    .unwrap();
    std::fs::write(
        data_path.join("ship_data_group.json"),
        r#"{"10":{"group_type":10},"30109":{"group_type":30109},"10002":{"group_type":10002}}"#,
    )
    .unwrap();
    std::fs::write(
        data_path.join("ship_level.json"),
        r#"{"125":{"level":125}}"#,
    )
    .unwrap();
    std::fs::write(
        data_path.join("intimacy_template.json"),
        r#"{"7":{"upper_bound":20000}}"#,
    )
    .unwrap();
    std::fs::write(
        data_path.join("quota_shop_template.json"),
        r#"{"1":{"shop_goods":[10027,11006]}}"#,
    )
    .unwrap();
    let mut sham_good = commodity(4, 301091, 1);
    sham_good["resource_num"] = serde_json::json!(1000);
    let mut fragment_good = commodity(4, 100021, 1);
    fragment_good["resource_type"] = serde_json::json!(59010);
    fragment_good["resource_num"] = serde_json::json!(4000);
    std::fs::write(
        data_path.join("activity_shop_template.json"),
        serde_json::json!({ "10027": sham_good, "11006": fragment_good }).to_string(),
    )
    .unwrap();
    crate::support::state::write(
        &state_path,
        serde_json::json!({
            "region": "JP",
            "account_id": 190001,
            "commander_id": profile.commander_id,
            "exercise": {
                "score": 0, "rank": 0, "fight_count": 5, "fight_count_reset_time": 0,
                "flash_target_count": 3, "vanguard_ship_id_list": [], "main_ship_id_list": [], "target_list": []
            },
            "guild_membership": "not_joined",
            "inventory": {"deltas": [
                {"kind": "Item", "id": 59900, "amount": 10000},
                {"kind": "Item", "id": 59010, "amount": 10000}
            ]}
        })
        .to_string(),
    )
    .unwrap();
    let (_server, _unauth, mut auth) =
        common::launch(&snapshot_path, &state_path, Some(&data_path));
    common::login(&mut auth);

    for (index, shop_id, template_id) in [(1, 10027, 301091), (3, 11006, 100021)] {
        common::send(
            &mut auth,
            16201,
            index,
            &Cs16201 {
                r#type: 4,
                id: shop_id,
                count: 1,
            }
            .encode_to_vec(),
        );
        let response = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(response.packet_id, 16202);
        let response = Sc16202::decode(response.payload.as_slice()).unwrap();
        assert_eq!(response.result, 0);
        assert_eq!(
            response.drop_list,
            vec![shokaku::proto::Dropinfo {
                r#type: 4,
                id: template_id,
                number: 1,
            }]
        );
        let push = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(push.packet_id, 12042);
        let ships = Sc12042::decode(push.payload.as_slice()).unwrap().ship_list;
        assert_eq!(ships.len(), 1);
        assert_ne!(ships[0].id, 0);
        assert_eq!(ships[0].template_id, template_id);
    }

    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data_path).unwrap();
}
