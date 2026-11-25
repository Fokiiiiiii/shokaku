#[allow(dead_code)]
mod common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn island_order_tendency_and_favor_routes_persist() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let base = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, auth) = common::start(&path, &base);
    drop(auth);
    drop(server);
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("island_order_favor.json"),
        r#"{"1":{"exp":0,"award_display":[[41,1,2000]]}}"#,
    )
    .unwrap();
    let (_server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(&mut auth, 21410, 1, &Cs21410 { r#type: 2 }.encode_to_vec());
    let response =
        Sc21411::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    common::send(&mut auth, 21412, 2, &Cs21412 { lv: 1 }.encode_to_vec());
    let response =
        Sc21413::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((response.result, response.drop_list[0].number), (0, 2000));
    common::send(&mut auth, 21412, 3, &Cs21412 { lv: 1 }.encode_to_vec());
    let response =
        Sc21413::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_ne!(response.result, 0);
    common::send(
        &mut auth,
        21200,
        4,
        &Cs21200 { island_id: 190001 }.encode_to_vec(),
    );
    let snapshot =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    let private = snapshot.island.private_data.unwrap();
    assert_eq!(private.order_system.daily_select, 2);
    assert_eq!(private.order_system.get_favor, vec![1]);
    std::fs::remove_dir_all(data).unwrap();
}
