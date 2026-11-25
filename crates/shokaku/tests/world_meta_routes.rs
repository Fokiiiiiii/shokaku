#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn world_meta_routes_respond_and_persist_world_star_claims() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    document["world_meta"] = serde_json::json!({"meta_points": {"970701": 300}});
    std::fs::write(&state_path, document.to_string()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("world_chapter_colormask.json"),
        r#"{"4":{"target_drop_show":{"1":{"1":1,"2":{"1":2,"2":61001,"3":3}}}}}"#,
    )
    .unwrap();
    std::fs::write(
        data.join("ship_strengthen_meta.json"),
        r#"{"970701":{"type":1,"target":{"1":100,"2":300},"award_display":{"1":{"1":2,"2":61001,"3":1},"2":{"1":2,"2":61002,"3":1}}}}"#,
    )
    .unwrap();
    let (_server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);

    common::send(&mut auth, 33509, 51, &Cs33509 { r#type: 1 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (33510, 51));
    assert_eq!(
        Sc33510::decode(response.payload.as_slice()).unwrap().result,
        0
    );

    let request = Cs33602 {
        list: vec![WorldtargetFetch {
            id: 4,
            star_list: vec![1],
        }],
    };
    common::send(&mut auth, 33602, 52, &request.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    let response_body = Sc33603::decode(response.payload.as_slice()).unwrap();
    assert_eq!((response.packet_id, response.packet_index), (33603, 52));
    assert_eq!(response_body.result, 0);
    assert_eq!(response_body.drops.len(), 1);
    assert_eq!(response_body.drops[0].id, 61001);

    common::send(&mut auth, 33602, 53, &request.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc33603::decode(response.payload.as_slice()).unwrap().result,
        1
    );

    common::send(
        &mut auth,
        34001,
        54,
        &Cs34001 {
            group_id: vec![970701],
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (34002, 54));
    let meta = Sc34002::decode(response.payload.as_slice()).unwrap();
    assert_eq!(meta.meta_ship_list.len(), 1);
    assert_eq!(meta.meta_ship_list[0].group_id, 970701);
    assert_eq!(meta.meta_ship_list[0].pt, 300);

    common::send(
        &mut auth,
        34003,
        55,
        &Cs34003 {
            group_id: 970701,
            target_pt: 300,
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    let award = Sc34004::decode(response.payload.as_slice()).unwrap();
    assert_eq!(award.result, 0);
    assert_eq!(award.drop_list.len(), 2);

    common::send(
        &mut auth,
        34003,
        56,
        &Cs34003 {
            group_id: 970701,
            target_pt: 300,
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        Sc34004::decode(response.payload.as_slice()).unwrap().result,
        1
    );

    let document: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert_eq!(document["world_meta"]["world_claimed_stars"]["4"][0], 1);
    assert_eq!(
        document["world_meta"]["meta_claimed_targets"]["970701"],
        serde_json::json!([100, 300])
    );
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
