use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs21200, Cs21621, Cs21624, Cs21630, PbIslandDressNum, PbIslandDressUser, PbIslandShip,
        Sc21201, Sc21622, Sc21625, Sc21631,
    },
    protocol::read_frame,
};

#[test]
fn island_roles_read_and_follow_survive_restart() {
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
    island
        .island
        .public_data
        .ship_sys
        .ship_list
        .push(PbIslandShip {
            id: 10703,
            ..Default::default()
        });
    island
        .island
        .public_data
        .ship_sys
        .had_dress
        .push(PbIslandDressNum {
            id: 21,
            num: 1,
            read: 0,
            time: 0,
        });
    island
        .island
        .private_data
        .as_mut()
        .unwrap()
        .user_dress
        .had_dress
        .push(PbIslandDressUser {
            id: 11,
            state: 0,
            color: 0,
            color_list: vec![],
        });
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["island"]["snapshot"] = serde_json::to_value(island.encode_to_vec()).unwrap();
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(data.join("island_chara_template.json"), r#"{"10703":{"power":100,"upgrade_level":[10,4],"upgrade_material":[],"upgrade_power":[],"in_task":[42]}}"#).unwrap();
    std::fs::write(
        data.join("island_set.json"),
        r#"{"max_follower_cnt":{"key_value_int":4,"key_value_varchar":""}}"#,
    )
    .unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21621,
        2,
        &Cs21621 { dress_id: vec![11] }.encode_to_vec(),
    );
    assert_eq!(
        Sc21622::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21624,
        3,
        &Cs21624 {
            dress_id: vec![21, 99],
        }
        .encode_to_vec(),
    );
    assert_ne!(
        Sc21625::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21624,
        4,
        &Cs21624 { dress_id: vec![21] }.encode_to_vec(),
    );
    assert_eq!(
        Sc21625::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21630,
        5,
        &Cs21630 {
            ship_id: 10703,
            r#type: 1,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21631::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21630,
        6,
        &Cs21630 {
            ship_id: 10703,
            r#type: 1,
        }
        .encode_to_vec(),
    );
    assert_ne!(
        Sc21631::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    drop(auth);
    drop(server);
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21200,
        7,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let saved =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(saved.island.public_data.ship_sys.had_dress[0].read, 1);
    let private = saved.island.private_data.unwrap();
    assert_eq!(private.user_dress.had_dress[0].state, 1);
    assert_eq!(private.follow_ships, vec![10703]);
    common::send(
        &mut auth,
        21630,
        8,
        &Cs21630 {
            ship_id: 10703,
            r#type: 2,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21631::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
