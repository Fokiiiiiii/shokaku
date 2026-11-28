#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs21200, Cs23005, Cs23025, Cs23027, Cs23029, Cs23103, PbGameTypeShip, Sc21201, Sc23026,
        Sc23028, Sc23030, Sc23104,
    },
    protocol::read_frame,
};

#[test]
fn playroom_rank_load_view_dress_and_cheater_operations_routes() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let commander = snapshot.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, _, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);
    common::send(
        &mut auth,
        23005,
        1,
        &Cs23005 {
            r#type: 1,
            game_type: 101,
        }
        .encode_to_vec(),
    );
    let _ = read_frame(&mut auth).unwrap().unwrap();

    common::send(
        &mut auth,
        23025,
        2,
        &Cs23025 { game_type: 101 }.encode_to_vec(),
    );
    assert!(
        Sc23026::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .rank_list
            .is_empty()
    );

    common::send(
        &mut auth,
        23027,
        3,
        &Cs23027 { progress: 100 }.encode_to_vec(),
    );
    assert_eq!(
        Sc23028::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );

    common::send(
        &mut auth,
        23029,
        4,
        &Cs23029 {
            r#type: 1,
            game_type: 101,
            ship_id: 0,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc23030::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );

    common::send(
        &mut auth,
        21200,
        5,
        &Cs21200 {
            island_id: commander,
        }
        .encode_to_vec(),
    );
    let island =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(
        island.island.public_data.ship_sys.game_ship_list,
        [PbGameTypeShip {
            game_type: 101,
            ship_id: 0,
        }]
    );

    common::send(
        &mut auth,
        23103,
        6,
        &Cs23103 {
            r#type: 1,
            arg_list: vec![4, 9],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc23104::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        23103,
        7,
        &Cs23103 {
            r#type: 2,
            arg_list: vec![4],
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc23104::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        shokaku::minigame::playroom_extended::RESULT_INVALID
    );
    let document: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert_eq!(
        document["cheater_tavern"]["operations"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    drop(auth);
    drop(server);
}
