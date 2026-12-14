use crate::common;
use prost::Message;
use shokaku::{
    login::{Region, snapshot::Snapshot},
    proto::*,
    protocol::read_frame,
};

#[test]
fn avatar_frame_task_submission_awards_points_only_once() {
    use shokaku::{
        network::router::{Commander, Ctx, FixedClock},
        player::{gamedata::GameData, state::PlayerState},
        protocol::encode_frame,
    };
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE").map(std::path::PathBuf::from)
    else {
        return;
    };
    let tables = common::gamedata_dir();
    for (name, value) in [
        (
            "activity_template",
            r#"{"50470":{"type":87,"config_id":36,"time":["timer",[[2026,3,12],[0,0,0]],[[2026,3,25],[23,59,59]]]}}"#,
        ),
        (
            "activity_event_avatarframe",
            r#"{"36":{"task_ship":[[5,70502,1,800],[6,70111,1,600]]}}"#,
        ),
    ] {
        std::fs::write(tables.join(format!("{name}.json")), value).unwrap();
    }
    let source = std::fs::read(path).unwrap();
    let mut frames = source.as_slice();
    let mut saved = Vec::new();
    while let Some(frame) = read_frame(&mut frames).unwrap() {
        let payload = match frame.packet_id {
            11200 => Sc11200 {
                activity_list: vec![Activityinfo {
                    id: 50470,
                    ..Default::default()
                }],
                ..Default::default()
            }
            .encode_to_vec(),
            20201 => Sc20201 {
                info: vec![ActTaskInitList {
                    act_id: 50470,
                    tasks: vec![ActTask { id: 5, progress: 1 }],
                    ..Default::default()
                }],
            }
            .encode_to_vec(),
            _ => frame.payload,
        };
        saved.extend(encode_frame(frame.packet_id, frame.packet_index, &payload).unwrap());
    }
    let snapshot_path = tables.join("avatar.frames");
    std::fs::write(&snapshot_path, saved).unwrap();
    let snapshot = Snapshot::load(&snapshot_path, Region::Jp, 190001).unwrap();
    let data = GameData::load(&tables).unwrap();
    let state_path = tables.join("avatar.redb");
    let state = PlayerState::load_account(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
        None,
        Some(&snapshot),
        |_| Ok(()),
    )
    .unwrap();
    let now = 1773543600;
    let ctx = Ctx {
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        grant: None,
        gamedata: Some(&data),
        clock: &FixedClock(now),
    };
    let submit = |ctx: &Ctx, id| {
        shokaku::activity::task_progress::submit(
            ctx,
            Commander(190001),
            Cs20205 {
                act_id: 50470,
                task_ids: vec![id],
            },
        )
        .unwrap()
        .response
        .result
    };
    let expired = Ctx {
        clock: &FixedClock(now + 20 * 86_400),
        ..ctx
    };
    assert_eq!(submit(&expired, 5), 1);
    assert_eq!(submit(&ctx, 6), 1);
    assert_eq!(submit(&ctx, 5), 0);
    assert_eq!(submit(&ctx, 5), 1);
    assert_eq!(
        state.read(Some(190001), |doc| doc.activity_points(50470)),
        Some(800)
    );
    let projected = state
        .read(Some(190001), |doc| {
            shokaku::activity::task_progress::project(
                snapshot.payload(20201).unwrap(),
                doc.activity_task_progress.as_ref().unwrap(),
            )
            .unwrap()
        })
        .unwrap();
    assert_eq!(
        Sc20201::decode(projected.as_slice()).unwrap().info[0].finish_ids,
        vec![5]
    );
    drop(state);
    std::fs::remove_file(state_path).unwrap();
    std::fs::remove_dir_all(tables).unwrap();
}

#[test]
fn tcp_minigame_event_saves_task_progress() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let data = common::gamedata_dir();
    std::fs::write(
        data.join("task_data_template.json"),
        r#"{"998001":{"sub_type":2020,"target_id":"7","target_num":3}}"#,
    )
    .unwrap();
    let (_server, _unauth, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(&mut auth, 20007, 1, &Cs20007 { id: 998001 }.encode_to_vec());
    assert_eq!(
        Sc20008::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    common::send(
        &mut auth,
        20016,
        2,
        &Cs20016 {
            event_type: 2020,
            event_target: 7,
            event_count: 2,
        }
        .encode_to_vec(),
    );
    assert_eq!(
        Sc20017::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice())
            .unwrap()
            .result,
        0
    );
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(doc["tasks"]["entries"]["998001"]["progress"], 2);
    let _ = std::fs::remove_file(state_path);
    let _ = std::fs::remove_dir_all(data);
}

#[test]
fn tcp_weekly_submit_batch_and_reward_persist() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, unauth, auth) = common::start(&path, &snapshot);
    drop((server, unauth, auth));
    let mut doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    doc["tasks"]["weekly"] =
        serde_json::json!({"tasks":{"10001":5,"10011":2},"pt":0,"reward_lv":0});
    crate::support::state::write(&state_path, serde_json::to_vec(&doc).unwrap()).unwrap();
    let data = common::gamedata_dir();
    std::fs::write(data.join("weekly_task_template.json"), r#"{"10001":{"target_num":1,"award_display":[8,59012,10]},"10002":{"target_num":5,"award_display":[8,59012,20]},"10011":{"target_num":2,"award_display":[8,59012,20]}}"#).unwrap();
    let gameset_path = data.join("gameset.json");
    let mut gameset: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&gameset_path).unwrap()).unwrap();
    gameset["weekly_target"] = serde_json::json!({"key_value":0,"description":[50]});
    gameset["weekly_drop_client"] = serde_json::json!({"key_value":0,"description":[[[2,42,3]]]});
    std::fs::write(gameset_path, serde_json::to_vec(&gameset).unwrap()).unwrap();
    let (_server, _unauth, mut auth) = common::launch(&path, &state_path, Some(&data));
    common::login(&mut auth);
    common::send(&mut auth, 20106, 1, &Cs20106 { id: 10001 }.encode_to_vec());
    let response =
        Sc20107::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(response.next.unwrap().progress, 5);
    common::send(
        &mut auth,
        20108,
        2,
        &Cs20108 {
            id: vec![10002, 10011],
        }
        .encode_to_vec(),
    );
    let response =
        Sc20109::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!((response.result, response.pt), (0, 40));
    common::send(&mut auth, 20110, 3, &Cs20110 { id: 0 }.encode_to_vec());
    let response =
        Sc20111::decode(read_frame(&mut auth).unwrap().unwrap().payload.as_slice()).unwrap();
    assert_eq!(response.result, 0);
    assert_eq!(response.award_list[0].number, 3);
    let doc: serde_json::Value =
        serde_json::from_slice(&crate::support::state::read(&state_path).unwrap()).unwrap();
    assert_eq!(doc["tasks"]["weekly"]["reward_lv"], 50);
    let _ = std::fs::remove_file(state_path);
    let _ = std::fs::remove_dir_all(data);
}
