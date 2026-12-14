use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};
fn read<T: Message + Default>(s: &mut std::net::TcpStream) -> T {
    T::decode(read_frame(s).unwrap().unwrap().payload.as_slice()).unwrap()
}
#[test]
fn island_auto_collection_routes_persist() {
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
    let mut s: Sc21201 = read(&mut auth);
    drop(auth);
    drop(server);
    s.island.public_data.ship_sys.ship_list.push(PbIslandShip {
        id: 9,
        power: 24,
        skill_lv: 1,
        break_lv: 2,
        ..Default::default()
    });
    s.island.public_data.build_list.push(PbIslandBuild {
        id: 101,
        ship_appoint_list: vec![PbIslandShipAppoint {
            id: 10,
            ship_id: 9,
            formula_id: 101,
            max_times: 1,
            start_time: u32::MAX - 1000,
            cost_time_list: vec![100],
            ..Default::default()
        }],
        ..Default::default()
    });
    s.island.public_data.build_list.push(PbIslandBuild {
        id: 401,
        build_collect: Some(PbIslandBuildCollect::default()),
        ..Default::default()
    });
    let private = s.island.private_data.as_mut().unwrap();
    private.item_list.extend([
        PbIslandItem { id: 1, num: 100 },
        PbIslandItem { id: 10, num: 10 },
    ]);
    private.collect_sys.collect_item.push(PbIslandCollectItem {
        id: 3,
        had_fragment: vec![2],
    });
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["island"]["snapshot"] = serde_json::to_value(s.encode_to_vec()).unwrap();
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let data = common::gamedata_dir();
    for (name, value) in [
        (
            "island_wild_gather",
            r#"{"1":{"ability_id":0,"activity_id":0,"icon":"IslandProps/item_2606","object_list":[100],"show":1,"auto_parameters":[10,2,4]}}"#,
        ),
        (
            "island_collect_fragment",
            r#"{"2":{"collection_id":3,"task":0,"object_list":[101],"show":1}}"#,
        ),
        (
            "island_formula",
            r#"{"101":{"workload":1000,"stamina_cost":12,"production_limit":12,"commission_cost":[[10,2]]}}"#,
        ),
        (
            "island_chara_template",
            r#"{"9":{"power":100,"upgrade_level":[10,1],"upgrade_material":[],"upgrade_power":[0,10],"skill_id":1,"skill_unlock":2}}"#,
        ),
        ("island_chara_skill", r#"{"1":{"skill_effect":[[10170]]}}"#),
        (
            "island_buff_template",
            r#"{"10170":{"buff_type":103,"type_use":[[101],3]}}"#,
        ),
        (
            "island_set",
            r#"{"mining_default_slot":{"key_value_int":0,"key_value_varchar":[[401,[2001,2002]]]}}"#,
        ),
        ("island_production_place", r#"{"401":{"unlock_type":0}}"#),
        (
            "island_production_slot",
            r#"{"2001":{"place":401,"formula":[101]},"2002":{"place":401,"formula":[101]}}"#,
        ),
    ] {
        std::fs::write(data.join(format!("{name}.json")), value).unwrap();
    }
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21533,
        2,
        &Cs21533 { collect_id: 3 }.encode_to_vec(),
    );
    assert_eq!(read::<Sc21534>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21537,
        3,
        &Cs21537 {
            build_id: 101,
            area_id: 10,
            add_num: 2,
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21538>(&mut auth).cost_time_list, vec![100, 100]);
    common::send(
        &mut auth,
        21200,
        31,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let snapshot: Sc21201 = read(&mut auth);
    assert_eq!(
        snapshot
            .island
            .public_data
            .ship_sys
            .ship_list
            .iter()
            .find(|ship| ship.id == 9)
            .unwrap()
            .power,
        2
    );
    let mine = snapshot
        .island
        .public_data
        .build_list
        .iter()
        .find(|row| row.id == 401)
        .unwrap();
    assert_eq!(
        mine.build_collect.as_ref().unwrap().collect_list,
        [2001, 2002]
    );
    common::send(
        &mut auth,
        21507,
        32,
        &Cs21507 {
            r#type: 1,
            build_id: 401,
            area_id: 2001,
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21508>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21539,
        33,
        &Cs21539 {
            r#type: 1,
            ship_list: vec![9],
        }
        .encode_to_vec(),
    );
    let mining: Sc21540 = read(&mut auth);
    assert_eq!(mining.result, 0);
    assert_eq!(mining.build_refresh[0].build_id, 401);
    common::send(&mut auth, 21541, 4, &Cs21541 { r#type: 2 }.encode_to_vec());
    assert_eq!(read::<Sc21542>(&mut auth).gather_list[0].state, 0);
    common::send(
        &mut auth,
        21539,
        5,
        &Cs21539 {
            r#type: 2,
            ship_list: vec![9],
        }
        .encode_to_vec(),
    );
    let result: Sc21540 = read(&mut auth);
    assert_eq!(result.gather_list, vec![1]);
    assert_eq!(result.cost_gold, 10);
    drop(auth);
    drop(server);
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(&mut auth, 21541, 6, &Cs21541 { r#type: 2 }.encode_to_vec());
    assert_eq!(read::<Sc21542>(&mut auth).gather_list[0].state, 1);
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
