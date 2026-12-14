use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs11710, Cs11722, Sc11711, Sc11723},
    protocol::read_frame,
};

#[test]
fn tcp_instagram_unlock_uses_time_and_restores_topics() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let root = crate::support::temp_dir().join(format!(
        "shokaku-instagram-unlock-test-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&root).unwrap();
    let state = root.join("state.json");
    let built_ship = shokaku_core::proto::Shipinfo {
        id: 70213,
        template_id: 702132,
        ..Default::default()
    };
    crate::support::state::write(&state, serde_json::json!({"region":"JP", "account_id":190001, "commander_id":profile.commander_id, "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]}, "guild_membership":"not_joined", "ship_advancement":{"70213": built_ship.encode_to_vec()}}).to_string()).unwrap();
    for (name, data) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_data_template", r#"{"702132":{"group_type":70213}}"#),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        (
            "activity_ins_chat_group",
            r#"{"1":{"ship_group":11,"trigger_type":3,"trigger_param":[[[2019,10,31],[21,0,0]]]},"2":{"ship_group":11,"trigger_type":3,"trigger_param":[[[2099,1,1],[0,0,0]]]},"427":{"ship_group":70213,"trigger_type":1}}"#,
        ),
    ] {
        std::fs::write(root.join(format!("{name}.json")), data).unwrap();
    }
    let (_server, mut unauth, mut auth) = common::launch(&path, &state, Some(&root));
    common::login(&mut auth);
    let request = Cs11722 {
        chat_group_id_list: vec![1, 1, 2, 999, 427],
    }
    .encode_to_vec();
    common::rejection_or_silence(&mut unauth, 11722, &request);
    common::send(&mut auth, 11722, 42, &request);
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let response = Sc11723::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(response.result_list, [0, 1, 1, 1, 0]);
    assert!(response.op_time > 0);
    common::send(&mut auth, 11710, 43, &Cs11710 { r#type: 0 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let chat = Sc11711::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(chat.groups.len(), 2);
    assert_eq!((chat.groups[0].id, chat.groups[0].cur_chat_group), (11, 1));
    assert_eq!(
        (
            chat.groups[0].chat_group_list[0].id,
            chat.groups[0].chat_group_list[0].op_time
        ),
        (1, response.op_time)
    );
    drop(auth);
    drop(unauth);
    drop(_server);
    let (_server, _unauth, mut auth) = common::launch(&path, &state, Some(&root));
    common::login(&mut auth);
    common::send(&mut auth, 11710, 44, &Cs11710 { r#type: 0 }.encode_to_vec());
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let chat = Sc11711::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(chat.groups[0].chat_group_list[0].id, 1);
    assert_eq!(chat.groups[1].id, 70213);
    assert_eq!(chat.groups[1].chat_group_list[0].id, 427);
    std::fs::remove_dir_all(root).unwrap();
}
