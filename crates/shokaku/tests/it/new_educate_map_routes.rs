use prost::Message;
use shokaku::{
    login::Region,
    network::router::{Commander, Ctx, FixedClock},
    player::{commander_lookup::AuthenticatedProfile, state::PlayerState},
    proto,
};

struct TempDir(std::path::PathBuf);

impl TempDir {
    fn new() -> Self {
        let path = crate::support::temp_dir().join(format!(
            "shokaku-new-educate-map-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        Self::create(path)
    }

    fn create(path: std::path::PathBuf) -> Self {
        let mut attempt = 0_u64;
        loop {
            let candidate = path.with_extension(attempt.to_string());
            match std::fs::create_dir(&candidate) {
                Ok(()) => return Self(candidate),
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => attempt += 1,
                Err(err) => panic!("could not create {}: {err}", candidate.display()),
            }
        }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn load_reward_test_player(path: &std::path::Path) -> PlayerState {
    PlayerState::load(
        path,
        Region::Jp,
        AuthenticatedProfile {
            account_id: 77,
            commander_id: 77,
            level: 1,
        },
        &Default::default(),
    )
    .unwrap()
}

fn reward_test_save(temp: &TempDir) -> std::path::PathBuf {
    let path = temp.0.join("state.json");
    std::fs::write(
        &path,
        r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#,
    )
    .unwrap();
    path
}

fn edit_reward_test_character(
    player: &PlayerState,
    id: u32,
    edit: impl FnOnce(&mut proto::Tbinfo),
) {
    player
        .write(Some(77), |doc| {
            let character = doc
                .new_educate
                .as_mut()
                .unwrap()
                .characters
                .get_mut(&id)
                .unwrap();
            let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
            edit(&mut tb);
            character.tb = tb.encode_to_vec();
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();
}

fn reward_test_resource(tb: &proto::Tbinfo, id: u32) -> u32 {
    tb.res
        .resource
        .iter()
        .find(|entry| entry.key == id)
        .unwrap()
        .value
}

#[test]
#[ignore = "needs SHOKAKU_TEST_GAMEDATA"]
fn plan_skip_and_favor_rewards_respect_jp_resource_limit() {
    use shokaku::{
        educate::{new_flow, new_lifecycle},
        player::gamedata::GameData,
    };

    let data_path = crate::support::real_gamedata();
    let data = GameData::load(data_path).unwrap();
    let temp = TempDir::new();
    let path = reward_test_save(&temp);
    let player = load_reward_test_player(&path);
    let ctx = Ctx {
        player_state: Some(&player),
        gamedata: Some(&data),
        grant: None,
        snapshot: None,
        clock: &FixedClock(100),
    };
    let commander = Commander(77);
    for (id, plan, mood, favor) in [(1, 1105, 2, 4), (2, 1205, 302, 304)] {
        let inspect = || new_lifecycle::request(&ctx, commander, proto::Cs29001 { id }).unwrap();
        assert_eq!(inspect().result, 0);
        edit_reward_test_character(&player, id, |tb| {
            tb.fsm.system_no = 5;
            tb.fsm.current_node = 0;
            tb.fsm.cache[0].cache_plan = vec![proto::Tbfsmcacheplan {
                cur_index: 0,
                plans: vec![proto::Kvdata {
                    key: 1,
                    value: plan,
                }],
            }];
            tb.res
                .resource
                .iter_mut()
                .find(|entry| entry.key == mood)
                .unwrap()
                .value = 99;
        });
        let skipped = new_flow::skip_schedule(&ctx, commander, proto::Cs29046 { id }).unwrap();
        assert_eq!(skipped.result, 0);
        assert_eq!(
            skipped.drop.base_drop,
            [proto::Tbdrop {
                r#type: 2,
                id: mood,
                number: 3
            }]
        );
        assert_eq!(reward_test_resource(&inspect().tb, mood), 100);

        edit_reward_test_character(&player, id, |tb| {
            tb.res
                .resource
                .iter_mut()
                .find(|entry| entry.key == mood)
                .unwrap()
                .value = 99;
            tb.res
                .resource
                .iter_mut()
                .find(|entry| entry.key == favor)
                .unwrap()
                .value = 100;
        });
        let upgraded = new_flow::upgrade_favor(&ctx, commander, proto::Cs29027 { id }).unwrap();
        assert_eq!(upgraded.result, 0);
        assert_eq!(
            upgraded.drop.base_drop,
            [proto::Tbdrop {
                r#type: 2,
                id: mood,
                number: 8
            }]
        );
        let saved = inspect().tb;
        assert_eq!(saved.favor_lv, 1);
        assert_eq!(reward_test_resource(&saved, mood), 100);
    }
}

#[test]
#[ignore = "needs SHOKAKU_TEST_GAMEDATA"]
fn new_educate_audit_plan_upgrade_excludes_personality() {
    use shokaku::{
        educate::{new_flow, new_lifecycle},
        player::gamedata::GameData,
    };
    let data_path = crate::support::real_gamedata();
    let data = GameData::load(data_path).unwrap();
    let temp = TempDir::new();
    let path = reward_test_save(&temp);
    let player = load_reward_test_player(&path);
    let ctx = Ctx {
        player_state: Some(&player),
        gamedata: Some(&data),
        grant: None,
        snapshot: None,
        clock: &FixedClock(100),
    };
    let commander = Commander(77);
    for plan_ids in [vec![1107], vec![]] {
        assert_eq!(
            new_lifecycle::request(&ctx, commander, proto::Cs29001 { id: 1 })
                .unwrap()
                .result,
            0
        );
        edit_reward_test_character(&player, 1, |tb| {
            tb.round.round = 6;
            tb.fsm.system_no = 4;
            tb.plan.plan_upgrade.clear();
            for attr in &mut tb.res.attrs {
                attr.value = match attr.key {
                    101 => 1000,
                    102 => 300,
                    103 | 104 => 200,
                    201 => 155,
                    _ => 0,
                };
            }
        });
        assert_eq!(
            new_flow::upgrade_plan(&ctx, commander, proto::Cs29044 { id: 1, plan_ids })
                .unwrap()
                .result,
            0
        );
        let plan = new_lifecycle::request(&ctx, commander, proto::Cs29001 { id: 1 })
            .unwrap()
            .tb
            .plan;
        assert!(plan.plan_upgrade.contains(&1108));
        assert!(!plan.plan_upgrade.contains(&1109));
    }
}

#[test]
#[ignore = "needs SHOKAKU_TEST_GAMEDATA"]
fn new_educate_audit_benefits_are_applied_and_archived() {
    use shokaku::{
        educate::{new_choices, new_final, new_flow, new_lifecycle},
        player::gamedata::GameData,
    };
    let data_path = crate::support::real_gamedata();
    let data = GameData::load(data_path).unwrap();
    let temp = TempDir::new();
    let path = reward_test_save(&temp);
    let player = load_reward_test_player(&path);
    let ctx = Ctx {
        player_state: Some(&player),
        gamedata: Some(&data),
        grant: None,
        snapshot: None,
        clock: &FixedClock(100),
    };
    let commander = Commander(77);
    let inspect = |id| new_lifecycle::request(&ctx, commander, proto::Cs29001 { id }).unwrap();
    for (id, choice_id) in [(1, 1001), (2, 3830008)] {
        assert_eq!(inspect(id).result, 0);
        edit_reward_test_character(&player, id, |tb| {
            if id == 1 {
                tb.fsm.system_no = 2;
                tb.fsm.cache[0].cache_talent = vec![proto::Tbfsmcachetalent {
                    talents: vec![choice_id],
                    finished: 0,
                    ..Default::default()
                }];
            } else {
                tb.fsm.priority_fsm = vec![proto::Tbfsm {
                    system_no: 100,
                    cache: vec![proto::Tbfsmcache {
                        cache_nin1: vec![proto::Tbfsmcachenin1 {
                            selects: vec![proto::Tbdrop {
                                r#type: 4,
                                id: choice_id,
                                number: 1,
                            }],
                            reroll_count: vec![0],
                            is_from_shop: 0,
                        }],
                        ..Default::default()
                    }],
                    ..Default::default()
                }];
            }
        });
        let granted = if id == 1 {
            let result = new_choices::select_talent(
                &ctx,
                commander,
                proto::Cs29023 {
                    id,
                    talent: choice_id,
                },
            )
            .unwrap();
            assert_eq!(result.result, 0);
            result.drop
        } else {
            let result =
                new_choices::make_choice(&ctx, commander, proto::Cs29103 { id, index: 1 }).unwrap();
            assert_eq!(result.result, 0);
            result.drop
        };
        let saved = inspect(id);
        assert!(saved.permanent.tarot_archive.contains(&choice_id));
        if id == 2 {
            let reading = granted
                .benefit_drop
                .iter()
                .find(|drop| drop.id != choice_id)
                .unwrap()
                .id;
            assert!([3810021, 3810031, 3810041, 3810051, 3810061].contains(&reading));
            assert!(saved.permanent.tarot_archive.contains(&reading));
            assert!(
                saved
                    .tb
                    .benefit
                    .actives
                    .iter()
                    .any(|active| active.id == reading)
            );
        }
    }

    let id = 2;
    edit_reward_test_character(&player, id, |tb| {
        tb.benefit.actives = vec![proto::Tbbf {
            id: 3810021,
            round: 1,
            is_pending: 0,
        }];
        tb.fsm.priority_fsm = vec![proto::Tbfsm {
            system_no: 101,
            ..Default::default()
        }];
    });
    let upgraded = new_final::upgrade_entry(
        &ctx,
        commander,
        proto::Cs29122 {
            id,
            affixid: 3810021,
        },
    )
    .unwrap();
    assert_eq!(upgraded.result, 0);
    let saved = inspect(id);
    assert!(saved.permanent.tarot_archive.contains(&3820021));
    assert_eq!(saved.tb.benefit.actives[0].id, 3820021);

    edit_reward_test_character(&player, id, |tb| {
        tb.round.round = 5;
        tb.fsm.system_no = 6;
        tb.fsm.current_node = 0;
        tb.fsm.cache[0].cache_eval.clear();
        tb.benefit.actives = vec![proto::Tbbf {
            id: 3811181,
            round: 5,
            is_pending: 0,
        }];
    });
    let assessment =
        new_lifecycle::assess(&ctx, commander, proto::Cs29013 { id, rank: 1 }).unwrap();
    assert_eq!(assessment.result, 0);
    assert!(assessment.drop.benefit_drop.is_empty());
    let before = inspect(id);
    assert!(
        before
            .tb
            .res
            .attrs
            .iter()
            .filter(|a| (301..=304).contains(&a.key))
            .all(|a| a.value < 150)
    );
    let result =
        new_flow::trigger_node(&ctx, commander, proto::Cs29030 { id, branch: None }).unwrap();
    assert_eq!(result.result, 0);
    assert_eq!(result.drop.benefit_drop.len(), 1);
    let reward = &result.drop.benefit_drop[0];
    assert!((301..=304).contains(&reward.id));
    assert_eq!((reward.r#type, reward.number), (1, 150));
    drop(player);
    let reopened = load_reward_test_player(&path);
    let saved = new_lifecycle::request(
        &Ctx {
            player_state: Some(&reopened),
            gamedata: Some(&data),
            grant: None,
            snapshot: None,
            clock: &FixedClock(100),
        },
        commander,
        proto::Cs29001 { id },
    )
    .unwrap();
    assert_eq!(
        saved
            .tb
            .res
            .attrs
            .iter()
            .find(|attr| attr.key == reward.id)
            .unwrap()
            .value,
        150
    );
    assert!(saved.permanent.tarot_archive.contains(&3820021));
}

#[test]
#[ignore = "needs SHOKAKU_TEST_GAMEDATA"]
fn new_educate_audit_shop_choices_and_exhaustion_persist() {
    use shokaku::{
        educate::{new_choices, new_lifecycle, new_map_and_interactions},
        player::gamedata::GameData,
    };
    let data_path = crate::support::real_gamedata();
    let data = GameData::load(data_path).unwrap();
    let temp = TempDir::new();
    let path = reward_test_save(&temp);
    let player = load_reward_test_player(&path);
    let ctx = Ctx {
        player_state: Some(&player),
        gamedata: Some(&data),
        grant: None,
        snapshot: None,
        clock: &FixedClock(100),
    };
    let commander = Commander(77);
    let id = 2;
    let readings = [3810021, 3810031, 3810041, 3810051, 3810061];
    assert_eq!(
        new_lifecycle::request(&ctx, commander, proto::Cs29001 { id })
            .unwrap()
            .result,
        0
    );
    edit_reward_test_character(&player, id, |tb| {
        tb.fsm.system_no = 4;
        tb.fsm.cache[0].cache_site = vec![proto::Tbfsmcachesite {
            shops: vec![3112],
            ..Default::default()
        }];
        tb.res
            .resource
            .iter_mut()
            .find(|res| res.key == 301)
            .unwrap()
            .value = 1000;
        tb.benefit.actives = readings[..2]
            .iter()
            .map(|&id| proto::Tbbf {
                id,
                round: 1,
                is_pending: 0,
            })
            .collect();
    });
    let bought = new_map_and_interactions::shopping(
        &ctx,
        commander,
        proto::Cs29066 {
            id,
            shop: 3112,
            num: 1,
        },
    )
    .unwrap();
    assert_eq!(bought.result, 0);
    assert_eq!(bought.drop.base_drop[0].id, 3830008);
    let request = |ctx: &Ctx<'_>| {
        new_choices::request_choices(ctx, commander, proto::Cs29107 { id }).unwrap()
    };
    let cache = request(&ctx).cache.unwrap();
    assert_eq!(cache.is_from_shop, 1);
    assert_eq!(cache.selects.len(), 3);
    assert!(
        cache
            .selects
            .iter()
            .all(|entry| readings[2..].contains(&entry.id))
    );
    let refreshed =
        new_choices::refresh_choice(&ctx, commander, proto::Cs29105 { id, index: 2 }).unwrap();
    assert_eq!(refreshed.result, 0);
    let refreshed = refreshed.cache.unwrap();
    assert_eq!(refreshed.selects[1].id, 3839997);
    assert_eq!(refreshed.reroll_count, [0, 1, 0]);
    drop(player);
    let reopen = load_reward_test_player(&path);
    let reopened_ctx = Ctx {
        player_state: Some(&reopen),
        gamedata: Some(&data),
        grant: None,
        snapshot: None,
        clock: &FixedClock(100),
    };
    assert_eq!(request(&reopened_ctx).cache.unwrap(), refreshed);
    let saved = new_lifecycle::request(&reopened_ctx, commander, proto::Cs29001 { id }).unwrap();
    assert_eq!(reward_test_resource(&saved.tb, 306), 4);
    assert_eq!(saved.tb.fsm.priority_fsm[0].current_node, 3830008);

    edit_reward_test_character(&reopen, id, |tb| {
        let choice = &mut tb.fsm.priority_fsm[0].cache[0].cache_nin1[0];
        choice.selects.clear();
        tb.benefit.actives = readings
            .iter()
            .map(|&id| proto::Tbbf {
                id,
                round: 1,
                is_pending: 0,
            })
            .collect();
    });
    let exhausted = request(&reopened_ctx).cache.unwrap();
    assert_eq!(
        exhausted
            .selects
            .iter()
            .map(|drop| drop.id)
            .collect::<Vec<_>>(),
        [3839997, 3839998, 3839999]
    );
    let picked =
        new_choices::make_choice(&reopened_ctx, commander, proto::Cs29103 { id, index: 1 })
            .unwrap();
    assert_eq!(picked.result, 0);
    assert_eq!(
        picked.drop.benefit_drop,
        [proto::Tbdrop {
            r#type: 2,
            id: 301,
            number: 200
        }]
    );
    let saved = new_lifecycle::request(&reopened_ctx, commander, proto::Cs29001 { id }).unwrap();
    assert_eq!(reward_test_resource(&saved.tb, 301), 900);
}

#[test]
#[ignore = "needs SHOKAKU_TEST_GAMEDATA"]
fn lucky_coupon_grants_and_persists_the_rolled_shop_reward() {
    use shokaku::{
        educate::{new_lifecycle, new_map_and_interactions},
        player::gamedata::GameData,
    };

    let data_path = crate::support::real_gamedata();
    let data = GameData::load(data_path).unwrap();
    let temp = TempDir::new();
    let path = reward_test_save(&temp);
    let player = load_reward_test_player(&path);
    let ctx = Ctx {
        player_state: Some(&player),
        gamedata: Some(&data),
        grant: None,
        snapshot: None,
        clock: &FixedClock(100),
    };
    let commander = Commander(77);
    let id = 1;
    let shop = 20;
    let request = || proto::Cs29001 { id };
    assert_eq!(
        new_lifecycle::request(&ctx, commander, request())
            .unwrap()
            .result,
        0
    );
    edit_reward_test_character(&player, id, |tb| {
        tb.fsm.system_no = 4;
        tb.fsm.current_node = 0;
        tb.fsm.cache[0].cache_site = vec![proto::Tbfsmcachesite {
            shops: vec![shop, 1],
            ..Default::default()
        }];
        tb.res
            .resource
            .iter_mut()
            .find(|entry| entry.key == 1)
            .unwrap()
            .value = 200;
    });

    let buy = |shop| {
        new_map_and_interactions::shopping(&ctx, commander, proto::Cs29066 { id, shop, num: 1 })
            .unwrap()
    };
    let fixed = buy(1);
    assert_eq!(fixed.result, 0);
    assert_eq!(fixed.drop.benefit_drop[0].number, 10);
    let coupon = buy(shop);
    assert_eq!(coupon.result, 0);
    let [reward] = coupon.drop.benefit_drop.as_slice() else {
        panic!(
            "expected one coupon reward, got {:?}",
            coupon.drop.benefit_drop
        );
    };
    assert_eq!((reward.r#type, reward.id), (2, 1));
    assert!((20..=100).contains(&reward.number));
    assert_ne!(buy(shop).result, 0);

    drop(player);
    let reloaded = load_reward_test_player(&path);
    let ctx = Ctx {
        player_state: Some(&reloaded),
        gamedata: Some(&data),
        grant: None,
        snapshot: None,
        clock: &FixedClock(100),
    };
    let saved = new_lifecycle::request(&ctx, commander, request())
        .unwrap()
        .tb;
    assert_eq!(
        reward_test_resource(&saved, 1),
        200 - 15 - 50 + reward.number as u32
    );
}

#[test]
fn map_tests_with_the_same_timestamp_get_separate_save_directories() {
    let parent = TempDir::new();
    let path = parent.0.join("same-timestamp");
    let first = TempDir::create(path.clone());
    let second = TempDir::create(path);
    assert_ne!(first.0, second.0);
    std::fs::write(first.0.join("state.json"), b"first").unwrap();
    assert!(!second.0.join("state.json").exists());
}

#[test]
fn new_educate_map_actions_update_persisted_state() {
    let temp = TempDir::new();
    let path = temp.0.join("state.json");
    std::fs::write(
        &path,
        r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#,
    )
    .unwrap();
    let player = PlayerState::load(
        &path,
        Region::Jp,
        AuthenticatedProfile {
            account_id: 77,
            commander_id: 77,
            level: 1,
        },
        &Default::default(),
    )
    .unwrap();
    let clock = FixedClock(100);
    let ctx = Ctx {
        player_state: Some(&player),
        grant: None,
        snapshot: None,
        gamedata: None,
        clock: &clock,
    };
    let commander = Commander(77);
    assert_eq!(
        shokaku::educate::new_lifecycle::request(&ctx, commander, proto::Cs29001 { id: 1 })
            .unwrap()
            .result,
        0
    );
    assert!(matches!(
        player.write(Some(77), |doc| {
            let character = doc
                .new_educate
                .as_mut()
                .unwrap()
                .characters
                .get_mut(&1)
                .unwrap();
            let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
            tb.fsm.system_no = 3;
            tb.fsm.current_node = 0;
            tb.fsm.cache[0].cache_chat = vec![proto::Tbfsmcachechat {
                finished: 1,
                chats: Vec::new(),
            }];
            character.map_round = tb.round.round;
            tb.fsm.cache[0].cache_site = vec![proto::Tbfsmcachesite {
                events: vec![4101],
                shops: vec![1],
                buys: Vec::new(),
                state: proto::Kvdata { key: 0, value: 0 },
                character_this_round: Vec::new(),
                refresh_count: 0,
            }];
            tb.site.characters = vec![1];
            tb.site.works = vec![1, 4];
            tb.res
                .resource
                .iter_mut()
                .find(|v| v.key == 3)
                .unwrap()
                .value = 200;
            character.tb = tb.encode_to_vec();
            Ok::<_, ()>(())
        }),
        Some(Ok(()))
    ));

    let event = shokaku::educate::new_map_and_interactions::map_event(
        &ctx,
        commander,
        proto::Cs29064 { id: 1, event: 4101 },
    )
    .unwrap();
    assert_eq!(event.result, 0);
    assert_eq!(event.first_node, 4_101_001);
    for (branch, next_node) in [
        (Some(4_101_002), 4_101_002),
        (None, 4_101_003),
        (None, 4_101_004),
        (None, 0),
    ] {
        let reply = shokaku::educate::new_flow::trigger_node(
            &ctx,
            commander,
            proto::Cs29030 { id: 1, branch },
        )
        .unwrap();
        assert_eq!((reply.result, reply.next_node), (0, next_node));
    }
    assert_eq!(
        shokaku::educate::new_map_and_interactions::shopping(
            &ctx,
            commander,
            proto::Cs29066 {
                id: 1,
                shop: 1,
                num: 1,
            },
        )
        .unwrap()
        .result,
        0
    );

    assert!(matches!(
        player.write(Some(77), |doc| {
            let character = doc
                .new_educate
                .as_mut()
                .unwrap()
                .characters
                .get_mut(&1)
                .unwrap();
            let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
            tb.fsm.current_node = 0;
            tb.fsm.cache[0].cache_site[0].state = proto::Kvdata { key: 0, value: 0 };
            character.tb = tb.encode_to_vec();
            Ok::<_, ()>(())
        }),
        Some(Ok(()))
    ));
    assert_eq!(
        shokaku::educate::new_map_and_interactions::map_ship(
            &ctx,
            commander,
            proto::Cs29068 {
                id: 1,
                character: 1,
            },
        )
        .unwrap()
        .result,
        0
    );

    assert!(matches!(
        player.write(Some(77), |doc| {
            let character = doc
                .new_educate
                .as_mut()
                .unwrap()
                .characters
                .get_mut(&1)
                .unwrap();
            let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
            tb.fsm.current_node = 0;
            tb.fsm.cache[0].cache_site[0].state = proto::Kvdata { key: 0, value: 0 };
            character.tb = tb.encode_to_vec();
            Ok::<_, ()>(())
        }),
        Some(Ok(()))
    ));
    assert_eq!(
        shokaku::educate::new_map_and_interactions::upgrade_normal(
            &ctx,
            commander,
            proto::Cs29070 { id: 1, work_id: 1 },
        )
        .unwrap()
        .result,
        0
    );
}

#[test]
fn finished_map_nodes_allow_another_visit_and_relogin_repairs_old_saves() {
    use shokaku::educate::{new_flow, new_lifecycle, new_map_and_interactions};

    let temp = TempDir::new();
    let path = temp.0.join("state.json");
    std::fs::write(
        &path,
        r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#,
    )
    .unwrap();
    let profile = AuthenticatedProfile {
        account_id: 77,
        commander_id: 77,
        level: 1,
    };
    let player = PlayerState::load(&path, Region::Jp, profile, &Default::default()).unwrap();
    let ctx = Ctx {
        player_state: Some(&player),
        grant: None,
        snapshot: None,
        gamedata: None,
        clock: &FixedClock(100),
    };
    let commander = Commander(77);
    for (id, work_id, action_id) in [(1, 1, 3), (2, 7, 303)] {
        assert_eq!(
            new_lifecycle::request(&ctx, commander, proto::Cs29001 { id })
                .unwrap()
                .result,
            0
        );
        assert_eq!(
            new_map_and_interactions::get_map(&ctx, commander, proto::Cs29060 { id })
                .unwrap()
                .result,
            0
        );
        player
            .write(Some(77), |doc| {
                let character = doc
                    .new_educate
                    .as_mut()
                    .unwrap()
                    .characters
                    .get_mut(&id)
                    .unwrap();
                let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
                tb.res
                    .resource
                    .iter_mut()
                    .find(|r| r.key == action_id)
                    .unwrap()
                    .value = 3;
                character.tb = tb.encode_to_vec();
                Ok::<_, ()>(())
            })
            .unwrap()
            .ok()
            .unwrap();

        let work = || {
            new_map_and_interactions::map_normal(&ctx, commander, proto::Cs29062 { id, work_id })
                .unwrap()
        };
        assert_eq!(work().result, 0);
        assert_ne!(work().result, 0);
        let finish =
            new_flow::trigger_node(&ctx, commander, proto::Cs29030 { id, branch: None }).unwrap();
        assert_eq!((finish.result, finish.next_node), (0, 0));
        assert_eq!(work().result, 0);
        let clear = new_flow::clear_node_chain(&ctx, commander, proto::Cs29032 { id }).unwrap();
        assert_eq!(clear.result, 0);
        assert_eq!(clear.fsm.cache[0].cache_site[0].state.key, 0);

        player
            .write(Some(77), |doc| {
                let character = doc
                    .new_educate
                    .as_mut()
                    .unwrap()
                    .characters
                    .get_mut(&id)
                    .unwrap();
                let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
                tb.fsm.cache[0].cache_site[0].state = proto::Kvdata {
                    key: 1,
                    value: 4101,
                };
                character.tb = tb.encode_to_vec();
                Ok::<_, ()>(())
            })
            .unwrap()
            .ok()
            .unwrap();
        let reopened = new_lifecycle::request(&ctx, commander, proto::Cs29001 { id }).unwrap();
        assert_eq!(reopened.tb.fsm.cache[0].cache_site[0].state.key, 0);
        assert_eq!(reopened.tb.site.work_counter[0].value, 2);
        assert_eq!(work().result, 0);
    }
}

#[test]
#[ignore = "needs SHOKAKU_TEST_GAMEDATA"]
fn configured_map_rewards_and_shop_counters_survive_reopening_the_save() {
    use shokaku::{
        educate::{new_flow, new_lifecycle, new_map_and_interactions},
        player::gamedata::GameData,
    };

    let data_path = crate::support::real_gamedata();
    let data = GameData::load(data_path).unwrap();
    let temp = TempDir::new();
    let path = temp.0.join("state.json");
    std::fs::write(
        &path,
        r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#,
    )
    .unwrap();
    let load = || {
        PlayerState::load(
            &path,
            Region::Jp,
            AuthenticatedProfile {
                account_id: 77,
                commander_id: 77,
                level: 1,
            },
            &Default::default(),
        )
        .unwrap()
    };
    let player = load();
    let clock = FixedClock(100);
    let ctx = Ctx {
        player_state: Some(&player),
        grant: None,
        snapshot: None,
        gamedata: Some(&data),
        clock: &clock,
    };
    let commander = Commander(77);
    let id = 2;
    let start = new_lifecycle::request(&ctx, commander, proto::Cs29001 { id }).unwrap();
    assert_eq!(start.result, 0);
    player
        .write(Some(77), |doc| {
            let character = doc
                .new_educate
                .as_mut()
                .unwrap()
                .characters
                .get_mut(&id)
                .unwrap();
            let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
            tb.round.round = 8;
            tb.fsm.system_no = 10;
            tb.benefit.actives.push(proto::Tbbf {
                id: 3810221,
                round: 8,
                is_pending: 0,
            });
            for resource in &mut tb.res.resource {
                match resource.key {
                    301 => resource.value = 500,
                    303 => resource.value = 3,
                    _ => (),
                }
            }
            character.tb = tb.encode_to_vec();
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();
    let map = new_map_and_interactions::get_map(&ctx, commander, proto::Cs29060 { id }).unwrap();
    assert_eq!(map.result, 0);
    assert_eq!(map.characters.len(), 2);
    let site = map.fsm_site.unwrap();
    assert_eq!(site.events.len(), 3);
    assert_eq!(site.shops.len(), 6);
    let work =
        new_map_and_interactions::map_normal(&ctx, commander, proto::Cs29062 { id, work_id: 7 })
            .unwrap();
    assert_eq!((work.result, work.first_node), (0, 3700801));
    assert!(work.drop.base_drop.is_empty());

    drop(player);
    let reloaded = load();
    let ctx = Ctx {
        player_state: Some(&reloaded),
        grant: None,
        snapshot: None,
        gamedata: Some(&data),
        clock: &clock,
    };
    let resumed = new_lifecycle::request(&ctx, commander, proto::Cs29001 { id })
        .unwrap()
        .tb;
    assert_eq!(resumed.fsm.current_node, work.first_node);
    assert_eq!(resumed.fsm.cache[0].cache_site[0].state.value, 7);
    let finish =
        new_flow::trigger_node(&ctx, commander, proto::Cs29030 { id, branch: None }).unwrap();
    assert_eq!((finish.result, finish.next_node), (0, 0));
    assert_eq!(
        finish.drop.base_drop,
        vec![proto::Tbdrop {
            r#type: 2,
            id: 301,
            number: 80
        }]
    );
    assert_eq!(
        finish.drop.benefit_drop,
        [301, 303].map(|id| proto::Tbdrop {
            r#type: 1,
            id,
            number: 50
        })
    );
    let replayed =
        new_flow::trigger_node(&ctx, commander, proto::Cs29030 { id, branch: None }).unwrap();
    assert_ne!(replayed.result, 0);
    let map_again =
        new_map_and_interactions::get_map(&ctx, commander, proto::Cs29060 { id }).unwrap();
    assert_eq!(map_again.fsm_site.unwrap(), site);
    assert_eq!(map_again.characters, map.characters);

    let refresh =
        || new_map_and_interactions::refresh_shop(&ctx, commander, proto::Cs29072 { id }).unwrap();
    assert_eq!(refresh().result, 0);
    let ticket_refresh = new_lifecycle::request(&ctx, commander, proto::Cs29001 { id })
        .unwrap()
        .tb;
    assert_eq!(ticket_refresh.fsm.cache[0].cache_site[0].refresh_count, 0);
    assert_eq!(refresh().result, 0);
    assert_ne!(refresh().result, 0);
    let cash_refresh = new_lifecycle::request(&ctx, commander, proto::Cs29001 { id })
        .unwrap()
        .tb;
    assert_eq!(cash_refresh.fsm.cache[0].cache_site[0].refresh_count, 1);
    assert_eq!(
        cash_refresh
            .res
            .resource
            .iter()
            .find(|v| v.key == 301)
            .unwrap()
            .value,
        430
    );
}

#[test]
fn cached_map_accepts_normal_sites_after_a_finished_topic() {
    let temp = TempDir::new();
    let path = temp.0.join("state.json");
    std::fs::write(
        &path,
        r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#,
    )
    .unwrap();
    let player = PlayerState::load(
        &path,
        Region::Jp,
        AuthenticatedProfile {
            account_id: 77,
            commander_id: 77,
            level: 1,
        },
        &Default::default(),
    )
    .unwrap();
    let ctx = Ctx {
        player_state: Some(&player),
        grant: None,
        snapshot: None,
        gamedata: None,
        clock: &FixedClock(100),
    };
    let commander = Commander(77);
    for (id, work_id, action_id, node, reward) in [(1, 4, 3, 30004, 6), (2, 7, 303, 3700801, 80)] {
        assert_eq!(
            shokaku::educate::new_lifecycle::request(&ctx, commander, proto::Cs29001 { id })
                .unwrap()
                .result,
            0
        );
        assert_eq!(
            shokaku::educate::new_map_and_interactions::get_map(
                &ctx,
                commander,
                proto::Cs29060 { id }
            )
            .unwrap()
            .result,
            0
        );
        player
            .write(Some(77), |doc| {
                let character = doc
                    .new_educate
                    .as_mut()
                    .unwrap()
                    .characters
                    .get_mut(&id)
                    .unwrap();
                let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
                tb.fsm.system_no = 3;
                tb.fsm.current_node = 0;
                tb.fsm.cache[0].cache_chat = vec![proto::Tbfsmcachechat {
                    finished: 1,
                    chats: vec![],
                }];
                tb.res
                    .resource
                    .iter_mut()
                    .find(|r| r.key == action_id)
                    .unwrap()
                    .value = 1;
                character.tb = tb.encode_to_vec();
                Ok::<_, ()>(())
            })
            .unwrap()
            .ok()
            .unwrap();
        let response = shokaku::educate::new_map_and_interactions::map_normal(
            &ctx,
            commander,
            proto::Cs29062 { id, work_id },
        )
        .unwrap();
        assert_eq!((response.result, response.first_node), (0, node));
        assert_eq!(response.drop.base_drop[0].number, reward);
        let saved = player
            .read(Some(77), |doc| {
                proto::Tbinfo::decode(
                    doc.new_educate.as_ref().unwrap().characters[&id]
                        .tb
                        .as_slice(),
                )
                .unwrap()
            })
            .unwrap();
        assert_eq!(saved.fsm.system_no, 4);
        assert_eq!(
            saved
                .res
                .resource
                .iter()
                .find(|r| r.key == action_id)
                .unwrap()
                .value,
            0
        );
    }
}

#[test]
#[ignore = "needs SHOKAKU_TB_REPLAY_STATE and SHOKAKU_TEST_GAMEDATA"]
fn captured_save_reopens_and_allows_both_followup_visits() {
    use shokaku::educate::{new_flow, new_lifecycle, new_map_and_interactions};
    let copy = std::env::var_os("SHOKAKU_TB_REPLAY_STATE").expect("SHOKAKU_TB_REPLAY_STATE");
    let data = crate::support::real_gamedata();
    let data = shokaku::player::gamedata::GameData::load(data).unwrap();
    let temp = TempDir::new();
    let path = temp.0.join("state.json");
    let bytes = std::fs::read(copy).unwrap();
    let identity: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let profile = AuthenticatedProfile {
        account_id: identity["account_id"].as_u64().unwrap().try_into().unwrap(),
        commander_id: identity["commander_id"]
            .as_u64()
            .unwrap()
            .try_into()
            .unwrap(),
        level: 1,
    };
    std::fs::write(&path, bytes).unwrap();
    let state = PlayerState::load(&path, Region::Jp, profile, &Default::default()).unwrap();
    let clock = FixedClock(100);
    let ctx = Ctx {
        player_state: Some(&state),
        grant: None,
        snapshot: None,
        gamedata: Some(&data),
        clock: &clock,
    };
    let commander = Commander(profile.commander_id);
    let id = 1;
    let resumed = new_lifecycle::request(&ctx, commander, proto::Cs29001 { id }).unwrap();
    assert_eq!(resumed.result, 0);
    assert_eq!(resumed.tb.fsm.current_node, 0);
    assert_eq!(resumed.tb.fsm.cache[0].cache_site[0].state.key, 0);
    for work_id in [4, 1] {
        let visit =
            new_map_and_interactions::map_normal(&ctx, commander, proto::Cs29062 { id, work_id })
                .unwrap();
        assert_eq!(visit.result, 0);
        let mut node = visit.first_node;
        assert_ne!(node, 0);
        for _ in 0..32 {
            if node == 0 {
                break;
            }
            let finish =
                new_flow::trigger_node(&ctx, commander, proto::Cs29030 { id, branch: None })
                    .unwrap();
            assert_eq!(finish.result, 0);
            node = finish.next_node;
        }
        assert_eq!(node, 0);
    }
}
