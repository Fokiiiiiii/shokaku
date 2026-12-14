use super::super::engagement::{BattleRequest, battle_result};

use super::super::fleet_selection::{FleetRequest, tracking};

use super::super::progress::project_campaign_extras;

use super::super::session::{BOSS, CurrentChapter, ENEMY, num};

use super::super::operations::{OP_RETREAT, OpRequest, operation};

use super::operations::move_to_target;

use crate::inventory::ledger::{DropKind, Inventory};

use crate::network::router::{Commander, Ctx};

use shokaku_core::proto;

use prost::Message;
use std::collections::BTreeSet;

#[test]
fn created_account_starts_real_first_chapter() {
    let Ok(path) = std::env::var("SHOKAKU_TEST_GAMEDATA") else {
        eprintln!("skipped: SHOKAKU_TEST_GAMEDATA is not set");
        return;
    };
    let data = crate::player::gamedata::GameData::load(path).unwrap();
    let snapshot = crate::login::new_account::generate_created(
        crate::login::new_account::NewAccount {
            name: "Player".into(),
            ship_id: 301051,
            account_id: 77,
            now: 1_700_000_000,
        },
        &data,
        crate::login::Region::Jp,
    )
    .unwrap();
    let path = std::env::temp_dir().join(format!(
        "shokaku-chapter-created-{}.json",
        std::process::id()
    ));
    std::fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
    let player = crate::player::state::PlayerState::load(
        &path,
        crate::login::Region::Jp,
        crate::player::commander_lookup::AuthenticatedProfile {
            account_id: 77,
            commander_id: 77,
            level: 1,
        },
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    let clock = crate::network::router::FixedClock(1_700_000_000);
    let ctx = Ctx {
        player_state: Some(&player),
        grant: None,
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &clock,
    };
    for payload in [vec![8, 1, 16, 1], vec![8, 11, 16, 2]] {
        let request = crate::protocol::Frame {
            marker: 0,
            packet_id: 12102,
            packet_index: 1,
            payload,
        };
        let response = player
            .respond_fleet_with_created_snapshot(&request, Some(77), Some(&snapshot), None)
            .unwrap();
        assert!(crate::fleet::formation::successful(
            &crate::protocol::read_frame(&mut response.as_slice())
                .unwrap()
                .unwrap()
        ));
    }
    let fleet = proto::FleetInfo {
        id: 1,
        main_team: vec![proto::TeamInfo {
            id: 1,
            ship_list: vec![1, 2],
            commander_main: None,
            commander_sub: None,
        }],
        submarine_team: vec![],
        support_team: vec![],
    };
    let response = tracking(
        &ctx,
        Commander(77),
        FleetRequest {
            id: 101,
            fleet: Some(fleet.encode_to_vec()),
            operation_item: None,
            loop_flag: None,
            fleet_duties: vec![],
        },
    )
    .unwrap();
    assert_eq!(response.result, 0);
    let chapter = CurrentChapter::decode(response.current_chapter.unwrap().as_slice()).unwrap();
    assert_eq!(
        chapter.time,
        chapter.start_time + num(&data.chapter_templates[&101], "time", 0)
    );
    let enemy = chapter
        .cell_list
        .iter()
        .find(|cell| cell.item_type == Some(ENEMY))
        .unwrap();
    assert_ne!(enemy.item_id, Some(0));
    move_to_target(&ctx, Commander(77), &enemy.pos);
    let enemy_id = enemy.item_id.unwrap();
    assert!(
        battle_result(&ctx, Commander(77), BattleRequest { arg: 0 })
            .unwrap()
            .map_update
            .is_empty()
    );
    let begin = crate::chapter::battle_packets::battle_begin(
        &ctx,
        Commander(77),
        proto::Cs40001 {
            system: 1,
            data: enemy_id,
            ship_id_list: vec![1, 2],
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(begin.result, 0);
    let finish = crate::chapter::battle_packets::battle_finish(
        &ctx,
        Commander(77),
        proto::Cs40003 {
            system: 1,
            data: enemy_id,
            key: begin.key.unwrap(),
            score: Some(4),
            statistics: [1, 2]
                .into_iter()
                .map(|ship_id| proto::Statisticsinfo {
                    ship_id,
                    hp_rest: 10000,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(finish.result, 0);
    assert_eq!(finish.ship_exp_list.len(), 2);
    assert!(!finish.drop_info.is_empty());
    let result = battle_result(&ctx, Commander(77), BattleRequest { arg: 0 }).unwrap();
    assert!(
        result
            .map_update
            .iter()
            .any(|cell| cell.item_type == Some(BOSS))
    );
    drop(player);
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}.lock", path.display()));
}

#[test]
fn created_account_clears_first_chapter_and_unlocks_second() {
    let Ok(path) = std::env::var("SHOKAKU_TEST_GAMEDATA") else {
        eprintln!("skipped: SHOKAKU_TEST_GAMEDATA is not set");
        return;
    };
    let data = crate::player::gamedata::GameData::load(path).unwrap();
    let snapshot = crate::login::new_account::generate_created(
        crate::login::new_account::NewAccount {
            name: "Player".into(),
            ship_id: 301051,
            account_id: 77,
            now: 1_700_000_000,
        },
        &data,
        crate::login::Region::Jp,
    )
    .unwrap();
    let path =
        std::env::temp_dir().join(format!("shokaku-chapter-clear-{}.json", std::process::id()));
    std::fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
    let player = crate::player::state::PlayerState::load(
        &path,
        crate::login::Region::Jp,
        crate::player::commander_lookup::AuthenticatedProfile {
            account_id: 77,
            commander_id: 77,
            level: 1,
        },
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    let clock = crate::network::router::FixedClock(1_700_000_000);
    let ctx = Ctx {
        player_state: Some(&player),
        grant: None,
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &clock,
    };
    for payload in [vec![8, 1, 16, 1], vec![8, 11, 16, 2]] {
        let request = crate::protocol::Frame {
            marker: 0,
            packet_id: 12102,
            packet_index: 1,
            payload,
        };
        let response = player
            .respond_fleet_with_created_snapshot(&request, Some(77), Some(&snapshot), None)
            .unwrap();
        assert!(crate::fleet::formation::successful(
            &crate::protocol::read_frame(&mut response.as_slice())
                .unwrap()
                .unwrap()
        ));
    }
    let fleet = proto::FleetInfo {
        id: 1,
        main_team: vec![proto::TeamInfo {
            id: 1,
            ship_list: vec![1, 2],
            commander_main: None,
            commander_sub: None,
        }],
        submarine_team: vec![],
        support_team: vec![],
    };
    let response = tracking(
        &ctx,
        Commander(77),
        FleetRequest {
            id: 101,
            fleet: Some(fleet.encode_to_vec()),
            operation_item: None,
            loop_flag: None,
            fleet_duties: vec![],
        },
    )
    .unwrap();
    assert_eq!(response.result, 0);
    let chapter = CurrentChapter::decode(response.current_chapter.unwrap().as_slice()).unwrap();
    let enemy = chapter
        .cell_list
        .iter()
        .find(|cell| cell.item_type == Some(ENEMY))
        .unwrap();
    assert_ne!(enemy.item_id, Some(0));
    move_to_target(&ctx, Commander(77), &enemy.pos);
    let enemy_id = enemy.item_id.unwrap();
    let begin = crate::chapter::battle_packets::battle_begin(
        &ctx,
        Commander(77),
        proto::Cs40001 {
            system: 1,
            data: enemy_id,
            ship_id_list: vec![1, 2],
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(begin.result, 0);
    let finish = crate::chapter::battle_packets::battle_finish(
        &ctx,
        Commander(77),
        proto::Cs40003 {
            system: 1,
            data: enemy_id,
            key: begin.key.unwrap(),
            score: Some(4),
            statistics: [1, 2]
                .into_iter()
                .map(|ship_id| proto::Statisticsinfo {
                    ship_id,
                    hp_rest: 10000,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(finish.result, 0);
    assert_eq!(finish.ship_exp_list.len(), 2);
    assert!(!finish.drop_info.is_empty());
    let result = battle_result(&ctx, Commander(77), BattleRequest { arg: 0 }).unwrap();
    assert!(
        result
            .map_update
            .iter()
            .any(|cell| cell.item_type == Some(BOSS))
    );
    let login = crate::protocol::Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 0,
        payload: vec![8, 1],
    };
    let projected = player
        .read(Some(77), |doc| {
            crate::login::projection::project_with_data(
                &snapshot,
                77,
                &login,
                doc,
                1_700_000_000,
                None,
                &Default::default(),
                Some(&data),
            )
        })
        .unwrap()
        .unwrap();
    let mut frames = projected.as_slice();
    let mut groups = BTreeSet::new();
    while let Some(frame) = crate::protocol::read_frame(&mut frames).unwrap() {
        if frame.packet_id == 17001 {
            groups.extend(
                proto::Sc17001::decode(frame.payload.as_slice())
                    .unwrap()
                    .ship_info_list
                    .into_iter()
                    .map(|entry| entry.id),
            );
        }
    }
    assert!(groups.contains(&30105));
    assert!(groups.contains(&10601));
    assert!(groups.contains(&30705));
    let boss = result
        .map_update
        .iter()
        .find(|cell| cell.item_type == Some(BOSS))
        .unwrap();
    move_to_target(&ctx, Commander(77), &boss.pos);
    let boss_id = boss.item_id.unwrap();
    let begin = crate::chapter::battle_packets::battle_begin(
        &ctx,
        Commander(77),
        proto::Cs40001 {
            system: 1,
            data: boss_id,
            ship_id_list: vec![1, 2],
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(begin.result, 0);
    let finish = crate::chapter::battle_packets::battle_finish(
        &ctx,
        Commander(77),
        proto::Cs40003 {
            system: 1,
            data: boss_id,
            key: begin.key.unwrap(),
            score: Some(4),
            statistics: [1, 2]
                .into_iter()
                .map(|ship_id| proto::Statisticsinfo {
                    ship_id,
                    hp_rest: 10000,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(finish.result, 0);
    assert!(
        finish
            .ship_exp_list
            .iter()
            .all(|entry| entry.intimacy == 10000 && entry.energy == 0)
    );
    let ship_drop = finish
        .drop_info
        .iter()
        .find(|drop| drop.r#type == 4)
        .unwrap();
    assert_eq!(
        crate::chapter::queries::chapter_drop_ships(
            &ctx,
            Commander(77),
            proto::Cs13109 { id: 101 }
        )
        .unwrap()
        .drop_ship_list,
        vec![ship_drop.id]
    );
    battle_result(&ctx, Commander(77), BattleRequest { arg: 0 }).unwrap();
    let wiped_out = player
        .read(Some(77), |doc| {
            let chapter =
                CurrentChapter::decode(doc.chapter_session.as_ref().unwrap().as_slice()).unwrap();
            chapter
                .cell_list
                .iter()
                .filter(|cell| matches!(cell.item_type, Some(ENEMY | super::super::session::ELITE)))
                .all(|cell| cell.item_flag == Some(1))
        })
        .unwrap();
    let retreat = operation(
        &ctx,
        Commander(77),
        OpRequest {
            act: OP_RETREAT,
            group_id: 0,
            arg1: Some(1),
            arg2: None,
            arg3: None,
            arg4: None,
            arg5: None,
        },
    )
    .unwrap();
    assert_eq!(retreat.result, 0);
    assert_eq!(retreat.auto_battle_time_update, Some(1));
    let progress = player
        .read(Some(77), |doc| {
            proto::Chapterinfo::decode(doc.chapter_progress.get(&101).unwrap().as_slice()).unwrap()
        })
        .unwrap();
    assert_eq!(progress.progress, 100);
    assert_eq!(progress.kill_boss_count, 1);
    assert_eq!(progress.take_box_count, u32::from(wiped_out));
    let before = player
        .write(Some(77), |doc| {
            doc.chapter_auto_time = Some(crate::chapter::auto_time::AutoTime {
                day: crate::meowfficer::economy::day(clock.0, &doc.region),
                extra: 0,
                tickets: vec![crate::chapter::auto_time::Ticket {
                    kind: 1,
                    expires: clock.0 + 3600,
                    count: 1,
                }],
            });
            Ok::<_, ()>(doc.inventory.clone().unwrap_or_default())
        })
        .unwrap()
        .ok()
        .unwrap();
    let start = crate::chapter::auto::start(
        &ctx,
        Commander(77),
        proto::Cs13012 {
            r#type: 1,
            id: 101,
            num: 1,
            ticket_num: 1,
        },
    )
    .unwrap();
    assert_eq!(start.result, 0);
    let base = Inventory::starting(&snapshot).unwrap();
    let before = base.effective(&before);
    player
        .read(Some(77), |doc| {
            let after = base.effective(doc.inventory.as_ref().unwrap());
            assert_eq!(
                before.balance(DropKind::Resource, 2) - after.balance(DropKind::Resource, 2),
                16
            );
            assert_eq!(
                after.balance(DropKind::Resource, 4),
                before.balance(DropKind::Resource, 4)
            );
            let projected =
                project_campaign_extras(snapshot.payload(13001).unwrap().to_vec(), doc, clock.0)
                    .unwrap();
            let projected = proto::Sc13001::decode(projected.as_slice()).unwrap();
            assert!(
                projected
                    .chapter_auto_record_list
                    .iter()
                    .any(|r| r.id == 101 && r.seconds == 1)
            );
        })
        .unwrap();
    let after = crate::network::router::FixedClock(clock.0 + 1);
    let after_ctx = Ctx {
        clock: &after,
        ..ctx
    };
    let completed =
        crate::chapter::auto::end(&after_ctx, Commander(77), proto::Cs13014 { num: 1 }).unwrap();
    assert_eq!(completed.class_exp, 5);
    let proficiency = player
        .read(Some(77), |doc| {
            doc.academy.as_ref().unwrap().auto_proficiency
        })
        .unwrap();
    assert_eq!(proficiency, Some(5));
    let ship = crate::fleet::naval_academy::ship_from_state(&ctx, Commander(77), 1).unwrap();
    let skill = ship.skill_id_list.first().unwrap();
    let inventory = Inventory::starting(&snapshot).unwrap();
    let ledger_before = crate::fleet::naval_academy::with_state(&ctx, Commander(77), |doc| {
        let ledger = inventory
            .grant(
                &doc.inventory.clone().unwrap_or_default(),
                &[
                    crate::inventory::ledger::Drop {
                        kind: DropKind::Item,
                        id: 16001,
                        count: 1,
                    },
                    crate::inventory::ledger::Drop {
                        kind: DropKind::Item,
                        id: 61001,
                        count: 1,
                    },
                ],
            )
            .map_err(|_| ())?;
        doc.inventory = Some(ledger.clone());
        Ok(ledger)
    })
    .unwrap()
    .unwrap();
    let lesson = crate::fleet::tactical_lessons::start_lesson(
        &ctx,
        Commander(77),
        proto::Cs22201 {
            room_id: 1,
            skill_pos: skill.skill_id,
            ship_id: 1,
            item_id: 16001,
        },
    )
    .unwrap();
    assert_eq!(lesson.result, 0);
    let finish_clock = crate::network::router::FixedClock(lesson.class_info.unwrap().finish_time);
    let finish = crate::fleet::tactical_lessons::end_lesson(
        &Ctx {
            clock: &finish_clock,
            ..ctx
        },
        Commander(77),
        proto::Cs22203 {
            room_id: 1,
            r#type: 0,
        },
    )
    .unwrap();
    assert_eq!(finish.result, 0);
    player
        .read(Some(77), |doc| {
            let academy = doc.academy.as_ref().unwrap();
            let packet = crate::fleet::naval_academy::project_academy(
                snapshot.payload(22001).unwrap(),
                academy,
                "JP",
                clock.0,
            )
            .unwrap();
            let packet = proto::Sc22001::decode(packet.as_slice()).unwrap();
            assert!(packet.skill_class_list.is_empty());
            assert_eq!(
                (packet.daily_finish_buff_cnt, packet.class.proficiency),
                (0, 5)
            );
        })
        .unwrap();
    let updated = crate::fleet::naval_academy::ship_from_state(&ctx, Commander(77), 1).unwrap();
    let updated = updated
        .skill_id_list
        .iter()
        .find(|updated| updated.skill_id == skill.skill_id)
        .unwrap();
    assert!((updated.skill_lv, updated.skill_exp) > (skill.skill_lv, skill.skill_exp));
    let mut request = FleetRequest {
        id: 102,
        fleet: Some(
            proto::FleetInfo {
                id: 1,
                main_team: vec![proto::TeamInfo {
                    id: 1,
                    ship_list: vec![1, 2],
                    commander_main: None,
                    commander_sub: None,
                }],
                submarine_team: vec![],
                support_team: vec![],
            }
            .encode_to_vec(),
        ),
        operation_item: Some(61001),
        loop_flag: None,
        fleet_duties: vec![],
    }
    .encode_to_vec();
    request.extend_from_slice(&[0x2a, 4, 8, 1, 16, 1]);
    let request = FleetRequest::decode(request.as_slice()).unwrap();
    let next = tracking(&ctx, Commander(77), request).unwrap();
    assert_eq!(next.result, 0);
    let bytes = next.current_chapter.unwrap();
    assert!(
        bytes
            .windows(7)
            .any(|field| field == [0xaa, 1, 4, 8, 1, 16, 1])
    );
    let active = CurrentChapter::decode(bytes.as_slice()).unwrap();
    assert!(active.operation_buff.contains(&5));
    player
        .read(Some(77), |doc| {
            assert_eq!(doc.chapter_session.as_deref(), Some(bytes.as_slice()));
            let before = inventory.effective(&ledger_before);
            let after = inventory.effective(doc.inventory.as_ref().unwrap());
            assert_eq!(
                before.balance(DropKind::Item, 61001) - after.balance(DropKind::Item, 61001),
                1
            );
            assert_eq!(
                before.balance(DropKind::Resource, 2) - after.balance(DropKind::Resource, 2),
                u64::from(num(&data.chapter_templates[&102], "oil", 0)) * 2
            );
        })
        .unwrap();
    drop(player);
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}.lock", path.display()));
}
