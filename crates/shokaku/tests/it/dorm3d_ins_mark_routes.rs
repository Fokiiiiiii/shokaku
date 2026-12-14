use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        ApartmentIns, CommInfo, Cs28026, Cs28028, FriendCircleInfo, Sc28000, Sc28027, Sc28029,
    },
    protocol::read_frame,
};
use std::{fs, path::PathBuf};

#[test]
fn dorm3d_ins_jp_post_reply_accepts_configured_choice_and_persists() {
    let (Some(snapshot), Some(data)) = (
        std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE"),
        std::env::var_os("SHOKAKU_TEST_GAMEDATA"),
    ) else {
        return;
    };
    const SHIP: u32 = 10517;
    const POST: u32 = 10517201;
    let snapshot = PathBuf::from(snapshot);
    let data = PathBuf::from(data);
    let profile = Snapshot::load(&snapshot, Region::Jp, 190001)
        .unwrap()
        .authenticated_profile(190001)
        .unwrap();
    let state = crate::support::temp_dir().join("ins-reply.json");
    let ins = ApartmentIns {
        ship_group: SHIP,
        friend_list: vec![FriendCircleInfo {
            id: POST,
            ..Default::default()
        }],
        ..Default::default()
    };
    crate::support::state::write(
        &state,
        serde_json::json!({
            "region":"JP", "account_id":190001, "commander_id":profile.commander_id,
            "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},
            "guild_membership":"not_joined", "dorm3d":{"ins":{(SHIP.to_string()):ins.encode_to_vec()}}
        })
        .to_string(),
    )
    .unwrap();
    {
        let (_server, _, mut client) = common::launch(&snapshot, &state, Some(&data));
        common::login(&mut client);
        for (chat_id, value, expected) in [(11, 1, 1), (9, 2, 1), (9, 1, 0), (9, 1, 1)] {
            let request = Cs28028 {
                ship_id: SHIP,
                r#type: 2,
                id: POST,
                chat_id,
                value,
            };
            common::send(&mut client, 28028, 5, &request.encode_to_vec());
            let frame = read_frame(&mut client).unwrap().unwrap();
            assert_eq!((frame.packet_id, frame.packet_index), (28029, 5));
            assert_eq!(
                Sc28029::decode(frame.payload.as_slice()).unwrap().result,
                expected,
                "chat_id={chat_id}, value={value}"
            );
        }
    }
    let (_server, _, mut client) = common::launch(&snapshot, &state, Some(&data));
    common::login(&mut client);
    common::send(&mut client, 11001, 6, &[8, 1]);
    loop {
        let frame = read_frame(&mut client).unwrap().unwrap();
        if frame.packet_id == 28000 {
            let data = Sc28000::decode(frame.payload.as_slice()).unwrap();
            let ins = data
                .ins
                .iter()
                .find(|entry| entry.ship_group == SHIP)
                .unwrap();
            let post = ins
                .friend_list
                .iter()
                .find(|entry| entry.id == POST)
                .unwrap();
            assert_eq!(post.reply_list.len(), 1);
            let reply = &post.reply_list[0];
            assert_eq!((reply.key, reply.value), (9, 1));
            assert!(reply.time > 0);
            break;
        }
        assert_ne!(frame.packet_id, 11002);
    }
}

