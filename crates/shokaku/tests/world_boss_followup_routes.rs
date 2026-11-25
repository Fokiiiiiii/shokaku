#[allow(dead_code)]
mod common;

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
    let (server, state_path, _, mut auth) = common::start(&path, &snapshot);
    common::login(&mut auth);

    common::send(&mut auth, 34501, 11, &Cs34501 { r#type: 0 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (34502, 11));
    let boss = Sc34502::decode(response.payload.as_slice())
        .unwrap()
        .self_boss
        .unwrap();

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

    drop(auth);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    document["world_boss"]["boss"]["hp"] = serde_json::json!(0);
    std::fs::write(&state_path, document.to_string()).unwrap();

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
    assert_eq!(award.drops[0].id, 970_701);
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
    let _ = read_frame(&mut auth).unwrap().unwrap();
    common::send(&mut auth, 34513, 17, &Cs34513 { r#type: 0 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (34514, 17));
    assert_eq!(
        Sc34514::decode(response.payload.as_slice()).unwrap().result,
        0
    );

    drop(auth);
    let document: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert_eq!(document["world_meta"]["meta_points"]["970701"], 100);
    assert!(document["world_boss"]["boss"].is_null());
    std::fs::remove_file(state_path).unwrap();
}
