use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs26106, Cs26108, Cs26150, Cs26152, Sc26107, Sc26109, Sc26151, Sc26153, SelectInfo},
    protocol::read_frame,
};

#[test]
fn activity_nodes_and_prize_shop_complete_client_flow() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let state_path =
        crate::support::temp_dir().join(format!("mini-game-shop-{}.json", std::process::id()));
    let data_path =
        crate::support::temp_dir().join(format!("mini-game-shop-data-{}", std::process::id()));
    std::fs::create_dir_all(&data_path).unwrap();
    for (name, content) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        (
            "activity_map_event_list",
            r#"{"1001":{"event_id":1001,"refresh":0},"1002":{"event_id":1002,"refresh":1}}"#,
        ),
        (
            "gameroom_shop_template",
            r#"{"7":{"goods_purchase_limit":2,"type":2,"price":10,"num":1,"month_re":1,"goods_rarity":2,"goods_name":"test","goods_icon":"","goods_type":2,"id":7,"drop_type":2,"order":1,"goods":[3001,3002],"time":[[[2020,1,1],[0,0,0]],[[2030,1,1],[23,59,59]]],"limit_args":[]}}"#,
        ),
    ] {
        std::fs::write(data_path.join(format!("{name}.json")), content).unwrap();
    }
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
            "inventory": {"deltas": [{"kind": "Resource", "id": 12, "amount": 100}]}
        })
        .to_string(),
    )
    .unwrap();
    let (_server, mut unauth, mut auth) =
        common::launch(&snapshot_path, &state_path, Some(&data_path));
    common::rejection_or_silence(&mut unauth, 26106, &Cs26106 { act_id: 1 }.encode_to_vec());
    common::login(&mut auth);

    common::send(&mut auth, 26106, 1, &Cs26106 { act_id: 1 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(Sc26107::decode(response.payload.as_slice()).unwrap().ret, 0);

    common::send(&mut auth, 26108, 2, &Cs26108 { act_id: 1 }.encode_to_vec());
    let nodes =
        Sc26109::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(nodes.ret, 0);
    assert_eq!(nodes.node_list.len(), 2);
    assert_eq!(nodes.node_list[0].is_new, 1);

    common::send(&mut auth, 26150, 3, &Cs26150 { r#type: 1 }.encode_to_vec());
    let shop = Sc26151::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(shop.goods.len(), 1);
    assert_eq!((shop.goods[0].id, shop.goods[0].count), (7, 0));
    assert!(shop.next_flash_time > 0);

    common::send(
        &mut auth,
        26152,
        4,
        &Cs26152 {
            goodsid: 7,
            selected: vec![SelectInfo { id: 3001, num: 1 }],
        }
        .encode_to_vec(),
    );
    let bought =
        Sc26153::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(bought.result, 0);
    assert_eq!(
        (
            bought.drop_list[0].r#type,
            bought.drop_list[0].id,
            bought.drop_list[0].number
        ),
        (2, 3001, 1)
    );

    common::send(&mut auth, 26150, 5, &Cs26150 { r#type: 1 }.encode_to_vec());
    let shop = Sc26151::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(shop.goods[0].count, 1);

    let state: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(state["mini_game_shop"]["purchases"]["7"]["count"], 1);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data_path).unwrap();
}
