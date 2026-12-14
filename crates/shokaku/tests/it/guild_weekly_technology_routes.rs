use crate::common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{
        Cs60001, Cs60007, Cs60033, Cs60100, Cs62013, Cs62015, Cs62020, Cs62022, Resource, Sc60000,
        Sc60002, Sc60008, Sc60034, Sc60101, Sc62014, Sc62016, Sc62018, Sc62021, Sc62023,
    },
    protocol::read_frame,
};

#[derive(Message)]
struct WeeklyTaskPush {
    #[prost(message, required, tag = "1")]
    this_weekly_tasks: WeeklyTask,
}

#[derive(Message)]
struct WeeklyTask {
    #[prost(uint32, required, tag = "1")]
    id: u32,
    #[prost(uint32, required, tag = "2")]
    progress: u32,
    #[prost(uint32, required, tag = "3")]
    monday_0clock: u32,
}

#[test]
fn guild_weekly_technology_packets_follow_lua_flow() {
    let Some(path) = common::rewrite_fixture_custom(100, 0, false, |player| {
        player
            .resource_list
            .retain(|resource| !matches!(resource.r#type, 4 | 8 | 14 | 1));
        player.resource_list.extend([
            Resource {
                r#type: 1,
                num: 150,
            },
            Resource {
                r#type: 14,
                num: 300,
            },
            Resource {
                r#type: 8,
                num: 125,
            },
        ]);
    }) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);
    common::send(
        &mut auth,
        60001,
        70,
        &Cs60001 {
            name: "Test Fleet".into(),
            manifesto: "Ready".into(),
            faction: 1,
            policy: 1,
        }
        .encode_to_vec(),
    );
    let created = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((created.packet_id, created.packet_index), (60002, 70));
    let created = Sc60002::decode(created.payload.as_slice()).unwrap();
    assert_eq!(created.result, 0);
    common::send(&mut auth, 60037, 69, &[8, 0]);
    let fleet =
        Sc60000::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_ne!(fleet.guild.member[0].display.as_ref().unwrap().icon, 0);

    common::send(&mut auth, 62013, 71, &Cs62013 { id: 1 }.encode_to_vec());
    let selected =
        Sc62014::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(selected.result, 0);
    let push = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(push.packet_id, 62004);
    let task = WeeklyTaskPush::decode(push.payload.as_slice()).unwrap();
    assert_eq!(task.this_weekly_tasks.id, 1);
    assert_eq!(task.this_weekly_tasks.progress, 0);
    assert!(task.this_weekly_tasks.monday_0clock > 0);

    common::send(&mut auth, 62015, 72, &Cs62015 { id: 2000 }.encode_to_vec());
    let upgrade =
        Sc62016::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(upgrade.result, 0);
    let stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    let inventory: shokaku::inventory::ledger::Ledger =
        serde_json::from_value(stored["inventory"].clone()).unwrap();
    for (id, amount) in [(1, -150), (8, -75)] {
        assert_eq!(
            inventory
                .deltas
                .iter()
                .filter(|delta| delta.id == id
                    && delta.kind == shokaku::inventory::ledger::DropKind::Resource)
                .map(|delta| delta.amount)
                .sum::<i64>(),
            amount
        );
    }

    common::send(&mut auth, 62020, 73, &Cs62020 { id: 2000 }.encode_to_vec());
    let started =
        Sc62021::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(started.result, 0);
    let push = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(push.packet_id, 62018);
    assert_eq!(Sc62018::decode(push.payload.as_slice()).unwrap().id, 2000);

    common::send(&mut auth, 62022, 74, &Cs62022 { r#type: 0 }.encode_to_vec());
    let progress =
        Sc62023::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(progress.result, 0);
    assert_eq!(progress.progress, 0);

    common::send(
        &mut auth,
        60007,
        76,
        &Cs60007 {
            chat: "Test fleet message".into(),
        }
        .encode_to_vec(),
    );
    let message = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((message.packet_id, message.packet_index), (60008, 76));
    let message = Sc60008::decode(message.payload.as_slice()).unwrap().chat;
    assert_eq!(message.content, "Test fleet message");
    common::send(&mut auth, 60033, 77, &Cs60033 { r#type: 2 }.encode_to_vec());
    let shop = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((shop.packet_id, shop.packet_index), (60034, 77));
    let shop = Sc60034::decode(shop.payload.as_slice()).unwrap();
    assert_eq!(shop.result, 0);
    assert_eq!(shop.info.refresh_count, 1);
    assert!(!shop.info.good_list.is_empty());

    drop((server, auth));
    let stored: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(stored["guild_weekly_technology"]["weekly_task_id"], 1);
    assert_eq!(
        stored["guild_weekly_technology"]["active_technology_id"],
        2000
    );
    assert_eq!(
        stored["guild_weekly_technology"]["technology_levels"]["2"],
        2001
    );
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    common::login(&mut auth);
    common::send(&mut auth, 60037, 75, &[8, 0]);
    let frame = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((frame.packet_id, frame.packet_index), (60000, 75));
    let saved = Sc60000::decode(frame.payload.as_slice()).unwrap().guild;
    assert_eq!(saved.base.id, created.id);
    assert_eq!(saved.base.name, "Test Fleet");
    assert_eq!(
        saved
            .guild_ex
            .technologys
            .iter()
            .find(|tech| tech.state == 1)
            .unwrap()
            .id,
        2000
    );
    assert_eq!(saved.guild_ex.tech_cancel_cnt, 1);
    let task_after_login = shokaku::player::guild::Sc60000::decode(frame.payload.as_slice())
        .unwrap()
        .guild
        .guild_ex
        .this_weekly_tasks;
    assert_eq!(task_after_login.id, task.this_weekly_tasks.id);
    assert_eq!(
        task_after_login.monday_0clock,
        task.this_weekly_tasks.monday_0clock
    );
    common::send(&mut auth, 60100, 78, &Cs60100 { count: 1 }.encode_to_vec());
    let chat = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!((chat.packet_id, chat.packet_index), (60101, 78));
    assert_eq!(
        Sc60101::decode(chat.payload.as_slice()).unwrap().chat_list,
        vec![message]
    );
    common::send(&mut auth, 60033, 79, &Cs60033 { r#type: 1 }.encode_to_vec());
    let shop_after_login = read_frame(&mut auth).unwrap().unwrap();
    assert_eq!(
        (shop_after_login.packet_id, shop_after_login.packet_index),
        (60034, 79)
    );
    assert_eq!(
        Sc60034::decode(shop_after_login.payload.as_slice()).unwrap(),
        shop
    );
    drop((server, unauth, auth));
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}
