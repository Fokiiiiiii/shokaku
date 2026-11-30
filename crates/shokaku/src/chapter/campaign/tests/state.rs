use super::super::engagement::{BattleResponse, battle_fleet, settle_battle};
use super::super::{
    encounters::{chapter_random_index, spawn_boss, spawn_next_wave},
    map_actions::collect_box,
};

use super::super::fleet_selection::valid_fleet;

use super::super::fleet_supply::{repair_count, repair_group, supply_group};

use super::super::navigation::path;

use super::super::progress::project_hard_daily;

use super::super::session::{
    BOSS, BOX_CELL, ChapterCell, ChapterGroup, ChapterShip, CurrentChapter, ENEMY, FULL_HP,
    deserialize_session, pos, store_chapter,
};

use super::super::sortie_map::build_chapter;

use crate::player::document::PlayerDocument;

use serde::Deserialize;

use shokaku_core::proto;

use prost::Message;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn creates_playable_chapter_and_finds_walkable_path() {
    let row = serde_json::json!({"time":100,"ammo_total":5,"grids":[[0,0,true,1],[0,1,true,0],[0,2,true,6],[0,3,true,8]],"expedition_id_weight_list":[[101010,10]],"boss_refresh":1});
    let fleet = proto::FleetInfo {
        id: 1,
        main_team: vec![proto::TeamInfo {
            id: 1,
            ship_list: vec![77],
            commander_main: None,
            commander_sub: None,
        }],
        submarine_team: Vec::new(),
        support_team: Vec::new(),
    };
    let chapter = build_chapter(101, &row, fleet, 50).unwrap();
    assert_eq!(chapter.cell_list[2].item_type, Some(ENEMY));
    assert_eq!(chapter.main_group_list[0].ship_list[0].hp_rant, FULL_HP);
    let path = path(&chapter, (0, 0), (0, 2), &row).unwrap();
    assert_eq!(path, vec![(0, 1), (0, 2)]);
    assert_eq!(
        CurrentChapter::decode(chapter.encode_to_vec().as_slice())
            .unwrap()
            .id,
        101
    );
}

#[test]
fn chapter_path_respects_restored_grid_flags() {
    let chapter = CurrentChapter::default();
    let legacy = serde_json::json!({"grids": [[0,0,null,1],[0,1,null,0],[0,2,null,6]]});
    let blocked = serde_json::json!({"grids": [[0,0,true,1],[0,1,false,0],[0,2,true,6]]});
    let oriented = serde_json::json!({"grids": [[0,0,true,1],[0,1,1,0],[0,2,true,6]]});
    assert_eq!(
        path(&chapter, (0, 0), (0, 2), &legacy),
        Some(vec![(0, 1), (0, 2)])
    );
    assert_eq!(path(&chapter, (0, 0), (0, 2), &blocked), None);
    assert_eq!(path(&chapter, (0, 0), (0, 2), &oriented), None);
    assert_eq!(
        path(&chapter, (0, 2), (0, 0), &oriented),
        Some(vec![(0, 1), (0, 0)])
    );
}

#[test]
fn battle_completion_advances_wave_then_spawns_boss() {
    let template = serde_json::json!({
        "grids": [[0,0,true,1],[0,1,true,6],[0,2,true,6],[0,3,true,8]],
        "enemy_refresh": [1,1],
        "elite_refresh": [0,0],
        "boss_refresh": 2,
        "expedition_id_weight_list": [[101010,1],[101011,1]],
        "boss_expedition_id": [101000]
    });
    let fleet = proto::FleetInfo {
        id: 1,
        main_team: vec![proto::TeamInfo {
            id: 1,
            ship_list: vec![77],
            commander_main: None,
            commander_sub: None,
        }],
        submarine_team: Vec::new(),
        support_team: Vec::new(),
    };
    let mut chapter = build_chapter(101, &template, fleet, 50).unwrap();
    let first = chapter
        .cell_list
        .iter_mut()
        .find(|cell| cell.item_type == Some(ENEMY))
        .unwrap();
    first.item_flag = Some(1);
    chapter.kill_count = 1;
    let next = spawn_next_wave(&mut chapter, &template);
    assert_eq!(next.len(), 1);
    assert_eq!(next[0].item_type, Some(ENEMY));
    assert_eq!(
        next[0].item_id,
        Some(101010 + chapter_random_index(101, 1, 2) as u32)
    );
    assert_eq!(spawn_boss(&mut chapter, &template), None);

    let second = chapter
        .cell_list
        .iter_mut()
        .find(|cell| cell.item_type == Some(ENEMY) && cell.item_flag == Some(0))
        .unwrap();
    second.item_flag = Some(1);
    chapter.kill_count = 2;
    assert!(spawn_next_wave(&mut chapter, &template).is_empty());
    let boss = spawn_boss(&mut chapter, &template).unwrap();
    assert_eq!(boss.item_type, Some(BOSS));
    assert_eq!(boss.item_id, Some(101000));
    assert_eq!(spawn_boss(&mut chapter, &template), None);
}

