use crate::{common, support::LOGIN_TIMEOUT};

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs11609, Cs11712, Cs11751, Cs11753, Sc11610, Sc11713, Sc11752, Sc11754},
    protocol::read_frame,
};

#[test]
fn secondary_password_chat_reply_and_reflux_round_trip() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let mut document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    document["unlocked_emojis"] = serde_json::json!([1041, 1041]);
    document["secondary_password"] = serde_json::json!({
        "password": "123456",
        "system_list": [1],
        "notice": "hint",
        "fail_count": 0,
        "fail_cd": 0
    });
    document["instagram_chat"] = serde_json::json!({
        "groups": {
            "42": {
                "skin_id": 0,
                "favorite": false,
                "current_topic": 7,
                "topics": {
                    "7": {"operation_time": 1, "read": true, "replies": []}
                }
            }
        }
    });
    crate::support::state::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let (server, _, mut client) = common::launch(&path, &state_path, None);
    common::login(&mut client);

    common::send(
        &mut client,
        11601,
        1,
        &shokaku::proto::Cs11601 { r#type: 0 }.encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(frame.packet_id, 11602);
    assert_eq!(
        shokaku::proto::Sc11602::decode(frame.payload.as_slice())
            .unwrap()
            .emoji_list,
        [1041]
    );

    let previous_timeout = client.read_timeout().unwrap();
    client.set_read_timeout(Some(LOGIN_TIMEOUT)).unwrap();
    for (password, expected) in [("000000", 9), ("123456", 0)] {
        common::send(
            &mut client,
            11609,
            1,
            &Cs11609 {
                password: password.into(),
            }
            .encode_to_vec(),
        );
        let frame = read_frame(&mut client)
            .unwrap_or_else(|error| panic!("11610 response (expected result {expected}): {error}"))
            .expect("connection closed before 11610 response");
        assert_eq!(frame.packet_id, 11610);
        assert_eq!(
            Sc11610::decode(frame.payload.as_slice()).unwrap().result,
            expected
        );
    }
    client.set_read_timeout(previous_timeout).unwrap();

    common::send(
        &mut client,
        11712,
        2,
        &Cs11712 {
            chat_group_id: 7,
            chat_id: 100,
            value: 1,
        }
        .encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(frame.packet_id, 11713);
    let reply = Sc11713::decode(frame.payload.as_slice()).unwrap();
    assert_eq!(reply.result, 0);
    assert!(reply.drop_list.is_empty());

    common::send(
        &mut client,
        11751,
        3,
        &Cs11751 { r#type: 0 }.encode_to_vec(),
    );
    let frame = read_frame(&mut client).unwrap().unwrap();
    assert_eq!(frame.packet_id, 11752);
    assert_eq!(Sc11752::decode(frame.payload.as_slice()).unwrap().active, 1);

    for expected in [0, 1] {
        common::send(
            &mut client,
            11753,
            4,
            &Cs11753 { r#type: 0 }.encode_to_vec(),
        );
        let frame = read_frame(&mut client).unwrap().unwrap();
        assert_eq!(frame.packet_id, 11754);
        let sign = Sc11754::decode(frame.payload.as_slice()).unwrap();
        assert_eq!(sign.result, expected);
        assert_eq!(sign.award_list.len(), usize::from(expected == 0));
    }

    drop((client, server));
    let document: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert!(
        document["secondary_password"]["password"]
            .as_str()
            .unwrap()
            .starts_with("$argon2id$")
    );
    assert_eq!(document["reflux"]["sign_count"], 1);
    assert_eq!(
        document["instagram_chat"]["groups"]["42"]["topics"]["7"]["replies"][0],
        serde_json::json!([100, 1])
    );
    std::fs::remove_file(state_path).unwrap();
}

mod additional {
    use super::common;

    use shokaku::{
        login::reflux,
        login::secondary_password,
        login::{Region, snapshot::Snapshot},
        network::router::{Commander, Ctx, FixedClock},
        player::state::PlayerState,
        proto::{Cs11603, Cs11605, Cs11607, Cs11609, Cs11712, Cs11751},
        social::instagram_data::{self, ChatGroup, ChatState, ChatTopic},
    };
    use std::collections::BTreeMap;

    #[test]
    fn secondary_password_settings_and_reflux_progress() {
        let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
            eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
            return;
        };
        let path = std::path::PathBuf::from(path);
        let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
        let (server, state_path, _, _) = common::start(&path, &snapshot);
        drop(server);
        let state = PlayerState::load(
            &state_path,
            Region::Jp,
            snapshot.authenticated_profile(190001).unwrap(),
            snapshot.owned_ship_ids(),
        )
        .unwrap();
        let clock = FixedClock(3_000_000);
        let ctx = Ctx {
            player_state: Some(&state),
            grant: None,
            snapshot: Some(&snapshot),
            gamedata: None,
            clock: &clock,
        };
        let commander = Commander(190001);
        assert_eq!(
            secondary_password::set(
                &ctx,
                commander,
                Cs11605 {
                    password: "012345".into(),
                    system_list: vec![1],
                    notice: "hint".into(),
                },
            )
            .unwrap()
            .result,
            0
        );
        assert!(
            state
                .write(Some(commander.0), |doc| {
                    let saved = doc.secondary_password.as_mut().unwrap();
                    saved.fail_count = 5;
                    saved.fail_cd = 3_000_000;
                    Ok::<_, ()>(())
                })
                .is_some_and(|result| result.is_ok())
        );
        let fetched = secondary_password::fetch(&ctx, commander, Cs11603 { r#type: 0 }).unwrap();
        assert_eq!((fetched.fail_count, fetched.fail_cd), (Some(0), Some(0)));
        assert_eq!(
            secondary_password::settings(
                &ctx,
                commander,
                Cs11607 {
                    password: "012345".into(),
                    system_list: vec![1, 2],
                },
            )
            .unwrap()
            .result,
            0
        );
        assert_eq!(
            secondary_password::confirm(
                &ctx,
                commander,
                Cs11609 {
                    password: "012345".into(),
                },
            )
            .unwrap()
            .result,
            0
        );
        assert!(
            state
                .write(Some(commander.0), |doc| {
                    let mut topics = BTreeMap::new();
                    topics.insert(
                        42,
                        ChatTopic {
                            operation_time: 0,
                            read: true,
                            replies: Vec::new(),
                        },
                    );
                    let mut groups = BTreeMap::new();
                    groups.insert(
                        7,
                        ChatGroup {
                            skin_id: 0,
                            favorite: false,
                            current_topic: 42,
                            topics,
                        },
                    );
                    doc.instagram_chat = Some(ChatState { groups });
                    Ok::<_, ()>(())
                })
                .is_some_and(|result| result.is_ok())
        );
        let chat_reply = instagram_data::chat_reply(
            &ctx,
            commander,
            Cs11712 {
                chat_group_id: 42,
                chat_id: 10,
                value: 1,
            },
        )
        .unwrap();
        assert_eq!(chat_reply.result, 0);
        assert_eq!(chat_reply.op_time, 3_000_000);
        let chat = state
            .read(Some(commander.0), |doc| doc.instagram_chat.clone())
            .unwrap()
            .unwrap();
        let topic = &chat.groups[&7].topics[&42];
        assert_eq!(topic.replies, vec![(10, 1)]);
        assert!(!topic.read);
        let first = reflux::data(&ctx, commander, Cs11751 { r#type: 0 }).unwrap();
        let second = reflux::data(&ctx, commander, Cs11751 { r#type: 0 }).unwrap();
        assert_eq!(first.active, 1);
        assert_eq!(first.return_time, second.return_time);
        assert_eq!(first.last_offline_time, Some(3_000_000 - 14 * 86_400));
    }
}
