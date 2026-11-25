#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs60018, Cs60020, Cs60022, Cs60024, GuildBaseInfo, GuildExpansionInfo, GuildInfo,
        MemberInfo, Sc60000, Sc60019, Sc60021, Sc60023, Sc60025, Sc60031, WeeklyTask,
    },
    protocol::read_frame,
};

fn state_path(name: &str, bytes: Vec<u8>) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "shokaku-guild-lifecycle-{name}-{}.json",
        std::process::id()
    ));
    std::fs::write(
        &path,
        serde_json::json!({
            "region": "JP",
            "account_id": 190001,
            "commander_id": 190001,
            "exercise": {
                "score": 0, "rank": 0, "fight_count": 5, "fight_count_reset_time": 0,
                "flash_target_count": 3, "vanguard_ship_id_list": [], "main_ship_id_list": [], "target_list": []
            },
            "guild_membership": "joined",
            "guild_info": bytes
        })
        .to_string(),
    )
    .unwrap();
    path
}

fn info(member: Vec<MemberInfo>) -> Vec<u8> {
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
                kick_leader_cd: 0,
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

fn member(id: u32, duty: u32) -> MemberInfo {
    MemberInfo {
        liveness: 0,
        duty,
        id,
        name: format!("Member{id}"),
        lv: 1,
        adv: String::new(),
        online: 0,
        pre_online_time: 0,
        display: None,
        join_time: 1,
    }
}

#[test]
fn guild_accept_and_reject_follow_lua_responses_and_member_push() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let path = state_path("accept", info(vec![member(190001, 1), member(190002, 5)]));
    let (_server, unauth, mut auth) = common::launch(&snapshot_path, &path, None);
    drop(unauth);
    common::login(&mut auth);

    common::send(
        &mut auth,
        60020,
        31,
        &Cs60020 { player_id: 190099 }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (60021, 31));
    assert_eq!(
        Sc60021::decode(response.payload.as_slice()).unwrap().result,
        0
    );
    let push = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(push.packet_id, 60031);
    let push = Sc60031::decode(push.payload.as_slice()).unwrap();
    assert_eq!(push.member_list[0].id, 190099);
    assert_eq!(push.member_list[0].duty, 5);
    assert_eq!(push.log_list[0].cmd, 1);
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let bytes: Vec<u8> = serde_json::from_value(saved["guild_info"].clone()).unwrap();
    let saved = Sc60000::decode(bytes.as_slice()).unwrap();
    assert_eq!(saved.guild.base.member_count, 3);
    assert_eq!(saved.guild.log.last().unwrap().user_id, 190099);

    common::send(
        &mut auth,
        60022,
        32,
        &Cs60022 { player_id: 190099 }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (60023, 32));
    assert_eq!(
        Sc60023::decode(response.payload.as_slice()).unwrap().result,
        0
    );
    common::send(&mut auth, 60024, 33, &Cs60024 { r#type: 0 }.encode_to_vec());
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (60025, 33));
    assert!(
        Sc60025::decode(response.payload.as_slice())
            .unwrap()
            .guild_list
            .is_empty()
    );
    std::fs::remove_file(path).unwrap();
}

#[test]
fn guild_quit_clears_membership_and_sets_one_day_wait() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let path = state_path("quit", info(vec![member(190001, 5), member(190002, 1)]));
    let (_server, unauth, mut auth) = common::launch(&snapshot_path, &path, None);
    drop(unauth);
    common::login(&mut auth);
    common::send(
        &mut auth,
        60018,
        34,
        &Cs60018 { id: 190001 }.encode_to_vec(),
    );
    let response = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((response.packet_id, response.packet_index), (60019, 34));
    assert_eq!(
        Sc60019::decode(response.payload.as_slice()).unwrap().result,
        0
    );
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(saved["guild_membership"], "not_joined");
    assert!(saved.get("guild_info").is_none());
    let wait_until = saved["guild_wait_until"].as_u64().unwrap();
    assert!(wait_until >= 86_400);
    std::fs::remove_file(path).unwrap();
}