#[test]
fn scenario_battle_persists_hp_ammo_and_enemy_before_wave_update() {
    let template = serde_json::json!({
        "grids": [[0,0,true,1],[0,1,true,6],[0,2,true,8]],
        "enemy_refresh": [1], "boss_refresh": 1,
        "expedition_id_weight_list": [[101010,1]], "boss_expedition_id": [101000]
    });
    let fleet = proto::FleetInfo {
        id: 1,
        main_team: vec![proto::TeamInfo {
            id: 1,
            ship_list: vec![77],
            commander_main: None,
            commander_sub: None,
        }],
        submarine_team: Vec::new(),
        support_team: Vec::new(),
    };
    let mut chapter = build_chapter(101, &template, fleet, 50).unwrap();
    chapter.main_group_list[0].pos = pos(0, 1);
    let mut doc = PlayerDocument {
        chapter_session: Some(chapter.encode_to_vec()),
        ..Default::default()
    };
    assert!(battle_fleet(&doc, 101010, &[77]));
    assert!(!battle_fleet(&doc, 101010, &[78]));
    let stats = vec![
        proto::Statisticsinfo {
            ship_id: 77,
            damage_cause: 20,
            damage_caused: 0,
            hp_rest: 7000,
            max_damage_once: 0,
            ship_gear_score: 0,
        },
        proto::Statisticsinfo {
            ship_id: 78,
            damage_cause: 10,
            damage_caused: 0,
            hp_rest: 8000,
            max_damage_once: 0,
            ship_gear_score: 0,
        },
    ];
    let mut fleet = chapter.submarine_group_list.clone();
    fleet.push(ChapterGroup {
        id: 2,
        ship_list: vec![ChapterShip {
            id: 78,
            hp_rant: FULL_HP,
        }],
        ..Default::default()
    });
    chapter.submarine_group_list = fleet;
    store_chapter(&mut doc, &chapter);
    assert!(battle_fleet(&doc, 101010, &[77, 78]));
    assert!(settle_battle(&mut doc, 101010, 1, &stats, Some(&template)));
    assert!(doc.chapter_battle_update.is_empty());
    assert!(battle_fleet(&doc, 101010, &[77, 78]));
    assert!(settle_battle(&mut doc, 101010, 4, &stats, Some(&template)));
    assert!(!settle_battle(&mut doc, 101010, 4, &stats, Some(&template)));
    let saved = CurrentChapter::decode(doc.chapter_session.unwrap().as_slice()).unwrap();
    assert_eq!(saved.main_group_list[0].ship_list[0].hp_rant, 7000);
    assert_eq!(saved.main_group_list[0].bullet, 3);
    assert_eq!(saved.submarine_group_list[0].ship_list[0].hp_rant, 8000);
    assert_eq!(saved.kill_count, 1);
    assert_eq!(saved.cell_list[1].item_flag, Some(1));
    assert_eq!(
        BattleResponse::decode(doc.chapter_battle_update.as_slice())
            .unwrap()
            .map_update[1]
            .item_id,
        Some(101000)
    );
    assert_eq!(saved.kill_count, 1);
}

#[test]
fn defeated_enemy_does_not_block_movement() {
    let template = serde_json::json!({
        "grids": [[0,0,true,1],[0,1,true,6],[0,2,true,0]],
        "expedition_id_weight_list": [[101010,1]]
    });
    let fleet = proto::FleetInfo {
        id: 1,
        main_team: vec![proto::TeamInfo {
            id: 1,
            ship_list: vec![77],
            commander_main: None,
            commander_sub: None,
        }],
        submarine_team: Vec::new(),
        support_team: Vec::new(),
    };
    let mut chapter = build_chapter(101, &template, fleet, 50).unwrap();
    assert_eq!(path(&chapter, (0, 0), (0, 2), &template), None);
    chapter.cell_list[1].item_flag = Some(1);
    assert_eq!(
        path(&chapter, (0, 0), (0, 2), &template),
        Some(vec![(0, 1), (0, 2)])
    );
}

