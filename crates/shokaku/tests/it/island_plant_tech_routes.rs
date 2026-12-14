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
fn island_plant_tech_routes_persist() {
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
    island.island.public_data.build_list.push(PbIslandBuild {
        id: 101,
        hand_list: vec![
            PbIslandHandArea {
                id: 11,
                state: 1,
                formula_id: 1,
                end_time: 1,
                ..Default::default()
            },
            PbIslandHandArea {
                id: 12,
                state: 1,
                formula_id: 1,
                end_time: 1,
                ..Default::default()
            },
        ],
        ..Default::default()
    });
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["island"]["snapshot"] = serde_json::to_value(island.encode_to_vec()).unwrap();
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(data.join("island_formula.json"), r#"{"1":{"workload":10,"stamina_cost":0,"production_limit":1,"unlock_type":77,"drop_display":[[2,3]]}}"#).unwrap();
    std::fs::write(data.join("island_technology_template.json"), r#"{"10":{"formula_id":1,"island_level":1,"auto_finish":0,"sys_unlock":[],"tech_repeat":[0,0]}}"#).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21511,
        2,
        &Cs21511 {
            build_id: 101,
            area_ids: vec![11],
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21512>(&mut auth).drop_list[0].number, 3);
    common::send(
        &mut auth,
        21516,
        3,
        &Cs21516 {
            build_id: 101,
            slot_list: vec![12],
        }
        .encode_to_vec(),
    );
    assert_eq!(read::<Sc21517>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21520,
        4,
        &Cs21520 { tech_id: 10 }.encode_to_vec(),
    );
    assert_eq!(read::<Sc21521>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21522,
        5,
        &Cs21522 { tech_id: 10 }.encode_to_vec(),
    );
    assert_eq!(read::<Sc21523>(&mut auth).result, 0);
    common::send(
        &mut auth,
        21200,
        6,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let saved: Sc21201 = read(&mut auth);
    assert!(saved.island.public_data.tech.finish_list.contains(&10));
    assert!(saved.island.public_data.ability_list.contains(&77));
    assert_eq!(
        saved
            .island
            .private_data
            .unwrap()
            .item_list
            .iter()
            .find(|x| x.id == 2)
            .unwrap()
            .num,
        3
    );
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
