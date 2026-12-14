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
fn island_production_routes_persist() {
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
            id: 10110,
            break_lv: 2,
            lv: 1,
            power: 108,
            ..Default::default()
        });
    island.island.public_data.build_list.push(PbIslandBuild {
        id: 101,
        appoint_list: vec![
            PbIslandAppointArea {
                id: 10,
                ..Default::default()
            },
            PbIslandAppointArea {
                id: 14,
                part_list: vec![3],
                ..Default::default()
            },
        ],
        hand_list: vec![PbIslandHandArea {
            id: 11,
            ..Default::default()
        }],
        build_collect: Some(PbIslandBuildCollect {
            collect_list: vec![12],
            ..Default::default()
        }),
        ship_appoint_list: vec![
            PbIslandShipAppoint {
                id: 10,
                ship_id: 1,
                formula_id: 101001,
                max_times: 2,
                start_time: 1,
                cost_time_list: vec![1, 1],
                times_extra: vec![
                    PbIslandPartEffect {
                        num: 1,
                        main_extra: 2,
                        ..Default::default()
                    };
                    2
                ],
                ..Default::default()
            },
            PbIslandShipAppoint {
                id: 13,
                ship_id: 10110,
                formula_id: 101001,
                max_times: 1,
                start_time: u32::MAX - 1000,
                cost_time_list: vec![1],
                ..Default::default()
            },
        ],
        ..Default::default()
    });
    island
        .island
        .private_data
        .as_mut()
        .unwrap()
        .item_list
        .push(PbIslandItem { id: 1000, num: 5 });
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["island"]["snapshot"] = serde_json::to_value(island.encode_to_vec()).unwrap();
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("island_ranch_animal.json"),
        r#"{"3":{"slot_id":14,"unlock":15003,"efficiency_gains_num":2}}"#,
    )
    .unwrap();
    std::fs::write(data.join("island_chara_template.json"),
        r#"{"10110":{"power":100,"upgrade_level":[10,1],"upgrade_material":[],"upgrade_power":[0,10]}}"#).unwrap();
    std::fs::write(data.join("island_production_slot.json"), r#"{"10":{"place":101,"formula":[101001]},"11":{"place":101,"formula":[101001]},"12":{"place":101,"formula":[101001]},"14":{"place":101,"formula":[101015]}}"#).unwrap();
    std::fs::write(data.join("island_formula.json"), r#"{"101001":{"workload":1000,"stamina_cost":2,"production_limit":12,"cost":[[1000,1]],"commission_product":[[2000,10]],"drop_display":[[2000,3]]},"101015":{"workload":0,"stamina_cost":2,"production_limit":2,"commission_product":[[2600,4]]}}"#).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21509,
        2,
        &Cs21509 {
            build_id: 101,
            slot_list: vec![11],
            formula_id: 101001,
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21510>(&mut auth).hand_list.len(), 1);
    common::send(
        &mut auth,
        21507,
        3,
        &Cs21507 {
            r#type: 1,
            build_id: 101,
            area_id: 12,
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21508>(&mut auth).drop_list[0].number, 3);
    common::send(
        &mut auth,
        21503,
        31,
        &Cs21503 {
            build_id: 101,
            area_id: 13,
        }
        .encode_to_vec(),
    );
    let stopped: Sc21504 = read(&mut auth);
    assert_eq!(
        (stopped.result, stopped.cur_energy, stopped.return_num),
        (0, 110, 1)
    );
    common::send(
        &mut auth,
        21503,
        4,
        &Cs21503 {
            build_id: 101,
            area_id: 10,
        }
        .encode_to_vec(),
    );
    let finished = read::<Sc21504>(&mut auth);
    assert_eq!(finished.award[0].main_num, 4);
    common::send(
        &mut auth,
        21505,
        5,
        &Cs21505 {
            r#type: 2,
            build_id: 101,
            area_id: 10,
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21506>(&mut auth).drop_list[0].number, 24);
    common::send(
        &mut auth,
        21501,
        51,
        &Cs21501 {
            build_id: 101,
            area_id: 14,
            ship_id: 1,
            formula_id: 101015,
            num: 2,
        }
        .encode_to_vec(),
    );
    let started: Sc21502 = read(&mut auth);
    assert_eq!(started.result, 0);
    assert_eq!(
        started
            .ship_appoint
            .times_extra
            .iter()
            .map(|row| row.main_extra)
            .collect::<Vec<_>>(),
        [2, 2]
    );
    common::send(
        &mut auth,
        21505,
        52,
        &Cs21505 {
            r#type: 1,
            build_id: 101,
            area_id: 14,
        }
        .encode_to_vec(),
    );
    let awarded: Sc21506 = read(&mut auth);
    assert_eq!((awarded.result, awarded.drop_list[0].number), (0, 12));
    common::send(
        &mut auth,
        21200,
        6,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let snapshot: Sc21201 = read(&mut auth);
    assert_eq!(
        snapshot
            .island
            .private_data
            .unwrap()
            .item_list
            .iter()
            .find(|x| x.id == 2000)
            .unwrap()
            .num,
        27
    );
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
