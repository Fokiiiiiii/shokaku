#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn world_boss_extra_routes_complete_formation_activation_and_auto_battle() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);

    common::send(&mut auth, 34501, 11, &Cs34501 { r#type: 0 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    let initial_boss = Sc34502::decode(response.payload.as_slice())
        .unwrap()
        .self_boss
        .unwrap();
    common::send(
        &mut auth,
        34519,
        12,
        &Cs34519 {
            boss_id: initial_boss.id,
            user_id: 190001,
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    let formation = Sc34520::decode(response.payload.as_slice()).unwrap();
    assert_eq!(formation.result, 0);

    drop(auth);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    document["world_boss"]["summon_pt_old"] = serde_json::json!(100);
    std::fs::write(&state_path, document.to_string()).unwrap();

    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(
        &mut auth,
        34521,
        13,
        &Cs34521 { template_id: 1 }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    let activation = Sc34522::decode(response.payload.as_slice()).unwrap();
    assert_eq!(activation.result, 0);
    let boss = activation.boss.unwrap();
    assert_eq!(boss.template_id, 1);

    drop(auth);
    drop(server);
    std::fs::write(&state_path, {
        let mut document: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
        document["world_boss"]["boss"]["fight_count"] = serde_json::json!(1);
        document.to_string()
    })
    .unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);

    common::send(
        &mut auth,
        34523,
        14,
        &Cs34523 { boss_id: boss.id }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    let started = Sc34524::decode(response.payload.as_slice()).unwrap();
    assert_eq!(started.result, 0);
    assert!(started.auto_fight_finish_time > 0);

    drop(auth);
    drop(server);
    std::fs::write(&state_path, {
        let mut document: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
        document["world_boss"]["auto_fight_finish_time"] = serde_json::json!(1);
        document.to_string()
    })
    .unwrap();
    let (_server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);

    common::send(
        &mut auth,
        34525,
        15,
        &Cs34525 { boss_id: boss.id }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    let stopped = Sc34526::decode(response.payload.as_slice()).unwrap();
    assert_eq!(stopped.result, 0);
    assert_eq!(stopped.count, 5);
    assert_eq!(stopped.damage, 50_000);
    assert_eq!(stopped.oil, 100);

    common::send(&mut auth, 34501, 16, &Cs34501 { r#type: 0 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    let boss = Sc34502::decode(response.payload.as_slice())
        .unwrap()
        .self_boss
        .unwrap();
    assert_eq!(boss.hp, 0);
    assert_eq!(boss.fight_count, 6);
    drop(auth);
    std::fs::remove_file(state_path).unwrap();
}
