use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

fn read<T: Message + Default>(stream: &mut std::net::TcpStream) -> T {
    T::decode(read_frame(stream).unwrap().unwrap().payload.as_slice()).unwrap()
}

#[test]
fn island_use_item_consumes_only_owned_gifts_and_saves_the_remaining_count() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let base = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = base.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, _, mut auth) = common::start(&path, &base);
    common::login(&mut auth);
    common::send(
        &mut auth,
        21200,
        1,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let mut island: Sc21201 = read(&mut auth);
    drop((auth, server));
    island.island.private_data.as_mut().unwrap().item_list = vec![
        PbIslandItem { id: 13, num: 3 },
        PbIslandItem { id: 14, num: 1 },
    ];
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["island"]["snapshot"] = serde_json::to_value(island.encode_to_vec()).unwrap();
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("island_item_data_template.json"),
        r#"{"13":{"type":1,"group_max":0,"rarity":1,"usage":"usage_island_gift"},"14":{"type":1,"group_max":0,"rarity":1}}"#,
    )
    .unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    for (index, id, count, result) in [(2, 13, 2, 0), (3, 13, 2, 1), (4, 14, 1, 1)] {
        common::send(
            &mut auth,
            21026,
            index,
            &Cs21026 {
                id,
                count,
                arg: Vec::new(),
            }
            .encode_to_vec(),
        );
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!((frame.packet_id, frame.packet_index), (21027, index));
        let response = Sc21027::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(response.result, result);
        assert!(response.drop_list.is_empty() && response.ship_list.is_empty());
    }
    drop((auth, server));
    let doc: shokaku::player::document::PlayerDocument =
        serde_json::from_slice(&crate::support::state::read(state_path).unwrap()).unwrap();
    let saved = Sc21201::decode(doc.island.unwrap().snapshot.as_slice()).unwrap();
    assert_eq!(
        saved.island.private_data.unwrap().item_list,
        [
            PbIslandItem { id: 13, num: 1 },
            PbIslandItem { id: 14, num: 1 }
        ],
    );
}

#[test]
fn island_ship_care_routes_persist() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let base = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = base.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, _, mut auth) = common::start(&path, &base);
    common::login(&mut auth);
    common::send(
        &mut auth,
        21200,
        1,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let mut island: Sc21201 = read(&mut auth);
    drop(auth);
    drop(server);
    island
        .island
        .public_data
        .ship_sys
        .ship_list
        .push(PbIslandShip {
            id: 7,
            lv: 1,
            break_lv: 1,
            skill_lv: 1,
            power: 50,
            ..Default::default()
        });
    island.island.private_data.as_mut().unwrap().item_list = vec![
        PbIslandItem { id: 11, num: 1 },
        PbIslandItem { id: 12, num: 1 },
        PbIslandItem { id: 13, num: 1 },
        PbIslandItem { id: 14, num: 2 },
    ];
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["island"]["snapshot"] = serde_json::to_value(island.encode_to_vec()).unwrap();
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(data.join("island_chara_template.json"), r#"{"7":{"power":100,"upgrade_level":[2,4],"upgrade_material":[],"upgrade_power":[0],"att_item":[[11]],"extra_max":[[1,[10,20]]],"skill_id":1,"skill_unlock":1,"gift_id":[13]}}"#).unwrap();
    std::fs::write(data.join("island_item_data_template.json"), r#"{"11":{"type":1,"group_max":0,"rarity":1,"usage_arg":"4"},"12":{"type":5,"group_max":0,"rarity":1,"usage_arg":"100"},"13":{"type":1,"group_max":0,"rarity":1,"usage":"usage_island_gift","usage_arg":[[10,[]],[30,[9]]]},"14":{"type":1,"group_max":0,"rarity":1}}"#).unwrap();
    std::fs::write(
        data.join("island_chara_level.json"),
        r#"{"1":{"level_up_exp":100}}"#,
    )
    .unwrap();
    std::fs::write(
        data.join("island_chara_skill.json"),
        r#"{"1":{"material":[[[14,2]],[[14,4]]],"skill_effect":[[1],[2],[3]]}}"#,
    )
    .unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21605,
        2,
        &Cs21605 {
            ship_id: 7,
            r#type: 1,
            item_list: vec![PbIslandItem { id: 11, num: 1 }],
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21606>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21607,
        3,
        &Cs21607 {
            ship_id: 7,
            item_list: vec![PbIslandItem { id: 12, num: 1 }],
        }
        .encode_to_vec(),
    );
    let response: Sc21608 = read(&mut auth);
    assert_eq!((response.result, response.add_exp), (0, 100));
    common::send(&mut auth, 21611, 4, &Cs21611 { ship_id: 7 }.encode_to_vec());
    assert_eq!(read::<Sc21612>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21613,
        5,
        &Cs21613 {
            ship_id: 7,
            gift_id: 13,
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21614>(&mut auth).result, 0);
    drop(auth);
    drop(server);
    let (_server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21200,
        6,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let saved: Sc21201 = read(&mut auth);
    let ship = saved
        .island
        .public_data
        .ship_sys
        .ship_list
        .iter()
        .find(|ship| ship.id == 7)
        .unwrap();
    assert_eq!(
        (
            ship.lv,
            ship.skill_lv,
            ship.power,
            ship.extra_attr_list[0].value,
            ship.buff_list[0].id
        ),
        (2, 2, 80, 4, 9)
    );
    assert!(
        saved
            .island
            .private_data
            .unwrap()
            .item_list
            .iter()
            .all(|item| item.num == 0)
    );
    std::fs::remove_dir_all(data).unwrap();
}
