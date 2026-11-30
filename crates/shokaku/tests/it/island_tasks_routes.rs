use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn island_tasks_routes_persist_and_reject_repeated_submission() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot_path = common::snapshot_with_activity(&path, 990031, true);
    let base = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let id = base.authenticated_profile(190001).unwrap().commander_id;
    let (server, state_path, _, auth) = common::start(&snapshot_path, &base);
    drop(auth);
    drop(server);
    let data = common::gamedata_dir();
    std::fs::write(data.join("island_task.json"), r#"{"10":{"target_id":[20],"reward_exp":7,"trigger_type":2,"unlock_condition":[],"type":1,"reward_show":[[41,30,2],[8,170008,1]]}}"#).unwrap();
    std::fs::write(
        data.join("island_task_target.json"),
        r#"{"20":{"target_num":1,"type":1,"target_param":[99]}}"#,
    )
    .unwrap();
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
    assert_eq!(
        Sc21033::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .task_list
            .len(),
        1
    );
    common::send(
        &mut auth,
        21034,
        2,
        &Cs21034 { task_id: 10 }.encode_to_vec(),
    );
    assert_eq!(
        Sc21035::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        21036,
        3,
        &Cs21036 {
            task_id: 0,
            target_id: 20,
            target_count: 1,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc21037::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .task_list[0]
            .process_list[0]
            .target_count,
        1
    );
    common::send(
        &mut auth,
        21038,
        4,
        &Cs21038 { task_id: 10 }.encode_to_vec(),
    );
    let submitted =
        Sc21039::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(submitted.result, 0);
    assert!(
        submitted
            .drop_list
            .iter()
            .any(|drop| (drop.r#type, drop.id, drop.number) == (8, 170008, 1))
    );
    common::send(
        &mut auth,
        21038,
        5,
        &Cs21038 { task_id: 10 }.encode_to_vec(),
    );
    assert_ne!(
        Sc21039::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    drop(auth);
    drop(server);
    let (server, _, mut auth) = common::launch(&snapshot_path, &state_path, Some(&data));
    common::login(&mut auth);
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
    assert_eq!(
        activity
            .unwrap()
            .activity_list
            .iter()
            .find(|info| info.id == 990031)
            .unwrap()
            .data1,
        Some(1)
    );
    common::send(
        &mut auth,
        21200,
        6,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let snapshot =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(
        snapshot.island.public_data.task_info.task_id_list_finish,
        vec![10]
    );
    assert_eq!(snapshot.island.private_data.unwrap().item_list[0].num, 2);
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
    std::fs::remove_file(snapshot_path).unwrap();
}

#[test]
fn island_weekly_task_refresh_uses_pair_count_from_setting() {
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
        data.join("island_task.json"),
        r#"{"10":{"target_id":[],"reward_exp":0,"trigger_type":2,"unlock_condition":[],"type":4,"reward_show":[]},"11":{"target_id":[],"reward_exp":0,"trigger_type":2,"unlock_condition":[],"type":4,"reward_show":[]},"12":{"target_id":[],"reward_exp":0,"trigger_type":2,"unlock_condition":[],"type":4,"reward_show":[]}}"#,
    )
    .unwrap();
    std::fs::write(
        data.join("island_set.json"),
        r#"{"task_weekly":{"key_value_int":0,"key_value_varchar":[[1,10],[2,11],[3,12]]}}"#,
    )
    .unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(&mut auth, 21030, 1, &Cs21030 { r#type: 0 }.encode_to_vec());
    let response =
        Sc21031::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    let mut offers = response
        .task_list_random
        .iter()
        .map(|offer| offer.task_id)
        .collect::<Vec<_>>();
    offers.sort_unstable();
    assert_eq!(offers, vec![10, 11, 12]);

    drop(auth);
    drop(server);
    std::fs::remove_dir_all(data).unwrap();
    std::fs::remove_file(state_path).unwrap();
}
