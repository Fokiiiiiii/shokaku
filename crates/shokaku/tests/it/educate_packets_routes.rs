use crate::common;

use prost::Message;
use shokaku::{
    educate::lifecycle as educate_lifecycle,
    educate::packets as educate_packets,
    login::{Region, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    operations::challenge_requests,
    player::state::PlayerState,
    proto::{
        ChildAttr, ChildInfo, ChildProgress, ChildShopGoods, ChildTask, Cs27000, Cs27019, Cs27031,
        Cs27033, Cs27035, Cs27037, Cs27039, Cs27041, Cs27043, Cs27045,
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
    let ctx = Ctx {
        grant: None,
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: None,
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
        educate_packets::set_call_name(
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
            educate_packets::set_call_name(&ctx, commander, Cs27031 { name: name.into() })
                .unwrap()
                .result,
            1
        );
    }
    let shopping = educate_packets::shopping(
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
        educate_packets::get_target_award(&ctx, commander, Cs27035 { r#type: 0 })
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
        educate_packets::add_task_progress(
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
    assert_eq!(child.money, 5);
    assert_eq!(child.had_target_stage_award, 1);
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
    let ctx = Ctx {
        grant: None,
        player_state: Some(&state),
        snapshot: Some(&snapshot),
        gamedata: None,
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
    assert_eq!(
        educate_packets::add_extra_attr(&ctx, commander, Cs27039 { attr_id: 101 })
            .unwrap()
            .result,
        0
    );
    assert_eq!(
        educate_packets::change_character(&ctx, commander, Cs27041 { ending_id: 9001 })
            .unwrap()
            .result,
        0
    );
    let shop = educate_packets::get_shop_data(&ctx, commander, Cs27043 { shop_id: 2 }).unwrap();
    assert_eq!(shop.result, 0);
    assert_eq!(shop.shop_data.shop_id, 2);
    assert_eq!(shop.shop_data.goods.len(), 5);
    let options =
        educate_packets::get_random_options(&ctx, commander, Cs27045 { r#type: 1 }).unwrap();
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
    assert_eq!(child.had_adjustment, 1);
    assert_eq!(
        child.attrs.iter().find(|attr| attr.id == 101).unwrap().val,
        15
    );
    drop(restored);
    std::fs::remove_file(state_path).unwrap();
}
