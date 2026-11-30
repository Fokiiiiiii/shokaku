use super::super::encounters::initialize_encounters;
use super::super::engagement::{BattleRequest, battle_result};

use super::super::navigation::resolve_ambush;

use super::super::session::{
    AMBUSH, BOSS, ChapterPos, CurrentChapter, NONE, pos, set_attachment, store_chapter,
};

use super::super::sortie_map::build_chapter;

use super::super::operations::{
    OP_AMBUSH, OP_BOX, OP_MOVE, OP_PRE_CLEAR, OP_SKIP_BATTLE, OP_STORY, OP_SUB_STRIKE, OP_SUPPLY,
    OpRequest, operation,
};

use crate::inventory::ledger::{DropKind, Inventory};

use crate::network::router::{Commander, Ctx};

use shokaku_core::proto;

use crate::player::gamedata::GameData;
use prost::Message;

pub(super) fn move_to_target(ctx: &Ctx<'_>, commander: Commander, target: &ChapterPos) {
    for _ in 0..10 {
        let moved = operation(
            ctx,
            commander,
            OpRequest {
                act: OP_MOVE,
                group_id: 1,
                arg1: Some(target.row),
                arg2: Some(target.column),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(moved.result, 0);
        if moved.move_path.last() == Some(target) {
            return;
        }
        assert!(
            moved
                .map_update
                .iter()
                .any(|cell| cell.item_type == Some(AMBUSH) && cell.item_flag == Some(2))
        );
        let evaded = operation(
            ctx,
            commander,
            OpRequest {
                act: OP_AMBUSH,
                group_id: 1,
                arg1: Some(1),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(evaded.result, 0);
        assert_eq!(evaded.map_update[0].item_flag, Some(1));
    }
    panic!("fleet did not reach the target");
}
#[test]
fn audit_operations_persist_rewards_ammo_story_and_battle_updates() {
    let dir = std::env::temp_dir().join(format!("shokaku-audit-s01-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let config = [
        ("gameset", "{}"),
        ("item_data_statistics", "{}"),
        ("ship_data_template", r#"{"101171":{"group_type":10117}}"#),
        ("ship_skin_template", "{}"),
        (
            "chapter_template",
            r#"{"102":{"grids":[[0,0,true,1],[0,1,true,2],[0,2,true,3],[0,3,true,0],[0,4,true,6],[0,5,true,8]],
            "box_list":[[0,1,[1]]],"box_refresh":[1],"ammo_total":5,"expedition_id_weight_list":[[1645011,100]],
            "boss_refresh":1,"boss_expedition_id":[2000],"misc_arg":[["submarine_support",7],["submarine_support_buff",[[1,9741],[4,9729]]]]}}"#,
        ),
        ("map_event_list", r#"{"102":{"event_list":[36,37]}}"#),
        (
            "map_event_template",
            r#"{"36":{"address":[0,3],"preinstall":0,"type":1,"memory":40045},
            "37":{"address":[0,0],"preinstall":4,"type":1,"memory":40046}}"#,
        ),
        (
            "box_data_template",
            r#"{"1":{"type":1,"effect_id":10001,"effect_arg":10002}}"#,
        ),
        (
            "drop_packs",
            r#"{"10001":{"drops":[[1,1,31]]},"10002":{"drops":[[1,1,7]]}}"#,
        ),
        (
            "expedition_data_template",
            r#"{"1645011":{"dungeon_id":0}}"#,
        ),
        (
            "ship_data_statistics",
            r#"{"101171":{"name":"Ship","nationality":1,"ammo":1}}"#,
        ),
    ];
    for (name, json) in config {
        std::fs::write(dir.join(format!("{name}.json")), json).unwrap();
    }
    let data = GameData::load(&dir).unwrap();
    let snapshot = crate::login::new_account::generate_created_without_data(
        crate::login::new_account::NewAccount {
            name: "Player".into(),
            ship_id: 101171,
            account_id: 77,
            now: 50,
        },
        crate::login::Region::Jp,
    )
    .unwrap();
    let path = dir.join("player.json");
    std::fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
    let load = || {
        crate::player::state::PlayerState::load(
            &path,
            crate::login::Region::Jp,
            snapshot.authenticated_profile(77).unwrap(),
            snapshot.owned_ship_ids(),
        )
        .unwrap()
    };
    let player = load();
    let ctx = Ctx {
        player_state: Some(&player),
        grant: None,
        snapshot: Some(&snapshot),
        gamedata: Some(&data),
        clock: &crate::network::router::FixedClock(50),
    };
    let commander = Commander(77);
    let template = &data.chapter_templates[&102];
    let fresh = || {
        let mut chapter = build_chapter(
            102,
            template,
            proto::FleetInfo {
                main_team: vec![proto::TeamInfo {
                    id: 1,
                    ship_list: vec![*snapshot.owned_ship_ids().first().unwrap()],
                    ..Default::default()
                }],
                ..Default::default()
            },
            50,
        )
        .unwrap();
        initialize_encounters(&mut chapter, template, &data);
        chapter
    };
    let place = |chapter: &mut CurrentChapter, column| {
        chapter.main_group_list[0].pos = pos(0, column);
        assert!(matches!(
            player.write(Some(77), |doc| {
                assert!(store_chapter(doc, chapter));
                Ok::<_, ()>(())
            }),
            Some(Ok(()))
        ));
    };
    let op = |act, group_id, arg1| {
        operation(
            &ctx,
            commander,
            OpRequest {
                act,
                group_id,
                arg1,
                ..Default::default()
            },
        )
        .unwrap()
    };
    let saved = || {
        player
            .read(Some(77), |doc| {
                CurrentChapter::decode(doc.chapter_session.as_deref().unwrap()).unwrap()
            })
            .unwrap()
    };
    let mut chapter = fresh();
    assert_eq!(chapter.cell_list[1].item_id, Some(1));
    assert_eq!(chapter.cell_list[3].item_id, Some(36));
    assert_eq!(chapter.cell_list[0].item_type, Some(NONE));

    place(&mut chapter, 1);
    let response = op(OP_BOX, 1, None);
    assert_eq!(
        (
            response.drop_list[0].number,
            response.extra_drop_list[0].number
        ),
        (31, 7)
    );
    assert_eq!(saved().cell_list[1].item_type, Some(NONE));
    assert_eq!(op(OP_BOX, 1, None).result, 1);
    let inventory = Inventory::from_login(
        snapshot.payload(11003).unwrap(),
        snapshot.payload(15001).unwrap(),
    )
    .unwrap();
    player
        .read(Some(77), |doc| {
            assert_eq!(
                inventory
                    .effective(doc.inventory.as_ref().unwrap())
                    .balance(DropKind::Resource, 1),
                inventory.balance(DropKind::Resource, 1) + 38
            );
        })
        .unwrap();

    chapter = saved();
    place(&mut chapter, 2);
    assert_eq!(op(OP_SUPPLY, 1, None).result, 0);
    chapter = saved();
    assert_eq!(
        (
            chapter.main_group_list[0].bullet,
            chapter.cell_list[2].item_id
        ),
        (6, Some(4))
    );

    place(&mut chapter, 3);
    assert_eq!(op(OP_STORY, 1, Some(1)).map_update[0].item_flag, Some(1));
    assert_eq!(op(OP_STORY, 1, Some(1)).result, 1);
    assert_eq!(saved().cell_list[3].item_flag, Some(1));

    chapter = saved();
    set_attachment(&mut chapter.cell_list[0], AMBUSH, 3000);
    chapter.cell_list[0].item_flag = Some(2);
    place(&mut chapter, 0);
    assert_eq!(op(OP_AMBUSH, 1, Some(0)).map_update[0].item_flag, Some(0));
    assert_eq!(saved().cell_list[0].item_flag, Some(0));
    assert_eq!(op(OP_AMBUSH, 1, Some(0)).result, 1);
    assert!(resolve_ambush(&mut chapter.cell_list[0], true).is_some());
    assert_eq!(chapter.cell_list[0].item_type, Some(NONE));

    chapter = fresh();
    place(&mut chapter, 4);
    assert_eq!(op(OP_PRE_CLEAR, 1, None).result, 0);
    assert_eq!(saved().cell_list[4].item_flag, Some(1));
    assert_eq!(saved().kill_count, 1);
    assert_eq!(op(OP_PRE_CLEAR, 1, None).result, 1);

    chapter = fresh();
    place(&mut chapter, 4);
    assert_eq!(op(OP_SKIP_BATTLE, 1, None).result, 0);
    assert_eq!(saved().main_group_list[0].bullet, 5);
    assert_eq!(
        battle_result(&ctx, commander, BattleRequest { arg: 1 })
            .unwrap()
            .map_update[0]
            .item_type,
        Some(BOSS)
    );

    chapter = saved();
    place(&mut chapter, 0);
    assert_eq!(op(OP_SUB_STRIKE, 0, Some(1)).buff_list, [9741]);
    assert_eq!(op(OP_SUB_STRIKE, 0, Some(1)).result, 1);
    drop(player);
    let reloaded = load();
    reloaded
        .read(Some(77), |doc| {
            let chapter = CurrentChapter::decode(doc.chapter_session.as_deref().unwrap()).unwrap();
            assert_eq!(chapter.buff_list, [9741]);
            assert_eq!(chapter.main_group_list[0].bullet, 5);
        })
        .unwrap();
    drop(reloaded);
    std::fs::remove_dir_all(dir).unwrap();
}
