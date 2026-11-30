use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs21016, Cs21200, Sc21017, Sc21201},
    protocol::read_frame,
};

#[test]
fn island_shop_rejects_before_login_and_without_known_state() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (_server, state_path, mut unauth, mut auth) = common::start(&path, &snapshot);
    let request = Cs21016 { shop_id: 1 }.encode_to_vec();
    common::rejection_or_silence(&mut unauth, 21016, &request);
    common::login(&mut auth);
    common::rejection_or_silence(&mut auth, 21016, &[]);
    common::send(&mut auth, 21016, 42, &request);
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (21017, 42));
    let response = Sc21017::decode(frame.payload.as_slice()).unwrap();
    assert_ne!(response.result, 0);
    assert!(response.shop_info.is_none());
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn island_shop_get_persists_configured_goods_across_restart() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let data = common::gamedata_dir();
    for (name, content) in [
        (
            "island_shop_template.json",
            r#"{"10":{"shop_type":1,"goods_id":[101,102]}}"#,
        ),
        (
            "island_shop_normal_template.json",
            r#"{"10":{"exist_time":"always","unlock":[],"refresh_time":0}}"#,
        ),
        (
            "island_shop_goods.json",
            r#"{"101":{"unlock":[],"time":"always","limited_num":3},"102":{"unlock":[],"time":"always","limited_num":0}}"#,
        ),
    ] {
        std::fs::write(data.join(name), content).unwrap();
    }
    let request = Cs21016 { shop_id: 10 }.encode_to_vec();
    let island_id = snapshot.authenticated_profile(190001).unwrap().commander_id;
    for _ in 0..2 {
        let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
        common::login(&mut auth);
        common::send(&mut auth, 21200, 41, &Cs21200 { island_id }.encode_to_vec());
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(frame.packet_id, 21201);
        let snapshot = Sc21201::decode(frame.payload.as_slice()).unwrap();
        let shops = snapshot.island.private_data.unwrap().shop_list;
        assert_eq!(
            shops
                .iter()
                .find(|shop| shop.id == 10)
                .unwrap()
                .goods_list
                .len(),
            2
        );
        common::send(&mut auth, 21016, 42, &request);
        let frame = read_frame(&mut auth).unwrap().unwrap();
        let response = Sc21017::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(response.result, 0);
        let shop = response.shop_info.unwrap();
        assert_eq!(shop.id, 10);
        assert_eq!(
            shop.goods_list
                .iter()
                .map(|g| (g.id, g.num))
                .collect::<Vec<_>>(),
            [(101, 0), (102, 0)]
        );
        drop(auth);
        drop(server);
    }
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
