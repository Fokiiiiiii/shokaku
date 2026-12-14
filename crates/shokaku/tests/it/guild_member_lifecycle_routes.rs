use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs60003, Cs60018, Cs60020, Cs60022, Cs60024, GuildBaseInfo, GuildExpansionInfo, GuildInfo,
        MemberInfo, Sc60000, Sc60019, Sc60021, Sc60023, Sc60025, Sc60031, WeeklyTask,
    },
    protocol::read_frame,
};

fn state_path(name: &str, bytes: Vec<u8>) -> std::path::PathBuf {
    let path = crate::support::temp_dir().join(format!(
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
            "guild_info": bytes,
            "guild_incoming": {"190001": {"190099": application(190099), "190098": application(190098)}}
        })
        .to_string(),
    )
    .unwrap();
    path
}

fn application(id: u32) -> Vec<u8> {
    shokaku::proto::MsgInfo {
        timestamp: 123,
        player: shokaku::proto::PlayerInfo {
            id,
            name: format!("Applicant{id}"),
            lv: 47,
            display: None,
        },
        content: "Ready to join".into(),
    }
    .encode_to_vec()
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

#[test]
fn expired_impeachment_promotes_the_requesting_deputy_and_persists() {
    let Some(snapshot_path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let snapshot_path = std::path::PathBuf::from(snapshot_path);
    let bytes = info(vec![
        member(190002, 1),
        member(190003, 2),
        member(190001, 2),
    ]);
    let mut fleet = Sc60000::decode(bytes.as_slice()).unwrap();
    fleet.guild.base.kick_leader_cd = 1;
    let path = state_path("expired-impeachment", fleet.encode_to_vec());
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&path).unwrap()).unwrap();
    doc["guild_impeacher"] = serde_json::json!(190001);
    std::fs::write(&path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let (server, unauth, mut auth) = common::launch(&snapshot_path, &path, None);
    drop(unauth);
    common::login(&mut auth);
    common::send(&mut auth, 60037, 39, &[8, 0]);
    let response =
        Sc60000::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.guild.base.kick_leader_cd, 0);
    assert_eq!(
        response
            .guild
            .member
            .iter()
            .find(|member| member.duty == 1)
            .unwrap()
            .id,
        190001
    );
    drop((server, auth));
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&path).unwrap()).unwrap();
    let bytes: Vec<u8> = serde_json::from_value(doc["guild_info"].clone()).unwrap();
    let saved = Sc60000::decode(bytes.as_slice()).unwrap();
    assert_eq!(
        saved
            .guild
            .member
            .iter()
            .find(|member| member.duty == 1)
            .unwrap()
            .id,
        190001
    );
    std::fs::remove_file(path).unwrap();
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
        60003,
        30,
        &Cs60003 { id: 190001 }.encode_to_vec(),
    );
    let requests =
        shokaku::proto::Sc60004::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap();
    assert_eq!(requests.request_list.len(), 2);
    assert_eq!(requests.request_list[1].content, "Ready to join");
    assert_eq!(requests.request_list[1].timestamp, 123);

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
    assert_eq!(push.member_list[0].name, "Applicant190099");
    assert_eq!(push.member_list[0].lv, 47);
    assert_eq!(push.log_list[0].cmd, 1);
    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&path).unwrap()).unwrap();
    let bytes: Vec<u8> = serde_json::from_value(saved["guild_info"].clone()).unwrap();
    let saved = Sc60000::decode(bytes.as_slice()).unwrap();
    assert_eq!(saved.guild.base.member_count, 3);
    assert_eq!(saved.guild.log.last().unwrap().user_id, 190099);

    common::send(
        &mut auth,
        60022,
        32,
        &Cs60022 { player_id: 190098 }.encode_to_vec(),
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
    let guilds = Sc60025::decode(response.payload.as_slice())
        .unwrap()
        .guild_list;
    assert_eq!(guilds[0].base.id, 190001);
    assert_eq!(guilds[0].leader.id, 190001);
    common::send(
        &mut auth,
        60003,
        34,
        &Cs60003 { id: 190001 }.encode_to_vec(),
    );
    let requests =
        shokaku::proto::Sc60004::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap();
    assert!(requests.request_list.is_empty());

    common::send(
        &mut auth,
        60026,
        35,
        &shokaku::proto::Cs60026 {
            r#type: 5,
            str: Some("News".into()),
            int: None,
        }
        .encode_to_vec(),
    );
    let result =
        shokaku::proto::Sc60027::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap();
    assert_eq!(result.result, 0);
    let update = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(update.packet_id, 60030);
    assert_eq!(
        shokaku::proto::Sc60030::decode(update.payload.as_slice())
            .unwrap()
            .guild
            .announce,
        "News"
    );

    common::send(
        &mut auth,
        60007,
        36,
        &shokaku::proto::Cs60007 {
            chat: "Fleet chat".into(),
        }
        .encode_to_vec(),
    );
    assert_eq!(read_frame(&mut auth).unwrap().unwrap().packet_id, 60008);
    common::send(
        &mut auth,
        60100,
        37,
        &shokaku::proto::Cs60100 { count: 1 }.encode_to_vec(),
    );
    let history =
        shokaku::proto::Sc60101::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap();
    assert_eq!(history.chat_list[0].content, "Fleet chat");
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
    let saved: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&path).unwrap()).unwrap();
    assert_eq!(saved["guild_membership"], "not_joined");
    assert!(saved.get("guild_info").is_none());
    let wait_until = saved["guild_wait_until"].as_u64().unwrap();
    assert!(wait_until >= 86_400);
    std::fs::remove_file(path).unwrap();
}
