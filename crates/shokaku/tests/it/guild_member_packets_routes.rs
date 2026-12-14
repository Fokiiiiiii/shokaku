use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs60005, Cs60012, Cs60014, Cs60016, GuildBaseInfo, GuildExpansionInfo, GuildInfo,
        MemberInfo, Sc60000, WeeklyTask,
    },
    protocol::read_frame,
};

fn state_path(name: &str, guild_info: Option<Vec<u8>>) -> std::path::PathBuf {
    let path = crate::support::temp_dir().join(format!(
        "shokaku-guild-member-{name}-{}.json",
        std::process::id()
    ));
    let mut state = serde_json::json!({
        "region": "JP",
        "account_id": 190001,
        "commander_id": 190001,
        "exercise": {
            "score": 0, "rank": 0, "fight_count": 5, "fight_count_reset_time": 0,
            "flash_target_count": 3, "vanguard_ship_id_list": [], "main_ship_id_list": [], "target_list": []
        },
        "guild_membership": if guild_info.is_some() { "joined" } else { "not_joined" }
    });
    if let Some(info) = guild_info {
        state["guild_info"] = serde_json::to_value(info).unwrap();
    }
    std::fs::write(&path, state.to_string()).unwrap();
    path
}

fn guild_info(member: Vec<MemberInfo>, kick_leader_cd: u32) -> Vec<u8> {
    Sc60000 {
        guild: GuildInfo {
            base: GuildBaseInfo {
                id: 190001,
                policy: 1,
                faction: 1,
                name: "Fleet".into(),
                level: 1,
                announce: String::new(),
                manifesto: "Ready".into(),
                exp: 0,
                member_count: member.len() as u32,
                change_faction_cd: 0,
                kick_leader_cd,
            },
            member,
            log: Vec::new(),
            guild_ex: GuildExpansionInfo {
                capital: 20_000,
                this_weekly_tasks: WeeklyTask { id: 0, progress: 0 },
                benefit_finish_time: 0,
                technologys: Vec::new(),
                retreat_cnt: 0,
                tech_cancel_cnt: 0,
                last_benefit_finish_time: 0,
                active_event_cnt: 0,
            },
        },
    }
    .encode_to_vec()
}

fn member(id: u32, duty: u32, online: u32, pre_online_time: u32) -> MemberInfo {
    MemberInfo {
        liveness: 0,
        duty,
        id,
        name: format!("Member{id}"),
        lv: 1,
        adv: String::new(),
        online,
        pre_online_time,
        display: None,
        join_time: 1,
    }
}

#[test]
fn guild_application_saves_message_and_replies_successfully() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let path = state_path("apply", None);
    let (_server, unauth, mut auth) = common::launch(&snapshot_path, &path, None);
    drop(unauth);
    common::login(&mut auth);
    common::send(
        &mut auth,
        60005,
        17,
        &Cs60005 {
            id: 190099,
            content: "Please accept me".into(),
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (60006, 17));
    assert_eq!(
        shokaku::proto::Sc60006::decode(response.payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&path).unwrap()).unwrap();
    assert_eq!(
        saved["guild_member_actions"]["applications"]["190099"]["content"],
        "Please accept me"
    );
    std::fs::remove_file(path).unwrap();
}

#[test]
fn guild_member_duty_and_fire_update_persisted_members() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let path = state_path(
        "members",
        Some(guild_info(
            vec![
                member(190001, 1, 1, 0),
                member(190002, 4, 0, 1),
                member(190003, 5, 0, 1),
            ],
            0,
        )),
    );
    let (_server, unauth, mut auth) = common::launch(&snapshot_path, &path, None);
    drop(unauth);
    common::login(&mut auth);

    common::send(
        &mut auth,
        60012,
        18,
        &Cs60012 {
            player_id: 190002,
            duty_id: 3,
        }
        .encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(response.packet_id, 60013);
    assert_eq!(
        shokaku::proto::Sc60013::decode(response.payload.as_slice())
            .unwrap()
            .result,
        0
    );

    common::send(
        &mut auth,
        60014,
        19,
        &Cs60014 { player_id: 190003 }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(response.packet_id, 60015);
    assert_eq!(
        shokaku::proto::Sc60015::decode(response.payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&path).unwrap()).unwrap();
    let encoded: Vec<u8> = serde_json::from_value(saved["guild_info"].clone()).unwrap();
    let saved_info = Sc60000::decode(encoded.as_slice()).unwrap();
    assert_eq!(saved_info.guild.member.len(), 2);
    assert_eq!(saved_info.guild.member[1].duty, 3);
    assert_eq!(saved_info.guild.base.member_count, 2);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn guild_impeachment_starts_one_day_window_for_long_offline_commander() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let path = state_path(
        "impeach",
        Some(guild_info(
            vec![member(190001, 2, 1, 0), member(190002, 1, 0, 1)],
            0,
        )),
    );
    let (_server, unauth, mut auth) = common::launch(&snapshot_path, &path, None);
    drop(unauth);
    common::login(&mut auth);
    common::send(
        &mut auth,
        60016,
        20,
        &Cs60016 { player_id: 190002 }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(response.packet_id, 60017);
    assert_eq!(
        shokaku::proto::Sc60017::decode(response.payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&path).unwrap()).unwrap();
    let encoded: Vec<u8> = serde_json::from_value(saved["guild_info"].clone()).unwrap();
    let saved_info = Sc60000::decode(encoded.as_slice()).unwrap();
    assert!(saved_info.guild.base.kick_leader_cd > 0);
    std::fs::remove_file(path).unwrap();
}
