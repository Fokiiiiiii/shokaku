#[allow(dead_code)]
mod common;

use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::{Cs62013, Cs62015, Cs62020, Cs62022, Sc62014, Sc62016, Sc62018, Sc62021, Sc62023},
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
    let Some(path) = common::rewrite_fixture_custom(100, 0, false, |_| {}) else {
        return;
    };
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut document: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    document["guild_membership"] = serde_json::json!("joined");
    std::fs::write(&state_path, serde_json::to_vec(&document).unwrap()).unwrap();
    let (server, unauth, mut auth) = common::launch(&path, &state_path, None);
    drop(unauth);
    common::login(&mut auth);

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

    drop((server, auth));
    let stored: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
    assert_eq!(stored["guild_weekly_technology"]["weekly_task_id"], 1);
    assert_eq!(
        stored["guild_weekly_technology"]["active_technology_id"],
        2000
    );
    assert_eq!(
        stored["guild_weekly_technology"]["technology_levels"]["2"],
        2001
    );
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_file(path).unwrap();
}
