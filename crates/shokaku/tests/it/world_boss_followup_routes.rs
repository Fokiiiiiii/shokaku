use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn world_boss_followup_routes_cover_hp_check_claim_and_overtime() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["world_boss"] = serde_json::json!({"summon_pt_old": 200});
    crate::support::state::write(&state_path, doc.to_string()).unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(&mut auth, 34501, 11, &Cs34501 { r#type: 0 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (34502, 11));
    assert!(
        Sc34502::decode(response.payload.as_slice())
            .unwrap()
            .self_boss
            .is_none()
    );

    common::send(
        &mut auth,
        34521,
        10,
        &Cs34521 { template_id: 2 }.encode_to_vec(),
    );
    assert_eq!(
        Sc34522::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );

    drop(auth);
    drop(server);
    let (server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(
        &mut auth,
        34521,
        11,
        &Cs34521 { template_id: 1 }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    let duplicate = Sc34522::decode(response.payload.as_slice()).unwrap();
    assert_eq!(duplicate.result, 1);
    assert!(duplicate.boss.is_none());

    common::send(&mut auth, 34501, 12, &Cs34501 { r#type: 0 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    let info = Sc34502::decode(response.payload.as_slice()).unwrap();
    assert_eq!(info.summon_pt_old, 100);
    let boss = info.self_boss.unwrap();
    assert_eq!(boss.template_id, 2);

    common::send(
        &mut auth,
        34505,
        10,
        &Cs34505 { boss_id: boss.id }.encode_to_vec(),
    );
    assert!(
        Sc34506::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .rank_list
            .is_empty()
    );
    common::send(&mut auth, 34509, 10, &Cs34509 { r#type: 2 }.encode_to_vec());
    assert_eq!(
        Sc34510::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        34515,
        12,
        &Cs34515 {
            boss_id: boss.id,
            last_time: Some(boss.last_time),
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc34516::decode(response.payload.as_slice()).unwrap().result,
        0
    );

    common::send(
        &mut auth,
        34517,
        13,
        &Cs34517 {
            boss_id: vec![boss.id],
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    let cache = Sc34518::decode(response.payload.as_slice()).unwrap();
    assert_eq!(cache.list.len(), 1);
    assert_eq!(cache.list[0].hp, 50_000);
    assert_eq!(cache.list[0].rank_count, 0);

    drop(auth);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["world_boss"]["boss"]["hp"] = serde_json::json!(0);
    crate::support::state::write(&state_path, document.to_string()).unwrap();

    let (_server, _, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(
        &mut auth,
        34511,
        14,
        &Cs34511 { boss_id: boss.id }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    let award = Sc34512::decode(response.payload.as_slice()).unwrap();
    assert_eq!(award.result, 0);
    assert_eq!(award.drops.len(), 1);
    assert_eq!(award.drops[0].r#type, 22);
    assert_eq!(award.drops[0].id, 970_702);
    assert_eq!(award.drops[0].number, 100);

    common::send(
        &mut auth,
        34511,
        15,
        &Cs34511 { boss_id: boss.id }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc34512::decode(response.payload.as_slice()).unwrap().result,
        1
    );

    common::send(&mut auth, 34501, 16, &Cs34501 { r#type: 0 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert!(
        Sc34502::decode(response.payload.as_slice())
            .unwrap()
            .self_boss
            .is_none()
    );
    common::send(&mut auth, 34513, 17, &Cs34513 { r#type: 0 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (34514, 17));
    assert_eq!(
        Sc34514::decode(response.payload.as_slice()).unwrap().result,
        0
    );

    drop(auth);
    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(document["world_meta"]["meta_points"]["970702"], 100);
    assert!(document["world_boss"]["boss"].is_null());
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn world_boss_current_template_follows_configured_period() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(std::path::Path::new(&path), &snapshot);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["world_boss"] = serde_json::json!({"summon_pt":100});
    crate::support::state::write(&state_path, document.to_string()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(data.join("world_joint_boss_template.json"),
        r#"{"23":{"state":[[[2020,1,1],[0,0,0]],[[2021,1,1],[0,0,0]]]},"24":{"state":[[[2025,1,1],[0,0,0]],[[2099,1,1],[0,0,0]]]}}"#,
    ).unwrap();
    let (server, _, mut auth) =
        common::launch(std::path::Path::new(&path), &state_path, Some(&data));
    common::login(&mut auth);
    for (template_id, expected) in [(23, 1), (24, 0)] {
        common::send(
            &mut auth,
            34521,
            11,
            &Cs34521 { template_id }.encode_to_vec(),
        );
        let response = read_frame(&mut auth).unwrap().unwrap();
        let activated = Sc34522::decode(response.payload.as_slice()).unwrap();
        assert_eq!(activated.result, expected);
        if expected == 0 {
            assert_eq!(activated.boss.unwrap().template_id, 24);
        }
    }
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
