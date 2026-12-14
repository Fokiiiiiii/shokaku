use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};
use std::net::TcpStream;

fn request<R: Message + Default>(stream: &mut TcpStream, id: u16, message: impl Message) -> R {
    common::send(stream, id, 1, &message.encode_to_vec());
    let reply = read_frame(stream).unwrap().unwrap();
    assert_eq!((reply.packet_id, reply.packet_index), (id + 1, 1));
    R::decode(reply.payload.as_slice()).unwrap()
}

#[test]
fn island_purchase_unlocks_item_book_and_preserves_collection_history() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let login = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = login.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, _, _) = common::start(&path, &login);
    drop(server);
    let data = common::gamedata_dir();
    for (file, json) in [
        (
            "island_shop_template",
            r#"{"10":{"shop_type":1,"goods_id":[101]}}"#,
        ),
        ("island_season", r#"{"1":{"time":"always","shop_id":[10]}}"#),
        (
            "island_set",
            r#"{"season_now":{"key_value_int":1,"key_value_varchar":""}}"#,
        ),
        (
            "island_shop_normal_template",
            r#"{"10":{"exist_time":"always","unlock":[],"refresh_time":0}}"#,
        ),
        (
            "island_shop_goods",
            r#"{"101":{"time":"always","limited_num":0,"resource_consume":[41,1000,10],"items":[[41,1000,60]]}}"#,
        ),
        (
            "island_illustrated_guide",
            r#"{"31":{"type":3,"unlock_id":1000,"collect_add":20,"collect_star":[[30,10],[100,10]]}}"#,
        ),
    ] {
        std::fs::write(data.join(format!("{file}.json")), json).unwrap();
    }
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let seed = PbIslandItem { id: 1000, num: 10 };
    let island = Sc21201 {
        island: PbIsland {
            public_data: PbIslandPublic {
                id,
                level: 1,
                storage_level: 1,
                agora_level: 1,
                ..Default::default()
            },
            private_data: Some(PbIslandPrivate {
                item_list: vec![seed],
                ..Default::default()
            }),
        },
        ..Default::default()
    };
    doc["island"] = serde_json::json!({ "snapshot": island.encode_to_vec() });
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    let purchase = Cs21018 {
        goods_list: vec![Kvdata2 {
            key: 10,
            value1: 101,
            value2: 1,
        }],
    };
    for _ in 0..2 {
        let bought: Sc21019 = request(&mut auth, 21018, purchase.clone());
        assert_eq!(bought.result, 0);
        let push = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!((push.packet_id, push.packet_index), (21342, 0));
        assert_eq!(
            Sc21342::decode(push.payload.as_slice()).unwrap().item_list,
            [PbIslandItem { id: 1000, num: 60 }]
        );
    }
    let unlocked: Sc21344 = request(&mut auth, 21343, Cs21343 { book_ids: vec![31] });
    assert_eq!(unlocked.result, 0);
    drop(auth);
    drop(server);

    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    let saved: Sc21201 = request(&mut auth, 21200, Cs21200 { island_id: id });
    let private = saved.island.private_data.unwrap();
    assert_eq!(private.item_list, [PbIslandItem { id: 1000, num: 110 }]);
    assert_eq!(
        private.view_book.item_list,
        [PbIslandItem { id: 1000, num: 120 }]
    );
    assert_eq!(private.view_book.book_list, [31]);
    let points: Sc21346 = request(&mut auth, 21345, Cs21345 { book_ids: vec![31] });
    assert_eq!(points.result, 0);
    assert_eq!(
        points.collect_list[0].star_list,
        [
            PbLvCollect { lv: 30, value: 10 },
            PbLvCollect { lv: 100, value: 10 }
        ]
    );
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}

#[test]
fn island_login_achievement_claim_uses_persisted_days() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let login = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = login.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, _, mut auth) = common::start(&path, &login);
    common::login(&mut auth);
    let mut island: Sc21201 = request(&mut auth, 21200, Cs21200 { island_id: id });
    let events = &mut island
        .island
        .private_data
        .as_mut()
        .unwrap()
        .achievement_sys
        .achieve_list;
    assert_eq!(events[0].value, 1);
    events[0].value = 14;
    drop(auth);
    drop(server);
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("island_achievement.json"),
        r#"{"1011":{"target_type":13,"target_value1":0,"target_num":15,"award":[[45,10421,1]]}}"#,
    )
    .unwrap();
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["island"]["snapshot"] = serde_json::to_value(island.encode_to_vec()).unwrap();
    let today = doc["island_login_day"].as_u64().unwrap();
    doc["island_login_day"] = (today - 86_400 * 3).into();
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    let early: Sc21051 = request(
        &mut auth,
        21050,
        Cs21050 {
            id_list: vec![1011],
        },
    );
    assert_ne!(early.result, 0);
    for _ in 0..2 {
        let island: Sc21201 = request(&mut auth, 21200, Cs21200 { island_id: id });
        assert_eq!(
            island
                .island
                .private_data
                .unwrap()
                .achievement_sys
                .achieve_list[0]
                .value,
            15
        );
    }
    let award: Sc21051 = request(
        &mut auth,
        21050,
        Cs21050 {
            id_list: vec![1011],
        },
    );
    assert_eq!(award.result, 0);
    assert_eq!(award.drop_list[0].id, 10421);
    let repeat: Sc21051 = request(
        &mut auth,
        21050,
        Cs21050 {
            id_list: vec![1011],
        },
    );
    assert_ne!(repeat.result, 0);
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}

