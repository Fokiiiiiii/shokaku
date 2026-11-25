#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs21200, Cs21609, Sc21201, Sc21610},
    protocol::read_frame,
};

#[test]
fn island_ship_invite_survives_restart_and_rejects_repeat() {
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
    let mut island =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    drop(auth);
    drop(server);
    island.island.public_data.ship_sys.invite_list.push(10703);
    let mut document: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    document["island"]["snapshot"] = serde_json::to_value(island.encode_to_vec()).unwrap();
    std::fs::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(data.join("island_chara_template.json"), r#"{"10703":{"power":100,"upgrade_level":[10,4],"upgrade_material":[[[7,2]]],"upgrade_power":[0,10]}}"#).unwrap();
    for attempt in 0..2 {
        let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
        common::login(&mut auth);
        common::send(
            &mut auth,
            21609,
            2,
            &Cs21609 { ship_id: 10703 }.encode_to_vec(),
        );
        let result =
            Sc21610::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
        assert_eq!(result.result, attempt);
        common::send(
            &mut auth,
            21200,
            3,
            &Cs21200 { island_id: id }.encode_to_vec(),
        );
        let saved =
            Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
        assert!(saved.island.public_data.ship_sys.invite_list.is_empty());
        assert_eq!(saved.island.public_data.ship_sys.ship_list.len(), 1);
        assert_eq!(saved.island.public_data.ship_sys.ship_list[0].id, 10703);
        drop(auth);
        drop(server);
    }
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
