#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn island_fishing_exchange_and_entry_flow() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let base = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let id = base.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, _, auth) = common::start(&path, &base);
    drop(auth);
    drop(server);
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("island_fish.json"),
        r#"{"5001":{"hard":1,"item_id":5001}}"#,
    )
    .unwrap();
    std::fs::write(data.join("island_fish_point.json"), r#"{"1":{"id":1}}"#).unwrap();
    std::fs::write(
        data.join("island_item_data_template.json"),
        r#"{"10":{"type":2,"group_max":0,"rarity":1,"usage":"usage_fish"}}"#,
    )
    .unwrap();
    std::fs::write(
        data.join("island_exchange_template.json"),
        r#"{"2":{"origin_item":5001,"target_item":2521,"target_num":4}}"#,
    )
    .unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21202,
        1,
        &Cs21202 {
            island_id: id,
            code: Some("0".into()),
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21203::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21064,
        2,
        &Cs21064 { bait_id: 10 }.encode_to_vec(),
    );
    assert_eq!(
        Sc21065::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21060,
        3,
        &Cs21060 {
            island_id: id,
            point_id: 1,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21061::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21062,
        4,
        &Cs21062 {
            island_id: id,
            point_id: 1,
            end_result: 3,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21063::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21066,
        5,
        &Cs21066 {
            makes: vec![PbIslandMake { make_id: 2, num: 1 }],
        }
        .encode_to_vec(),
    );
    let response =
        Sc21067::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(
        (response.drop_list[0].id, response.drop_list[0].number),
        (2521, 4)
    );
    common::send(
        &mut auth,
        21200,
        6,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let response =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    let private = response.island.private_data.unwrap();
    assert_eq!(private.fish_sys.old_bait, 10);
    assert_eq!(private.fish_sys.fish_weight[0].fish_id, 5001);
    assert!(
        private
            .item_list
            .iter()
            .any(|item| item.id == 2521 && item.num == 4)
    );
    drop(auth);
    drop(server);
    std::fs::remove_dir_all(data).unwrap();
}