#[test]
fn island_unlock_purchase_and_season_rank_survive_restart() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let login = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = login.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, _, mut auth) = common::start(&path, &login);
    common::login(&mut auth);
    let mut island: Sc21201 = request(&mut auth, 21200, Cs21200 { island_id: id });
    drop(auth);
    drop(server);
    let private = island.island.private_data.as_mut().unwrap();
    private.item_list.push(PbIslandItem { id: 1, num: 30 });
    private.season.pt = 27;
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["island"]["snapshot"] = serde_json::to_value(island.encode_to_vec()).unwrap();
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let data = common::gamedata_dir();
    for (file, json) in [
        (
            "island_production_place",
            r#"{"101":{"unlock_type":2},"501":{"unlock_type":1}}"#,
        ),
        (
            "island_production_slot",
            r#"{"1":{"place":101,"type":1},"2":{"place":501,"type":9}}"#,
        ),
        (
            "island_ability_template",
            r#"{"311":{"type":2,"effect":501}}"#,
        ),
        (
            "island_technology_template",
            r#"{"10":{"formula_id":11,"island_level":1,"auto_finish":1}}"#,
        ),
        (
            "island_formula",
            r#"{"11":{"unlock_type":311,"workload":10,"stamina_cost":0,"production_limit":1}}"#,
        ),
        (
            "island_shop_template",
            r#"{"10":{"shop_type":1,"goods_id":[10000,10001,10002]}}"#,
        ),
        (
            "island_shop_normal_template",
            r#"{"10":{"exist_time":"always","unlock":[],"refresh_time":0}}"#,
        ),
        (
            "island_dress_template",
            r#"{"1020001":{"belongto":1,"type":1,"related_dress":0}}"#,
        ),
        (
            "item_virtual_data_statistics",
            r#"{"170008":{"virtual_type":101,"link_id":990031}}"#,
        ),
        (
            "island_shop_goods",
            r#"{"10000":{"time":"always","limited_num":1,"resource_consume":[41,1,10],"items":[[46,1020001,1]]},"10001":{"time":"always","limited_num":1,"resource_consume":[41,1,3],"items":[[51,2001,1]]},"10002":{"time":"always","limited_num":1,"resource_consume":[41,1,2],"items":[[8,170008,1]]}}"#,
        ),
    ] {
        std::fs::write(data.join(format!("{file}.json")), json).unwrap();
    }
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    let before: Sc21201 = request(&mut auth, 21200, Cs21200 { island_id: id });
    assert!(
        before
            .island
            .public_data
            .build_list
            .iter()
            .any(|b| b.id == 101 && b.hand_list[0].id == 1)
    );
    assert!(
        !before
            .island
            .public_data
            .build_list
            .iter()
            .any(|b| b.id == 501)
    );
    let unlock: Sc21521 = request(&mut auth, 21520, Cs21520 { tech_id: 10 });
    assert_eq!(unlock.result, 0);
    let push = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((push.packet_id, push.packet_index), (21519, 0));
    let building = Sc21519::decode(push.payload.as_slice()).unwrap().build;
    assert_eq!((building.id, building.appoint_list[0].id), (501, 2));

    let shop: Sc21017 = request(&mut auth, 21016, Cs21016 { shop_id: 10 });
    assert_eq!(shop.result, 0);
    let good = |id| Kvdata2 {
        key: 10,
        value1: id,
        value2: 1,
    };
    let failure: Sc21019 = request(
        &mut auth,
        21018,
        Cs21018 {
            goods_list: vec![good(10000), good(10000)],
        },
    );
    assert_ne!(failure.result, 0);
    let bought: Sc21019 = request(
        &mut auth,
        21018,
        Cs21018 {
            goods_list: vec![good(10000), good(10001), good(10002)],
        },
    );
    assert_eq!(bought.result, 0);
    assert_eq!(
        bought
            .drop_list
            .iter()
            .map(|d| (d.r#type, d.id))
            .collect::<Vec<_>>(),
        [(46, 1020001), (51, 2001), (8, 170008)]
    );
    drop(auth);
    drop(server);

    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    let saved: Sc21201 = request(&mut auth, 21200, Cs21200 { island_id: id });
    assert!(saved.island.public_data.build_list.contains(&building));
    let private = saved.island.private_data.unwrap();
    assert_eq!(private.item_list, vec![PbIslandItem { id: 1, num: 15 }]);
    assert!(
        private
            .user_dress
            .had_dress
            .iter()
            .any(|row| row.id == 1020001)
    );
    assert_eq!(private.action_list, [2001]);
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let player: shokaku::player::document::PlayerDocument =
        serde_json::from_value(doc.clone()).unwrap();
    assert_eq!(player.activity_points(990031), 1);
    let page: Sc18202 = request(
        &mut auth,
        18201,
        Cs18201 {
            page: 1,
            r#type: 11,
            act_id: Some(5),
        },
    );
    assert_eq!(page.list.len(), 1);
    assert_eq!((page.list[0].user_id, page.list[0].point), (id, 27));
    let own: Sc18204 = request(
        &mut auth,
        18203,
        Cs18203 {
            r#type: 11,
            act_id: Some(5),
        },
    );
    assert_eq!((own.rank, own.point), (1, 27));
    let unknown: Sc18204 = request(
        &mut auth,
        18203,
        Cs18203 {
            r#type: 11,
            act_id: Some(6),
        },
    );
    assert_eq!((unknown.rank, unknown.point), (0, 0));
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