#[test]
fn dorm3d_ins_jp_chat_reply_accepts_new_jersey_choice_and_persists() {
    let (Some(snapshot), Some(data)) = (
        std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE"),
        std::env::var_os("SHOKAKU_TEST_GAMEDATA"),
    ) else {
        return;
    };
    const SHIP: u32 = 10517;
    const TOPIC: u32 = 10517101;
    let snapshot = PathBuf::from(snapshot);
    let data = PathBuf::from(data);
    let profile = Snapshot::load(&snapshot, Region::Jp, 190001)
        .unwrap()
        .authenticated_profile(190001)
        .unwrap();
    let state = crate::support::temp_dir().join("ins-chat-reply.json");
    let ins = ApartmentIns {
        ship_group: SHIP,
        comm_list: vec![CommInfo {
            id: TOPIC,
            read_flag: 1,
            ..Default::default()
        }],
        ..Default::default()
    };
    crate::support::state::write(
        &state,
        serde_json::json!({
            "region":"JP", "account_id":190001, "commander_id":profile.commander_id,
            "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},
            "guild_membership":"not_joined", "dorm3d":{"ins":{(SHIP.to_string()):ins.encode_to_vec()}}
        })
        .to_string(),
    )
    .unwrap();
    {
        let (_server, _, mut client) = common::launch(&snapshot, &state, Some(&data));
        common::login(&mut client);
        for (chat_id, value, expected) in [(308, 1, 1), (311, 2, 1), (311, 1, 0), (311, 1, 1)] {
            let request = Cs28028 {
                ship_id: SHIP,
                r#type: 1,
                id: TOPIC,
                chat_id,
                value,
            };
            common::send(&mut client, 28028, 5, &request.encode_to_vec());
            let frame = read_frame(&mut client).unwrap().unwrap();
            assert_eq!((frame.packet_id, frame.packet_index), (28029, 5));
            assert_eq!(
                Sc28029::decode(frame.payload.as_slice()).unwrap().result,
                expected,
                "chat_id={chat_id}, value={value}"
            );
        }
    }
    let (_server, _, mut client) = common::launch(&snapshot, &state, Some(&data));
    common::login(&mut client);
    common::send(&mut client, 11001, 6, &[8, 1]);
    loop {
        let frame = read_frame(&mut client).unwrap().unwrap();
        if frame.packet_id == 28000 {
            let overview = Sc28000::decode(frame.payload.as_slice()).unwrap();
            let ins = overview.ins.iter().find(|v| v.ship_group == SHIP).unwrap();
            let topic = ins.comm_list.iter().find(|v| v.id == TOPIC).unwrap();
            assert_eq!(topic.read_flag, 0);
            assert_eq!(topic.reply_list.len(), 1);
            assert_eq!(
                (topic.reply_list[0].key, topic.reply_list[0].value),
                (311, 1)
            );
            break;
        }
        assert_ne!(frame.packet_id, 11002);
    }
}

#[test]
fn dorm3d_ins_marks_are_atomic_and_persist() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let profile = snapshot.authenticated_profile(190001).unwrap();
    let root = crate::support::temp_dir().join(format!("shokaku-ins-mark-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let state_path = root.join("state.json");
    let ins = ApartmentIns {
        ship_group: 20220,
        comm_list: vec![CommInfo {
            id: 11,
            ..Default::default()
        }],
        friend_list: vec![FriendCircleInfo {
            id: 22,
            ..Default::default()
        }],
        ..Default::default()
    };
    crate::support::state::write(&state_path, serde_json::json!({
        "region":"JP", "account_id":190001, "commander_id":profile.commander_id,
        "exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},
        "guild_membership":"not_joined", "dorm3d":{"ins":{"20220":ins.encode_to_vec()}}
    }).to_string()).unwrap();
    {
        let (_server, _unauth, mut auth) = common::launch(&path, &state_path, None);
        common::login(&mut auth);
        for (kind, ids, expected) in [
            (1, vec![11, 12], 1),
            (4, vec![22], 0),
            (1, vec![11], 0),
            (3, vec![23], 1),
        ] {
            let req = Cs28026 {
                ship_id: 20220,
                r#type: kind,
                id_list: ids,
            };
            common::send(&mut auth, 28026, 5, &req.encode_to_vec());
            let frame = read_frame(&mut auth).unwrap().unwrap();
            assert_eq!(frame.packet_id, 28027);
            assert_eq!(
                Sc28027::decode(frame.payload.as_slice()).unwrap().result,
                expected
            );
        }
    }
    {
        let (_server, _unauth, mut auth) = common::launch(&path, &state_path, None);
        common::login(&mut auth);
        common::send(&mut auth, 11001, 6, &[8, 1]);
        loop {
            let frame = read_frame(&mut auth).unwrap().unwrap();
            if frame.packet_id == 28000 {
                let snapshot = Sc28000::decode(frame.payload.as_slice()).unwrap();
                let ins = snapshot.ins.iter().find(|v| v.ship_group == 20220).unwrap();
                assert_eq!(ins.comm_list[0].read_flag, 1);
                assert_eq!(ins.friend_list[0].good_flag, 1);
                assert_eq!(ins.friend_list[0].read_flag, 0);
                break;
            }
            assert_ne!(frame.packet_id, 11002);
        }
    }
    fs::remove_dir_all(root).unwrap();
}
