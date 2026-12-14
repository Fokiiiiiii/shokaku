use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn island_order_submit_replace_and_urgent_routes_persist() {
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
        data.join("island_order_list.json"),
        r#"{"1":{"type":1,"unlock_cost":[],"unlock_level":1}}"#,
    )
    .unwrap();
    std::fs::write(
        data.join("island_item_data_template.json"),
        r#"{"10":{"type":1,"group_max":99,"rarity":1,"order_price":10,"tech_id":0},"11":{"type":1,"group_max":99,"rarity":1,"order_price":20,"tech_id":0}}"#,
    )
    .unwrap();
    std::fs::write(
        data.join("island_order_price.json"),
        r#"{"1":{"order_award":[50,150],"order_easy_award":[50,100],"order_award_challenge":[50,200],"order_award_special":[20,300]}}"#,
    )
    .unwrap();
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(
        &mut auth,
        21200,
        1,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let snapshot =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let mut island = snapshot;
    let private = island.island.private_data.as_mut().unwrap();
    private.item_list.push(PbIslandItem { id: 10, num: 20 });
    private.order_system.time_slot_num = 15;
    private.order_system.favor = 99;
    private.order_system.get_favor = vec![1];
    private.order_system.slot_list[0].submit_time = 0;
    private.order_system.slot_list.push(PbIslandOrderSlot {
        id: 3,
        r#type: 1,
        cur_select: 0,
        start_time: 0,
        submit_time: 0,
        position: 3,
        dialog_id: 111001,
        cost: vec![PbIslandItem { id: 10, num: 1 }],
        order_lv: 1,
        view_flag: 0,
    });
    private.order_system.slot_list.push(PbIslandOrderSlot {
        id: 2,
        r#type: 2,
        cur_select: 0,
        start_time: 0,
        submit_time: u32::MAX,
        position: 2,
        dialog_id: 111001,
        cost: vec![PbIslandItem { id: 10, num: 1 }],
        order_lv: 1,
        view_flag: 0,
    });
    document["island"]["snapshot"] = serde_json::to_value(island.encode_to_vec()).unwrap();
    document["island_order_week"] = serde_json::json!(1);
    document
        .as_object_mut()
        .unwrap()
        .remove("island_order_period");
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    drop(auth);
    drop(server);
    let (server, _, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(&mut auth, 21401, 2, &Cs21401 { slot_id: 1 }.encode_to_vec());
    let submitted =
        Sc21402::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(submitted.result, 0);
    assert_eq!(
        (submitted.drop_list[0].id, submitted.drop_list[0].number),
        (1, 150)
    );
    assert!(submitted.slot.submit_time > 0);
    common::send(&mut auth, 21403, 3, &Cs21403 { slot_id: 3 }.encode_to_vec());
    let replaced =
        Sc21404::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(replaced.result, 0);
    assert_eq!(replaced.slot.id, 3);
    assert_ne!(replaced.slot.cost[0].id, 10);
    assert!(replaced.slot.submit_time > 0);
    common::send(&mut auth, 21405, 4, &Cs21405 { slot_id: 2 }.encode_to_vec());
    let urgent =
        Sc21406::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(urgent.result, 0);
    assert_eq!(
        (urgent.drop_list[0].id, urgent.drop_list[0].number),
        (1, 300)
    );
    common::send(
        &mut auth,
        21200,
        5,
        &Cs21200 { island_id: id }.encode_to_vec(),
    );
    let saved =
        Sc21201::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    let private = saved.island.private_data.unwrap();
    assert_eq!(
        private.item_list.iter().find(|x| x.id == 10).unwrap().num,
        4
    );
    assert_eq!(
        private.item_list.iter().find(|x| x.id == 1).unwrap().num,
        450
    );
    assert_eq!(private.order_system.daily_slot_num, 1);
    assert_eq!(private.order_system.time_slot_num, 1);
    assert!((20..100).contains(&private.order_system.favor));
    assert!(private.order_system.get_favor.is_empty());
    drop(auth);
    drop(server);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(data).unwrap();
}
