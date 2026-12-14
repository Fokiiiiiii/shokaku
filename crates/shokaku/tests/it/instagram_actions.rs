use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs11701, Cs11703, Cs11705, Sc11702, Sc11704, Sc11706},
    protocol::read_frame,
};

#[test]
fn tcp_instagram_actions_persist_and_reject_duplicates() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let root = crate::support::temp_dir().join(format!(
        "shokaku-instagram-actions-test-{}",
        std::process::id()
    ));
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
            r#"{"7":{"message_persist":"comment","time_persist":[[2019,10,31],[21,0,0]],"npc_reply_persist":[]},"8":{"message_persist":"op_reply_1_1_1","time_persist":[[2019,10,31],[21,0,0]],"npc_reply_persist":[]}}"#,
        ),
        (
            "activity_ins_language",
            r#"{"ins_1":{"value":"post"},"comment":{"value":"hello"},"ins_op_1_1_1":{"value":"choice"},"op_reply_1_1_1":{"value":"response"}}"#,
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
    for (cmd, expected) in [(3, 0), (3, 1), (5, 0)] {
        common::send(
            &mut auth,
            11701,
            43,
            &Cs11701 { id: 1, cmd }.encode_to_vec(),
        );
        let frame = read_frame(&mut auth).unwrap().unwrap();
        assert_eq!(
            Sc11702::decode(frame.payload.as_slice()).unwrap().result,
            expected
        );
    }
    for (index, expected) in [(0, 1), (1, 0), (1, 1)] {
        common::send(
            &mut auth,
            11703,
            44,
            &Cs11703 {
                id: 1,
                discuss: 1,
                index,
            }
            .encode_to_vec(),
        );
        let frame = read_frame(&mut auth).unwrap().unwrap();
        let response = Sc11704::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(response.result, expected);
        if let Some(post) = response.data {
            assert_eq!(post.player_discuss[0].text, "choice");
            assert_eq!(post.player_discuss[0].npc_reply, [8]);
            assert_eq!(post.npc_reply[0].text, "response");
        }
    }
    common::send(&mut auth, 11705, 45, &request);
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let response = Sc11706::decode(frame.payload.as_slice()).unwrap();
    let post = &response.ins_message_list[0];
    assert_eq!((post.is_good, post.good, post.is_read), (1, 1, 1));
    assert_eq!(post.player_discuss[0].text, "choice");
    drop(auth);
    drop(unauth);
    drop(_server);
    let (_server, _unauth, mut auth) = common::launch(&path, &state, Some(&root));
    common::login(&mut auth);
    common::send(&mut auth, 11705, 46, &request);
    let frame = read_frame(&mut auth).unwrap().unwrap();
    let response = Sc11706::decode(frame.payload.as_slice()).unwrap();
    let post = &response.ins_message_list[0];
    assert_eq!(
        (
            post.is_good,
            post.is_read,
            post.player_discuss[0].text.as_str()
        ),
        (1, 1, "choice")
    );
    std::fs::remove_dir_all(root).unwrap();
}
