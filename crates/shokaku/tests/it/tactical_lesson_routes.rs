use prost::Message;
use shokaku::{
    inventory::ledger::{Drop, DropKind, Inventory},
    login::{
        Region,
        new_account::{NewAccount, generate_created},
        projection::project,
        snapshot::Snapshot,
    },
    network::{
        router::{Commander, Ctx, FixedClock},
        routes::router,
        session::Session,
    },
    player::{commander_lookup::AuthenticatedProfile, gamedata::GameData, state::PlayerState},
    proto::{
        Activityinfo, Cs22014, Cs22201, Cs22203, Sc11200, Sc12001, Sc22001, Sc22015, Sc22202,
        Sc22204,
    },
    protocol::{Frame, encode_frame, read_frame},
};

#[test]
fn tactical_lesson_acceleration_uses_event_allowance_and_manual_cancel_awards_partial_exp() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_GAMEDATA") else {
        return;
    };
    let data = GameData::load(path).unwrap();
    let clock = FixedClock(1_796_000_000);
    let commander = Commander(77);
    let generated = generate_created(
        NewAccount {
            name: "Player".into(),
            ship_id: 301051,
            account_id: commander.0,
            now: clock.0,
        },
        &data,
        Region::Jp,
    )
    .unwrap();
    let mut academy = Sc22001::decode(generated.payload(22001).unwrap()).unwrap();
    academy.daily_finish_buff_cnt = 3;
    let activities = Sc11200 {
        activity_list: vec![Activityinfo {
            id: 8141,
            stop_time: 1_797_404_400,
            ..Default::default()
        }],
        ..Default::default()
    };
    let dir = crate::support::temp_dir();
    let snapshot_path = dir.join("tactical-lesson.frames");
    let frames: Vec<_> = generated
        .frames()
        .flat_map(|frame| {
            let payload = match frame.packet_id {
                11200 => activities.encode_to_vec(),
                22001 => academy.encode_to_vec(),
                _ => frame.payload.clone(),
            };
            encode_frame(frame.packet_id, frame.packet_index, &payload).unwrap()
        })
        .collect();
    std::fs::write(&snapshot_path, frames).unwrap();
    let snapshot = Snapshot::load(snapshot_path, Region::Jp, commander.0).unwrap();
    let state_path = dir.join("tactical-lesson.json");
    crate::support::state::write(
        &state_path,
        r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#,
    )
    .unwrap();
    let player = PlayerState::load(
        &state_path,
        Region::Jp,
        AuthenticatedProfile {
            account_id: commander.0,
            commander_id: commander.0,
            level: 1,
        },
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    let inventory = Inventory::import_packets(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap();
    assert!(
        player
            .write(Some(commander.0), |doc| {
                doc.inventory = Some(
                    inventory
                        .grant(
                            &doc.inventory.clone().unwrap_or_default(),
                            &[Drop {
                                kind: DropKind::Item,
                                id: 16001,
                                count: 10,
                            }],
                        )
                        .unwrap(),
                );
                Ok::<_, ()>(())
            })
            .unwrap()
            .is_ok()
    );
    let ctx = Ctx {
        player_state: Some(&player),
        grant: None,
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &clock,
    };
    let ships = Sc12001::decode(snapshot.payload(12001).unwrap()).unwrap();
    let ship = ships.shiplist.iter().find(|ship| ship.id == 1).unwrap();
    let skill_id = ship.skill_id_list[0].skill_id;
    let router = router();
    let session = Session {
        peer: "127.0.0.1:0".parse().unwrap(),
        authenticated: Some(commander.0),
    };
    let send = |ctx: &Ctx<'_>, packet_id, payload| {
        let response = router
            .dispatch(
                ctx,
                &session,
                &Frame {
                    marker: 0,
                    packet_id,
                    packet_index: 1,
                    payload,
                },
            )
            .unwrap();
        assert_eq!(response.packet_id, packet_id + 1);
        response.payload
    };
    let login_academy = |now| {
        let login = player
            .read(Some(commander.0), |doc| {
                project(
                    &snapshot,
                    commander.0,
                    &Frame {
                        marker: 0,
                        packet_id: 11001,
                        packet_index: 1,
                        payload: vec![8, 1],
                    },
                    doc,
                    now,
                )
                .unwrap()
            })
            .unwrap();
        let mut input = login.as_slice();
        while let Some(frame) = read_frame(&mut input).unwrap() {
            if frame.packet_id == 22001 {
                return Sc22001::decode(frame.payload.as_slice()).unwrap();
            }
        }
        panic!("missing 22001");
    };
    let start = |ctx: &Ctx<'_>| {
        let response = send(
            ctx,
            22201,
            Cs22201 {
                room_id: 1,
                ship_id: ship.id,
                skill_pos: skill_id,
                item_id: 16001,
            }
            .encode_to_vec(),
        );
        let started = Sc22202::decode(response.as_slice()).unwrap();
        assert_eq!(started.result, 0);
        started.class_info.unwrap()
    };
    let accelerate = |ctx: &Ctx<'_>| {
        let response = send(ctx, 22014, Cs22014 { roomid: 1 }.encode_to_vec());
        Sc22015::decode(response.as_slice()).unwrap().result
    };
    assert_eq!(login_academy(clock.0).daily_finish_buff_cnt, 3);
    for used in 4..=10 {
        start(&ctx);
        assert_eq!(accelerate(&ctx), 0);
        let academy = login_academy(clock.0);
        assert_eq!(academy.daily_finish_buff_cnt, used);
        assert!(academy.skill_class_list.is_empty());
    }
    let lesson = start(&ctx);
    assert_eq!(accelerate(&ctx), 1);
    assert_eq!(
        login_academy(clock.0).skill_class_list.as_slice(),
        std::slice::from_ref(&lesson)
    );
    let halfway = FixedClock(lesson.start_time + (lesson.finish_time - lesson.start_time) / 2);
    let halfway_ctx = Ctx {
        clock: &halfway,
        ..ctx
    };
    let response = send(
        &halfway_ctx,
        22203,
        Cs22203 {
            room_id: lesson.room_id,
            r#type: 1,
        }
        .encode_to_vec(),
    );
    let cancel = Sc22204::decode(response.as_slice()).unwrap();
    assert_eq!((cancel.result, cancel.exp), (0, Some(lesson.exp / 2)));
    let academy = login_academy(halfway.0);
    assert_eq!(academy.daily_finish_buff_cnt, 10);
    assert!(academy.skill_class_list.is_empty());
    let next_day = FixedClock(clock.0 + 86_400);
    let next_day_ctx = Ctx {
        clock: &next_day,
        ..ctx
    };
    assert_eq!(login_academy(next_day.0).daily_finish_buff_cnt, 0);
    start(&next_day_ctx);
    assert_eq!(accelerate(&next_day_ctx), 0);
    assert_eq!(accelerate(&next_day_ctx), 1);
    assert_eq!(login_academy(next_day.0).daily_finish_buff_cnt, 1);
    let expired = FixedClock(activities.activity_list[0].stop_time);
    let expired_ctx = Ctx {
        clock: &expired,
        ..ctx
    };
    let lesson = start(&expired_ctx);
    assert_eq!(accelerate(&expired_ctx), 1);
    let academy = login_academy(expired.0);
    assert_eq!(academy.daily_finish_buff_cnt, 0);
    assert_eq!(academy.skill_class_list, [lesson]);
}
