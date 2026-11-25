#[allow(dead_code)]
mod common;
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
        power: 20,
        ..Default::default()
    });
    s.island.public_data.build_list.push(PbIslandBuild {
        id: 101,
        ship_appoint_list: vec![PbIslandShipAppoint {
            id: 10,
            ship_id: 1,
            formula_id: 101,
            max_times: 1,
            start_time: u32::MAX - 1000,
            cost_time_list: vec![100],
            ..Default::default()
        }],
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
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    doc["island"]["snapshot"] = serde_json::to_value(s.encode_to_vec()).unwrap();
    std::fs::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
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
            r#"{"101":{"workload":1000,"stamina_cost":2,"production_limit":12,"commission_cost":[[10,2]]}}"#,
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
