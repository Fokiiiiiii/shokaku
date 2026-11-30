use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn island_extra_routes_submit_achievement_and_fishing() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot_path = common::snapshot_with_activity(&path, 990031, false);
    let base = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let id = base.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, _, auth) = common::start(&snapshot_path, &base);
    drop(auth);
    drop(server);
    let data = common::gamedata_dir();
    std::fs::write(data.join("island_task.json"), r#"{"10":{"target_id":[],"reward_exp":7,"trigger_type":2,"unlock_condition":[],"type":1,"reward_show":[[41,30,2],[8,170008,1]]}}"#).unwrap();
    std::fs::write(data.join("island_achievement.json"), r#"{"11":{"target_type":37,"target_value1":0,"target_num":2,"award":[[41,30,3],[1,14,10]]}}"#).unwrap();
    std::fs::write(data.join("island_fish.json"), r#"{"5001":{"hard":1}}"#).unwrap();
    std::fs::write(data.join("island_fish_point.json"), r#"{"1":{"id":1}}"#).unwrap();
    std::fs::write(
        data.join("item_virtual_data_statistics.json"),
        r#"{"170008":{"virtual_type":101,"link_id":990031}}"#,
    )
    .unwrap();
    std::fs::write(
        data.join("activity_template.json"),
        r#"{"990031":{"type":1}}"#,
    )
    .unwrap();
    let (server, _, mut auth) = common::launch(&snapshot_path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21032,
        1,
        &Cs21032 {
            task_id_list: vec![10],
        }
        .encode_to_vec(),
    );
    let _ = read_frame(&mut auth).unwrap().unwrap();
    common::send(
        &mut auth,
        21041,
        2,
        &Cs21041 { task_ids: vec![10] }.encode_to_vec(),
    );
    let response =
        Sc21042::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(response.drop_list[0].number, 2);
    assert!(
        response
            .drop_list
            .iter()
            .any(|drop| (drop.r#type, drop.id, drop.number) == (8, 170008, 1))
    );
    common::send(&mut auth, 11001, 7, &[8, 1]);
    let mut activity = None;
    loop {
        let frame = read_frame(&mut auth).unwrap().unwrap();
        if frame.packet_id == 11200 {
            activity = Some(Sc11200::decode(frame.payload.as_slice()).unwrap());
        }
        if frame.packet_id == 11002 {
            break;
        }
    }
    assert_eq!(activity.unwrap().activity_list[0].data1, Some(0));
    common::send(
        &mut auth,
        21052,
        3,
        &Cs21052 {
            event_list: vec![PbIslandAchievent {
                event_type: 37,
                event_arg: 0,
                value: 2,
            }],
        }
        .encode_to_vec(),
    );
    common::send(
        &mut auth,
        21050,
        4,
        &Cs21050 { id_list: vec![11] }.encode_to_vec(),
    );
    let response =
        Sc21051::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(response.drop_list.len(), 2);
    common::send(
        &mut auth,
        21050,
        6,
        &Cs21050 { id_list: vec![11] }.encode_to_vec(),
    );
    let response =
        Sc21051::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_ne!(response.result, 0);
    common::send(
        &mut auth,
        21060,
        5,
        &Cs21060 {
            island_id: id,
            point_id: 1,
        }
        .encode_to_vec(),
    );
    let response =
        Sc21061::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(
        (response.result, response.fish_id, response.weight),
        (0, 5001, 900)
    );
    drop(auth);
    drop(server);
    std::fs::remove_dir_all(data).unwrap();
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(snapshot_path).unwrap();
}
