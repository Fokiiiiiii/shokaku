use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs11705, Sc11706},
    protocol::read_frame,
};

#[test]
fn tcp_instagram_posts_use_catalog_and_publication_time() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let root =
        crate::support::temp_dir().join(format!("shokaku-instagram-test-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let state = root.join("state.json");
    crate::support::state::write(&state, serde_json::json!({"region":"JP", "account_id":190001, "commander_id":profile.commander_id, "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]}, "guild_membership":"not_joined"}).to_string()).unwrap();
    for (name, data) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        (
            "activity_ins_template",
            r#"{"1":{"time":[[2019,10,31],[21,0,0]],"time_persist":[[2019,10,31],[21,0,0]],"message_persist":"ins_1","picture_persist":"pic","npc_discuss_persist":[7]},"2":{"time":[[2099,1,1],[0,0,0]],"message_persist":"ins_1"}}"#,
        ),
        (
            "activity_ins_npc_template",
            r#"{"7":{"message_persist":"comment","time_persist":[[2019,10,31],[21,0,0]],"npc_reply_persist":[]}}"#,
        ),
        (
            "activity_ins_language",
            r#"{"ins_1":{"value":"post"},"comment":{"value":"hello"},"ins_op_1_1_1":{"value":"choice"}}"#,
        ),
    ] {
        std::fs::write(root.join(format!("{name}.json")), data).unwrap();
    }
    let (_server, mut unauth, mut auth) = common::launch(&path, &state, Some(&root));
    let request = Cs11705 {
        id_list: vec![1, 2, 999],
    }
    .encode_to_vec();
    common::rejection_or_silence(&mut unauth, 11705, &request);
    common::login(&mut auth);
    common::send(&mut auth, 11705, 42, &request);
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (11706, 42));
    let response = Sc11706::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(response.ins_message_list.len(), 1);
    let post = &response.ins_message_list[0];
    assert_eq!((post.id, post.text.as_str()), (1, "post"));
    assert_eq!(post.npc_discuss[0].text, "hello");
    assert_eq!(post.player_discuss[0].text_list, ["choice"]);
    std::fs::remove_dir_all(root).unwrap();
}