#[test]
fn repair_and_supply_survive_session_encoding() {
    let at = pos(0, 0);
    let mut chapter = CurrentChapter {
        main_group_list: vec![ChapterGroup {
            id: 1,
            ship_list: vec![ChapterShip {
                id: 42,
                hp_rant: 2500,
            }],
            bullet: 1,
            pos: at.clone(),
            ..Default::default()
        }],
        cell_list: vec![ChapterCell {
            pos: at,
            item_type: Some(3),
            item_id: Some(2),
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut updates = Vec::new();
    repair_group(&mut chapter.main_group_list[0], FULL_HP, &mut updates);
    assert_eq!(
        updates,
        vec![ChapterShip {
            id: 42,
            hp_rant: FULL_HP
        }]
    );
    assert!(supply_group(&mut chapter, 1, 5).is_some());
    assert!(supply_group(&mut chapter, 1, 5).is_none());
    let saved = CurrentChapter::decode(chapter.encode_to_vec().as_slice()).unwrap();
    assert_eq!(saved.main_group_list[0].ship_list, updates);
    assert_eq!(saved.main_group_list[0].bullet, 3);
    assert_eq!(saved.cell_list[0].item_id, Some(0));
}

#[test]
fn hard_daily_quota_and_chapter_count_reset_at_next_day() {
    let baseline = proto::Sc13201::default().encode_to_vec();
    let doc = PlayerDocument {
        region: "JP".to_owned(),
        chapter_repairs: Some((crate::meowfficer::economy::day(1_700_000_000, "JP"), 1)),
        chapter_daily: Some((crate::meowfficer::economy::day(1_700_000_000, "JP"), 2)),
        chapter_clear_days: BTreeMap::from([(
            20_101,
            crate::meowfficer::economy::day(1_700_000_000, "JP"),
        )]),
        chapter_progress: BTreeMap::from([(
            20_101,
            proto::Chapterinfo {
                id: 20_101,
                today_defeat_count: 2,
                ..Default::default()
            }
            .encode_to_vec(),
        )]),
        ..Default::default()
    };
    let projected = |now| {
        proto::Sc13201::decode(project_hard_daily(&baseline, &doc, now).unwrap().as_slice())
            .unwrap()
    };
    let today = projected(1_700_000_000);
    assert_eq!(today.elite_expedition_count, 2);
    assert_eq!(today.chapter_count_list[0].count, 2);
    assert_eq!(repair_count(&doc, 1_700_000_000, None), 1);
    let tomorrow = projected(1_700_086_400);
    assert_eq!(tomorrow.elite_expedition_count, 0);
    assert!(tomorrow.chapter_count_list.is_empty());
    assert_eq!(repair_count(&doc, 1_700_086_400, Some(&[8, 1])), 0);
}

#[test]
fn box_operation_clears_the_collected_cell_for_map_update() {
    let mut chapter = CurrentChapter {
        id: 1,
        time: 0,
        cell_list: vec![ChapterCell {
            pos: pos(2, 3),
            item_type: Some(BOX_CELL),
            item_id: Some(9001),
            item_flag: Some(0),
            item_data: Some(0),
            extra_id: None,
        }],
        main_group_list: vec![ChapterGroup {
            id: 7,
            ship_list: Vec::new(),
            pos: pos(2, 3),
            step_count: 0,
            bullet: 0,
            start_pos: pos(2, 3),
            commander_list: Vec::new(),
            move_step_down: 0,
            kill_count: 0,
            fleet_id: 1,
            vision_lv: 0,
            strategy_ids: Vec::new(),
            used_strategies: Vec::new(),
            box_strategies: Vec::new(),
        }],
        round: 0,
        submarine_auto: None,
        model_act_count: None,
        loop_flag: None,
        cell_flag_list: Vec::new(),
        chapter_hp: 0,
        kill_count: 0,
        init_ship_count: 0,
        continuous_kill_count: 0,
        fleet_duties: Vec::new(),
        move_step_count: 0,
        start_time: 0,
        operation_buff: Vec::new(),
        submarine_group_list: Vec::new(),
        ..Default::default()
    };

    let update = collect_box(&mut chapter, 7).unwrap();
    assert_eq!(update.item_type, Some(BOX_CELL));
    assert_eq!(chapter.cell_list[0].item_id, Some(0));
    assert_eq!(collect_box(&mut chapter, 7), None);
}

#[test]
fn fleet_validation_checks_ownership_and_duplicates() {
    let fleet = proto::FleetInfo {
        id: 1,
        main_team: vec![proto::TeamInfo {
            id: 1,
            ship_list: vec![7, 8],
            commander_main: None,
            commander_sub: None,
        }],
        submarine_team: Vec::new(),
        support_team: Vec::new(),
    };
    assert!(valid_fleet(&fleet, &BTreeSet::from([7, 8])));
    assert!(!valid_fleet(&fleet, &BTreeSet::from([7])));
}

#[test]
fn saved_session_deserialization_rejects_malformed_state() {
    #[derive(Deserialize, serde::Serialize)]
    struct Saved {
        #[serde(deserialize_with = "deserialize_session")]
        chapter_session: Option<Vec<u8>>,
    }

    let chapter = build_chapter(
        101,
        &serde_json::json!({"grids":[[0,0,true,1]],"enemy_refresh":[0]}),
        proto::FleetInfo {
            id: 1,
            main_team: vec![proto::TeamInfo {
                id: 1,
                ship_list: vec![7],
                commander_main: None,
                commander_sub: None,
            }],
            submarine_team: Vec::new(),
            support_team: Vec::new(),
        },
        10,
    )
    .unwrap();
    let saved = Saved {
        chapter_session: Some(chapter.encode_to_vec()),
    };
    let serialized = serde_json::to_value(&saved).unwrap();
    let restored: Saved = serde_json::from_value(serialized).unwrap();
    assert_eq!(
        CurrentChapter::decode(restored.chapter_session.unwrap().as_slice())
            .unwrap()
            .id,
        101
    );
    let malformed = serde_json::json!({"chapter_session":[255]});
    assert!(serde_json::from_value::<Saved>(malformed).is_err());
}
