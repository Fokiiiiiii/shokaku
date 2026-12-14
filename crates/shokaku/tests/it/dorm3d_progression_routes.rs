use prost::Message;
use shokaku::{
    login::{Region, projection::project_with_data, snapshot::Snapshot},
    network::{
        router::{Ctx, FixedClock},
        routes::router,
        session::Session,
    },
    player::{gamedata::GameData, state::PlayerState},
    proto::*,
    protocol::{Frame, read_frame},
};
use std::{collections::BTreeMap, fs, io::Cursor};

fn payload_frame(packet_id: u16, packet_index: u16, payload: Vec<u8>) -> Frame {
    Frame {
        marker: 0,
        packet_id,
        packet_index,
        payload,
    }
}

fn result(frame: &Frame) -> u64 {
    shokaku::wire::WireMessage::parse(&frame.payload)
        .unwrap()
        .last_varint(1)
        .unwrap()
}

fn assert_unlock(frames: &[Frame], id: u32, kind: u32) {
    assert_eq!(frames.len(), 2);
    assert_eq!(result(&frames[0]), 0);
    assert_eq!(frames[1].packet_id, 28025);
    let list = Sc28025::decode(frames[1].payload.as_slice()).unwrap().list;
    assert_eq!(list.len(), 1);
    assert_eq!((list[0].act_id, list[0].r#type), (id, kind));
}

#[test]
fn dorm3d_progress_claim_and_unlocks_survive_reload_and_rotate_at_jp_midnight() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    const ACCOUNT: u32 = 190001;
    const DAY: u32 = 86_400;
    const MONDAY: u32 = 1_606_057_200 + 400 * 7 * DAY;
    let snapshot = Snapshot::load(path, Region::Jp, ACCOUNT).unwrap();
    let profile = snapshot.authenticated_profile(ACCOUNT).unwrap();
    let root = crate::support::temp_dir()
        .join(format!("shokaku-dorm3d-progression-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let state_path = root.join("state.json");
    for (file, data) in [
        ("gameset", "{}"),
        ("ship_data_statistics", "{}"),
        ("ship_skin_template", "{}"),
        ("item_data_statistics", "{}"),
        (
            "dorm3d_set",
            r#"{"favor_level":{"key_value_int":6},"daily_vigor_max":{"key_value_int":4},"drom3d_weekly_task":{"key_value_int":7311}}"#,
        ),
        (
            "dorm3d_rooms",
            r#"{"11":{"type":2,"unlock_item":[],"character":[20220]}}"#,
        ),
        ("dorm3d_dorm_template", r#"{"20220":{"bind_room":11}}"#),
        (
            "dorm3d_favor",
            r#"{"1":{"char_id":20220,"level":1,"favor_exp":0},"2":{"char_id":20220,"level":2,"favor_exp":1,"levelup_item":[]},"3":{"char_id":20220,"level":3,"favor_exp":1,"levelup_item":[]},"4":{"char_id":20220,"level":4,"favor_exp":1,"levelup_item":[[14,1001,1]]},"5":{"char_id":20220,"level":5,"favor_exp":1,"levelup_item":[]},"6":{"char_id":20220,"level":6,"favor_exp":1,"levelup_item":[]}}"#,
        ),
        (
            "dorm3d_favor_trigger",
            r#"{"1":{"num":1,"is_repeat":1,"is_daily_max":1},"2":{"num":0,"is_repeat":1,"is_daily_max":0}}"#,
        ),
        (
            "dorm3d_gift",
            r#"{"1021001":{"favor_trigger_id":2,"ship_group_id":0}}"#,
        ),
        (
            "dorm3d_task_data_template",
            r#"{"7311":{"sub_type":500,"target_num":3,"award_display":[[27,1021001,4]]}}"#,
        ),
        (
            "dorm3d_collection_template",
            r#"{"1":{"room_id":11,"award":0,"unlock":[]}}"#,
        ),
        (
            "dorm3d_ins_unlock",
            r#"{"1":{"type":1,"content":20220101,"trigger_type":152,"trigger_num":1},"2":{"type":1,"content":20220102,"trigger_type":153,"trigger_num":1},"3":{"type":1,"content":20220103,"trigger_type":157,"trigger_num":4},"4":{"type":3,"content":20220201,"trigger_type":101,"trigger_num":5},"5":{"type":1,"content":20220104,"trigger_type":151,"trigger_num":2},"6":{"type":1,"content":20220105,"trigger_type":101,"trigger_num":1}}"#,
        ),
        (
            "dorm3d_ins_chat_group",
            r#"{"20220101":{"ship_group":20220},"20220102":{"ship_group":20220},"20220103":{"ship_group":20220},"20220104":{"ship_group":20220},"20220105":{"ship_group":20220}}"#,
        ),
        (
            "dorm3d_ins_template",
            r#"{"20220201":{"ship_group":20220}}"#,
        ),
    ] {
        fs::write(root.join(format!("{file}.json")), data).unwrap();
    }
    crate::support::state::write(&state_path, serde_json::json!({
        "region": "JP", "account_id": ACCOUNT, "commander_id": profile.commander_id,
        "exercise": {"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},
        "guild_membership": "not_joined"
    }).to_string()).unwrap();
    let data = GameData::load(&root).unwrap();
    let load = || PlayerState::load(&state_path, Region::Jp, profile, &Default::default()).unwrap();
    let player = load();
    let router = router();
    let session = Session {
        peer: "127.0.0.1:1".parse().unwrap(),
        authenticated: Some(ACCOUNT),
    };
    let dispatch = |player: &PlayerState, now, packet, payload| {
        let ctx = Ctx {
            player_state: Some(player),
            grant: None,
            snapshot: Some(&snapshot),
            gamedata: Some(&data),
            clock: &FixedClock(now),
        };
        router
            .dispatch_all(&ctx, &session, &payload_frame(packet, 1, payload))
            .unwrap()
    };
    let send = |now, packet, payload| dispatch(&player, now, packet, payload);
    let level = Cs28005 { ship_group: 20220 }.encode_to_vec();
    let favor = Cs28003 {
        ship_group: 20220,
        trigger_id: 1,
    }
    .encode_to_vec();
    let claim = Cs20005 {
        id: 7311,
        choice_award: vec![],
    }
    .encode_to_vec();
    assert_unlock(
        &send(MONDAY, 28001, Cs28001 { room_id: 11 }.encode_to_vec()),
        20220105,
        1,
    );
    let visit = Cs28036 { ship_id: 20220 }.encode_to_vec();
    assert_unlock(&send(MONDAY, 28036, visit.clone()), 20220101, 1);
    assert_eq!(send(MONDAY, 28036, visit.clone()).len(), 1);
    assert_unlock(
        &send(
            MONDAY,
            28011,
            Cs28011 {
                room_id: 11,
                ship_group: 20220,
                collection_id: 1,
            }
            .encode_to_vec(),
        ),
        20220102,
        1,
    );
    assert_eq!(result(&send(MONDAY, 20005, claim.clone())[0]), 1);
    for (offset, expected) in [(0, 1), (0, 0), (DAY, 2), (2 * DAY, 3)] {
        let frames = send(MONDAY + offset, 28003, favor.clone());
        assert_eq!(result(&frames[0]), 0);
        if expected == 0 {
            assert_eq!(frames.len(), 1);
        } else {
            assert_eq!(frames[1].packet_id, 20002);
            assert_eq!(
                Sc20002::decode(frames[1].payload.as_slice()).unwrap().info[0].progress,
                expected
            );
        }
        if expected == 1 || expected == 2 {
            assert_eq!(result(&send(MONDAY + offset, 28005, level.clone())[0]), 0);
        }
    }
    assert_unlock(&send(MONDAY + 2 * DAY, 28036, visit), 20220104, 1);
    let frames = send(MONDAY + 2 * DAY, 28005, level.clone());
    assert_eq!(result(&frames[0]), 0);
    let response = Sc28006::decode(frames[0].payload.as_slice()).unwrap();
    assert_eq!(
        response.drop_list,
        vec![Dropinfo {
            r#type: 14,
            id: 1001,
            number: 1
        }]
    );
    assert_unlock(&send(MONDAY + 2 * DAY, 28005, level), 20220201, 3);
    let frames = send(MONDAY + 2 * DAY, 20005, claim.clone());
    let reward = Sc20006::decode(frames[0].payload.as_slice()).unwrap();
    assert_eq!(reward.result, 0);
    assert_eq!(
        reward.award_list,
        vec![Dropinfo {
            r#type: 27,
            id: 1021001,
            number: 4
        }]
    );
    drop(player);
    let player = load();
    let login = |now| {
        let bytes = player
            .read(Some(ACCOUNT), |doc| {
                project_with_data(
                    &snapshot,
                    ACCOUNT,
                    &payload_frame(11001, 1, vec![8, 1]),
                    doc,
                    now,
                    None,
                    &Default::default(),
                    Some(&data),
                )
                .unwrap()
            })
            .unwrap();
        let mut bytes = Cursor::new(bytes);
        let mut frames = BTreeMap::new();
        while let Some(frame) = read_frame(&mut bytes).unwrap() {
            frames.insert(frame.packet_id, frame.payload);
        }
        frames
    };
    let next_monday = MONDAY + 7 * DAY;
    for (now, vigor, progress) in [(next_monday - 1, 4, 3), (next_monday, 0, 0)] {
        let frames = login(now);
        let room = Sc28000::decode(frames[&28000].as_slice()).unwrap();
        let ship = room
            .ships
            .iter()
            .find(|ship| ship.ship_group == 20220)
            .unwrap();
        assert_eq!(ship.favor_lv, 5);
        assert_eq!(room.daily_vigor_max, vigor);
        let ins = room.ins.iter().find(|ins| ins.ship_group == 20220).unwrap();
        assert_eq!(ins.comm_list.len(), 4);
        assert_eq!(ins.friend_list[0].id, 20220201);
        assert_eq!(
            room.gifts
                .iter()
                .find(|g| g.gift_id == 1021001)
                .unwrap()
                .number,
            4
        );
        let tasks = Sc20001::decode(frames[&20001].as_slice()).unwrap();
        let task = tasks.info.iter().find(|task| task.id == 7311).unwrap();
        assert_eq!(
            (task.progress, task.submit_time != 0),
            (progress, progress != 0)
        );
        let attire = Sc11003::decode(frames[&11003].as_slice()).unwrap();
        assert!(
            attire
                .icon_frame_list
                .iter()
                .any(|frame| frame.id == 1001 && frame.time == 0)
        );
        assert_eq!(result(&dispatch(&player, now, 20005, claim.clone())[0]), 1);
    }
    assert_eq!(
        result(&dispatch(&player, next_monday - 1, 28003, favor.clone())[0]),
        1
    );
    assert_unlock(
        &dispatch(
            &player,
            next_monday,
            28009,
            Cs28009 {
                ship_group: 20220,
                gifts: vec![ApartmentGiveGift {
                    gift_id: 1021001,
                    number: 4,
                }],
            }
            .encode_to_vec(),
        ),
        20220103,
        1,
    );
    let frames = dispatch(&player, next_monday, 28003, favor);
    assert_eq!(result(&frames[0]), 0);
    assert_eq!(
        Sc20002::decode(frames[1].payload.as_slice()).unwrap().info[0].progress,
        1
    );
    let frames = login(next_monday);
    let room = Sc28000::decode(frames[&28000].as_slice()).unwrap();
    assert_eq!(room.daily_vigor_max, 1);
    drop(player);
    fs::remove_dir_all(root).unwrap();
}
