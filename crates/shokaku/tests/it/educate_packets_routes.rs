use crate::common;

use prost::Message;
use shokaku::{
    educate::lifecycle as educate_lifecycle,
    educate::plans_and_site_progress as educate_actions,
    educate::{child_preferences, child_shop, random_site_options, target_progress},
    login::{Region, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    operations::challenge_requests,
    player::gamedata::GameData,
    player::state::PlayerState,
    proto::{
        ChildAttr, ChildInfo, ChildProgress, ChildShopGoods, ChildTask, ChildTime, Cs27000,
        Cs27002, Cs27019, Cs27031, Cs27033, Cs27035, Cs27037, Cs27039, Cs27041, Cs27043, Cs27045,
    },
};

#[test]
fn educate_profile_shop_target_award_and_task_progress_persist() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let state = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    let clock = FixedClock(3_000_000);
    let data = std::env::var_os("SHOKAKU_TEST_GAMEDATA").map(|path| GameData::load(path).unwrap());
    let ctx = Ctx {
        grant: None,
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: data.as_ref(),
        clock: &clock,
    };
    let commander = Commander(190001);
    assert_eq!(
        challenge_requests::educate_request(&ctx, commander, Cs27000 { r#type: 1 })
            .unwrap()
            .result,
        0
    );
    assert_eq!(
        educate_lifecycle::set_target(&ctx, commander, Cs27019 { id: 1 })
            .unwrap()
            .result,
        0
    );
    assert_eq!(
        child_preferences::set_call_name(
            &ctx,
            commander,
            Cs27031 {
                name: "指揮官".into()
            }
        )
        .unwrap()
        .result,
        0
    );
    for name in ["TB", "あいうえおかきく", "TB\n1"] {
        assert_eq!(
            child_preferences::set_call_name(&ctx, commander, Cs27031 { name: name.into() })
                .unwrap()
                .result,
            1
        );
    }
    let shopping = child_shop::shopping(
        &ctx,
        commander,
        Cs27033 {
            shop_id: 2,
            goods: vec![ChildShopGoods { id: 2, num: 1 }],
        },
    )
    .unwrap();
    assert_eq!(shopping.result, 0);
    assert_eq!(shopping.drops[0].id, 2);
    assert_eq!(
        target_progress::get_target_award(&ctx, commander, Cs27035 { r#type: 0 })
            .unwrap()
            .result,
        0
    );
    assert!(
        state
            .write(Some(commander.0), |document| {
                let mut child = ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap();
                child.tasks.push(ChildTask {
                    id: 1001,
                    progress: 0,
                });
                document.educate = Some(child.encode_to_vec());
                Ok::<_, ()>(())
            })
            .is_some_and(|result| result.is_ok())
    );
    assert_eq!(
        target_progress::add_task_progress(
            &ctx,
            commander,
            Cs27037 {
                type_1: 1,
                progresses: vec![ChildProgress {
                    task_id: 1001,
                    progress: 1
                }],
            }
        )
        .unwrap()
        .result,
        0
    );
    let child = state
        .read(Some(commander.0), |document| {
            ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap()
        })
        .unwrap();
    assert_eq!(child.user_name, "指揮官");
    assert_eq!(child.money, if data.is_some() { 65 } else { 5 });
    if data.is_some() {
        assert_eq!(child.mood, 60);
        assert_eq!(
            child.attrs.iter().find(|attr| attr.id == 101).unwrap().val,
            20
        );
    }
    assert_eq!(child.had_target_stage_award, 1);
    assert_eq!(
        target_progress::get_target_award(&ctx, commander, Cs27035 { r#type: 0 })
            .unwrap()
            .result,
        1
    );
    assert_eq!(child.tasks[0].progress, 1);
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn educate_extra_attr_character_shop_data_and_options_work() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let state = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    let clock = FixedClock(3_000_000);
    let data = std::env::var_os("SHOKAKU_TEST_GAMEDATA").map(|path| GameData::load(path).unwrap());
    let ctx = Ctx {
        grant: None,
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: data.as_ref(),
        clock: &clock,
    };
    let commander = Commander(190001);
    assert_eq!(
        challenge_requests::educate_request(&ctx, commander, Cs27000 { r#type: 1 })
            .unwrap()
            .result,
        0
    );
    assert!(
        state
            .write(Some(commander.0), |document| {
                let mut child = ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap();
                if let Some(attr) = child.attrs.iter_mut().find(|attr| attr.id == 101) {
                    attr.val = 10;
                } else {
                    child.attrs.push(ChildAttr { id: 101, val: 10 });
                }
                document.educate = Some(child.encode_to_vec());
                Ok::<_, ()>(())
            })
            .is_some_and(|result| result.is_ok())
    );
    for (attr_id, expected) in [(101, 1), (201, 0), (202, 1)] {
        assert_eq!(
            target_progress::add_extra_attr(&ctx, commander, Cs27039 { attr_id })
                .unwrap()
                .result,
            expected
        );
    }
    assert_eq!(
        child_preferences::change_character(&ctx, commander, Cs27041 { ending_id: 9001 })
            .unwrap()
            .result,
        0
    );
    let shop = child_shop::get_shop_data(&ctx, commander, Cs27043 { shop_id: 2 }).unwrap();
    assert_eq!(shop.result, 0);
    assert_eq!(shop.shop_data.shop_id, 2);
    assert_eq!(shop.shop_data.goods.len(), 5);
    let options =
        random_site_options::get_random_options(&ctx, commander, Cs27045 { r#type: 1 }).unwrap();
    assert_eq!(options.result, 0);
    assert_eq!(options.opts.len(), 2);
    let (character, child) = state
        .read(Some(commander.0), |document| {
            (
                document.educate_character,
                ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap(),
            )
        })
        .unwrap();
    assert_eq!(character, Some(9001));
    drop(state);
    let restored = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(commander.0).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    assert!(
        restored
            .write(Some(commander.0), |doc| {
                doc.commission_completion_count = Some(23);
                doc.chat_room_id = Some(7);
                Ok::<_, ()>(())
            })
            .is_some_and(|result| result.is_ok())
    );
    let login = shokaku::protocol::Frame {
        packet_id: 11001,
        packet_index: 1,
        marker: 0,
        payload: vec![8, 0],
    };
    let replay = restored
        .read(Some(commander.0), |doc| {
            shokaku::login::projection::project(&snapshot, commander.0, &login, doc, clock.0)
        })
        .unwrap()
        .unwrap();
    let mut frames = replay.as_slice();
    let profile = loop {
        let frame = shokaku::protocol::read_frame(&mut frames).unwrap().unwrap();
        if frame.packet_id == 11003 {
            break shokaku::proto::Sc11003::decode(frame.payload.as_slice()).unwrap();
        }
    };
    assert_eq!(profile.child_display, 9001);
    assert_eq!(profile.collect_attack_count, 23);
    assert_eq!(profile.chat_room_id, 7);
    assert_eq!(child.had_adjustment, 1);
    assert_eq!(
        child.attrs.iter().find(|attr| attr.id == 101).unwrap().val,
        10
    );
    assert_eq!(
        child.attrs.iter().find(|attr| attr.id == 201).unwrap().val,
        5
    );
    drop(restored);
    std::fs::remove_file(state_path).unwrap();
}

#[test]
fn educate_shop_relogin_and_weekly_restock() {
    let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
        eprintln!("skipped: SHOKAKU_TEST_SNAPSHOT_FILE is not set");
        return;
    };
    let path = std::path::PathBuf::from(path);
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let state = PlayerState::load(
        &state_path,
        Region::Jp,
        snapshot.authenticated_profile(190001).unwrap(),
        snapshot.owned_ship_ids(),
    )
    .unwrap();
    let ctx = Ctx {
        grant: None,
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: None,
        clock: &FixedClock(3_000_000),
    };
    let commander = Commander(190001);
    let login = || {
        challenge_requests::educate_request(&ctx, commander, Cs27000 { r#type: 1 })
            .unwrap()
            .child
    };
    assert_eq!(login().shop.len(), 8);
    state
        .write(Some(commander.0), |document| {
            let mut child = ChildInfo::decode(document.educate.as_deref().unwrap()).unwrap();
            child.cur_time = ChildTime {
                month: 10,
                week: 4,
                day: 7,
            };
            child.money = 1_000;
            document.educate = Some(child.encode_to_vec());
            Ok::<_, ()>(())
        })
        .and_then(Result::ok)
        .unwrap();
    let buy = |shop_id, ids: &[u32]| {
        child_shop::shopping(
            &ctx,
            commander,
            Cs27033 {
                shop_id,
                goods: ids
                    .iter()
                    .map(|&id| ChildShopGoods { id, num: 1 })
                    .collect(),
            },
        )
        .unwrap()
        .result
    };
    let stock = |shop_id| {
        child_shop::get_shop_data(&ctx, commander, Cs27043 { shop_id })
            .unwrap()
            .shop_data
    };
    let remaining = |shop: &shokaku::proto::ChildShopData, id| {
        shop.goods.iter().find(|goods| goods.id == id).unwrap().num
    };
    assert_eq!(buy(2, &[21]), 1);
    assert_eq!(buy(2, &[2, 2]), 1);
    for (shop_id, id) in [(2, 2), (22, 1), (23, 6), (3, 21)] {
        assert_eq!(buy(shop_id, &[id]), 0);
        assert_eq!(buy(shop_id, &[id]), 1);
        assert_eq!(remaining(&stock(shop_id), id), 0);
    }
    let relogin = login();
    for shop in &relogin.shop {
        assert_eq!(*shop, stock(shop.shop_id));
    }
    assert_eq!(remaining(&stock(2), 3), 1);
    assert_eq!(buy(2, &[2]), 1);
    assert_eq!(
        educate_actions::execute_plans(&ctx, commander, Cs27002 { r#type: 1 })
            .unwrap()
            .result,
        0
    );
    let next = login();
    assert_eq!((next.cur_time.month, next.cur_time.week), (11, 1));
    for (shop_id, id) in [(2, 2), (22, 1), (23, 6)] {
        assert_eq!(remaining(&stock(shop_id), id), 1);
        assert_eq!(buy(shop_id, &[id]), 0);
        assert_eq!(remaining(&stock(shop_id), id), 0);
    }
    assert_eq!(remaining(&stock(3), 21), 0);
    assert_eq!(buy(3, &[21]), 1);
    std::fs::remove_file(state_path).unwrap();
}
