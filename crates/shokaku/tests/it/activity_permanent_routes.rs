use prost::Message;
use shokaku::{
    activity::{
        coloring_overview, coloring_packets, commander_summary, event_packet_data, feast_data,
        permanent, vote_packets,
    },
    inventory::ledger::{DropKind, Inventory},
    login::{Region, projection, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    player::{gamedata::GameData, state::PlayerState},
    proto::*,
};
use std::path::PathBuf;

const ACCOUNT: Commander = Commander(190001);

struct Fixture {
    snapshot: Snapshot,
    data: GameData,
    path: PathBuf,
    clock: FixedClock,
}

impl Fixture {
    fn new(now: u32) -> Option<Self> {
        let snapshot = PathBuf::from(std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE")?);
        let data = PathBuf::from(std::env::var_os("SHOKAKU_TEST_GAMEDATA")?);
        let snapshot = Snapshot::load(&snapshot, Region::Jp, ACCOUNT.0).unwrap();
        let data = GameData::load(data).unwrap();
        let profile = snapshot.authenticated_profile(ACCOUNT.0).unwrap();
        let path = crate::support::temp_dir().join(format!(
            "shokaku-activity-{}-{now}.json",
            std::process::id()
        ));
        std::fs::write(
            &path,
            serde_json::to_vec(&serde_json::json!({
                "region": "JP",
                "account_id": ACCOUNT.0,
                "commander_id": profile.commander_id,
                "exercise": {
                    "score": 0, "rank": 0, "fight_count": 5, "fight_count_reset_time": 0,
                    "flash_target_count": 3, "vanguard_ship_id_list": [], "main_ship_id_list": [], "target_list": [],
                },
                "guild_membership": "not_joined",
            }))
            .unwrap(),
        )
        .unwrap();
        Some(Self {
            snapshot,
            data,
            path,
            clock: FixedClock(now),
        })
    }

    fn load(&self) -> PlayerState {
        PlayerState::load(
            &self.path,
            Region::Jp,
            self.snapshot.authenticated_profile(ACCOUNT.0).unwrap(),
            self.snapshot.owned_ship_ids(),
        )
        .unwrap()
    }

    fn context<'a>(&'a self, state: &'a PlayerState) -> Ctx<'a> {
        Ctx {
            player_state: Some(state),
            grant: None,
            snapshot: Some(&self.snapshot),
            gamedata: Some(&self.data),
            clock: &self.clock,
        }
    }

    fn login_activity(&self, state: &PlayerState, id: u32) -> Activityinfo {
        let frame = shokaku::protocol::Frame {
            packet_id: 11001,
            packet_index: 1,
            marker: 0,
            payload: vec![8, 0],
        };
        let payload = state
            .read(Some(ACCOUNT.0), |doc| {
                projection::project(&self.snapshot, ACCOUNT.0, &frame, doc, self.clock.0)
            })
            .unwrap()
            .unwrap();
        let mut frames = payload.as_slice();
        let response = loop {
            let frame = shokaku::protocol::read_frame(&mut frames).unwrap().unwrap();
            if frame.packet_id == 11200 {
                break frame;
            }
        };
        Sc11200::decode(response.payload.as_slice())
            .unwrap()
            .activity_list
            .into_iter()
            .find(|info| info.id == id)
            .unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
        let _ = std::fs::remove_file(self.path.with_extension("redb.lock"));
    }
}

fn enroll(state: &PlayerState, info: Activityinfo) {
    let result = state
        .write(Some(ACCOUNT.0), |doc| {
            let activities = doc.activity_permanent.get_or_insert_with(Default::default);
            activities.running.insert(info.id);
            activities.fleets.insert(info.id, info.encode_to_vec());
            Ok::<_, ()>(())
        })
        .unwrap();
    assert!(result.is_ok());
}

#[test]
fn summary_projects_persisted_guild_world_furniture_and_collection_data() {
    let Some(fixture) = Fixture::new(1_795_900_000) else {
        return;
    };
    let state = fixture.load();
    let activity_id = fixture
        .data
        .world_configs("activity_template")
        .find(|(_, template)| template.get("type").and_then(serde_json::Value::as_u64) == Some(38))
        .map(|(id, _)| id)
        .expect("JP game data should contain a summary activity");
    let mut stored_dorm = Sc19001::decode(fixture.snapshot.payload(19001).unwrap()).unwrap();
    stored_dorm.furniture_id_list = vec![Furnitureinfo {
        id: 1,
        count: 9_000,
        get_time: Some(123),
    }];
    let base = Sc11003::decode(fixture.snapshot.payload(11003).unwrap()).unwrap();
    let profile_secretary = base.character.first().map(|secretary| secretary.key);
    let secretary_ship_id = fixture
        .snapshot
        .owned_ship_ids()
        .iter()
        .copied()
        .find(|id| Some(*id) != profile_secretary)
        .or_else(|| fixture.snapshot.owned_ship_ids().iter().next().copied())
        .expect("fixture should contain an owned ship");
    let chapters = Sc13001::decode(fixture.snapshot.payload(13001).unwrap()).unwrap();
    let latest_snapshot_clear = chapters
        .chapter_list
        .iter()
        .filter(|chapter| chapter.pass_count > 0)
        .map(|chapter| chapter.id)
        .max()
        .unwrap_or_default();
    let saved_chapter_id = fixture
        .data
        .world_configs("chapter_template")
        .map(|(id, _)| id)
        .filter(|id| *id > latest_snapshot_clear)
        .max()
        .or_else(|| {
            fixture
                .data
                .world_configs("chapter_template")
                .map(|(id, _)| id)
                .max()
        })
        .expect("JP game data should contain campaign chapters");
    let ship_statistics = Sc17001::decode(fixture.snapshot.payload(17001).unwrap()).unwrap();
    let mut collected_groups: std::collections::BTreeSet<u32> = ship_statistics
        .ship_info_list
        .iter()
        .map(|ship| ship.id)
        .collect();
    let expected_collect_num = collected_groups.len() as u32 + 1;
    let roster_groups = state
        .read(Some(ACCOUNT.0), |doc| {
            let roster = shokaku::login::roster::Roster::new(&fixture.snapshot, None, doc);
            roster
                .owned_ids()
                .iter()
                .filter_map(|id| {
                    let template_id = roster.ship(*id)?.template_id;
                    fixture
                        .data
                        .ship_template(template_id)
                        .map(|template| template.group_type)
                })
                .collect::<std::collections::BTreeSet<_>>()
        })
        .unwrap();
    collected_groups.extend(roster_groups);
    let history_only_group = fixture
        .data
        .ship_templates()
        .map(|template| template.group_type)
        .find(|group| !collected_groups.contains(group))
        .expect("JP data should contain a group absent from the current roster");
    let changed = state
        .write(Some(ACCOUNT.0), |doc| {
            doc.guild = Some(shokaku::player::document::GuildState {
                id: 42,
                faction: 1,
                policy: 1,
                name: "Summary Guild".to_owned(),
                manifesto: "manifesto".to_owned(),
                announce: String::new(),
                change_faction_cd: 0,
                created_at: 1,
                commander_name: "Commander".to_owned(),
                commander_level: 1,
                commander_adv: String::new(),
                chat: Vec::new(),
            });
            doc.guild_membership = shokaku::player::document::Membership::Joined;
            let mut world = shokaku::world::state::WorldProgress::default();
            world.tasks = vec![shokaku::world::tasks::WorldTask {
                id: 70123,
                submit_time: 1,
                ..Default::default()
            }];
            doc.world = Some(world);
            doc.backyard = Some(shokaku::backyard::dorm_state::BackyardState {
                snapshot: stored_dorm.encode_to_vec(),
                ship_intimacy: Default::default(),
            });
            doc.chapter_progress.insert(
                saved_chapter_id,
                Chapterinfo {
                    id: saved_chapter_id,
                    pass_count: 1,
                    ..Default::default()
                }
                .encode_to_vec(),
            );
            doc.main_tutorial
                .get_or_insert_with(Default::default)
                .secretaries = vec![shokaku::player::profile_routes::Secretary {
                ship_id: secretary_ship_id,
                phantom_id: 0,
            }];
            let mut ship_collection = shokaku::ship::collection::ShipCollectionState::default();
            ship_collection.awards.insert(history_only_group, 1);
            doc.ship_collection = Some(ship_collection);
            Ok::<_, ()>(())
        })
        .unwrap();
    assert!(changed.is_ok());
    enroll(
        &state,
        Activityinfo {
            id: activity_id,
            stop_time: fixture.clock.0.saturating_add(3600),
            ..Default::default()
        },
    );
    let ctx = fixture.context(&state);
    let response = commander_summary::summary(
        &ctx,
        ACCOUNT,
        Cs26021 {
            act_id: activity_id,
        },
    )
    .unwrap();

    let selected_template_id = state
        .read(Some(ACCOUNT.0), |doc| {
            shokaku::login::roster::Roster::new(&fixture.snapshot, None, doc)
                .ship(secretary_ship_id)
                .map(|ship| ship.template_id)
        })
        .unwrap()
        .unwrap();
    assert_eq!(response.guild_name, "Summary Guild");
    assert_eq!(response.world_max_task, 70123);
    assert_eq!(response.medal_number, base.medal_id.len() as u32);
    assert_eq!(response.character_id, selected_template_id);
    assert!(response.furniture_number >= 9_000);
    assert!(response.furniture_worth >= 27_000);
    assert_eq!(response.chapter_id, saved_chapter_id);
    assert!(response.collect_num >= expected_collect_num);
}

#[test]
fn limited_build_charges_and_persists_queue_and_activity_count() {
    let Some(fixture) = Fixture::new(1_795_900_000) else {
        return;
    };
    let state = fixture.load();
    let id = 51401;
    enroll(
        &state,
        Activityinfo {
            id,
            data1: Some(7),
            stop_time: fixture.clock.0 + 10,
            ..Default::default()
        },
    );
    let ctx = fixture.context(&state);
    let request = Cs11202 {
        activity_id: id,
        cmd: 1,
        arg1: Some(1),
        arg2: Some(0),
        ..Default::default()
    };
    let base = Inventory::import_packets(
        fixture.snapshot.payload(11003).unwrap(),
        fixture.snapshot.payload(15001).unwrap(),
    )
    .unwrap();
    let seeded = state
        .write(Some(ACCOUNT.0), |doc| {
            use shokaku::inventory::ledger::Drop;
            doc.inventory = Some(
                base.grant(
                    &Default::default(),
                    &[
                        Drop {
                            kind: DropKind::Resource,
                            id: 1,
                            count: 100_000,
                        },
                        Drop {
                            kind: DropKind::Item,
                            id: 20001,
                            count: 100,
                        },
                    ],
                )
                .unwrap(),
            );
            Ok::<_, ()>(())
        })
        .unwrap();
    assert!(seeded.is_ok());

    let reply = permanent::operation(&ctx, ACCOUNT, request.clone())
        .unwrap()
        .response;
    assert_eq!(reply.result, 0);
    assert_eq!(reply.build.len(), 1);
    assert_eq!(reply.build[0].build_id, 4);
    drop(state);

    let state = fixture.load();
    assert_eq!(fixture.login_activity(&state, id).data1, Some(8));
    let ctx = fixture.context(&state);
    let expired_clock = FixedClock(fixture.clock.0 + 10);
    let expired = Ctx {
        clock: &expired_clock,
        ..ctx
    };
    assert_ne!(
        permanent::operation(&expired, ACCOUNT, request)
            .unwrap()
            .response
            .result,
        0
    );
    state
        .read(Some(ACCOUNT.0), |doc| {
            let stock = base.effective(doc.inventory.as_ref().unwrap());
            assert_eq!(
                stock.balance(DropKind::Resource, 1),
                base.balance(DropKind::Resource, 1) + 98_500
            );
            assert_eq!(
                stock.balance(DropKind::Item, 20001),
                base.balance(DropKind::Item, 20001) + 98
            );
            let queue = doc.ship_build_queue.as_ref().unwrap();
            assert_eq!(
                queue.entries.last().unwrap().finish_time,
                reply.build[0].finish_time
            );
        })
        .unwrap();
}

#[test]
fn limited_build_exchange_grants_the_configured_ship_once_at_the_limit() {
    let Some(fixture) = Fixture::new(1_795_900_001) else {
        return;
    };
    let state = fixture.load();
    let id = 51147;
    enroll(
        &state,
        Activityinfo {
            id,
            data1: Some(800),
            data2: Some(3),
            stop_time: fixture.clock.0 + 10,
            ..Default::default()
        },
    );
    let ctx = fixture.context(&state);
    let request = Cs11202 {
        activity_id: id,
        cmd: 2,
        arg1: Some(0),
        arg2: Some(0),
        ..Default::default()
    };
    let reply = permanent::operation(&ctx, ACCOUNT, request.clone()).unwrap();
    assert_eq!(reply.response.result, 0);
    assert_eq!(
        reply.response.award_list,
        [Dropinfo {
            r#type: 4,
            id: 304091,
            number: 1
        }],
    );
    assert_eq!(reply.pushes[0].packet_id, 12042);
    let ships = Sc12042::decode(reply.pushes[0].payload.as_slice()).unwrap();
    assert_eq!(ships.ship_list.len(), 1);
    drop(state);

    let state = fixture.load();
    let info = fixture.login_activity(&state, id);
    assert_eq!(info.data1, Some(800));
    assert_eq!(info.data2, Some(4));
    let rejected = permanent::operation(&fixture.context(&state), ACCOUNT, request).unwrap();
    assert_ne!(rejected.response.result, 0);
    assert!(rejected.response.award_list.is_empty());
    assert!(rejected.pushes.is_empty());
}

#[test]
fn vote_spends_tickets_and_feeds_rank_and_login_after_reload() {
    let Some(fixture) = Fixture::new(1_765_000_000) else {
        return;
    };
    let state = fixture.load();
    enroll(
        &state,
        Activityinfo {
            id: 1093,
            data1: Some(5),
            ..Default::default()
        },
    );
    let ctx = fixture.context(&state);
    let mut request = Cs11202 {
        activity_id: 1093,
        cmd: 1,
        arg1: Some(41),
        arg2: Some(10103),
        arg3: Some(3),
        ..Default::default()
    };
    assert_ne!(
        permanent::operation(&ctx, ACCOUNT, request.clone())
            .unwrap()
            .response
            .result,
        0
    );
    request.arg1 = Some(40);
    assert_eq!(
        permanent::operation(&ctx, ACCOUNT, request.clone())
            .unwrap()
            .response
            .result,
        0
    );
    assert_ne!(
        permanent::operation(&ctx, ACCOUNT, request)
            .unwrap()
            .response
            .result,
        0
    );
    drop(state);
    let state = fixture.load();
    let ranks =
        vote_packets::vote_rank(&fixture.context(&state), ACCOUNT, Cs17203 { r#type: 40 }).unwrap();
    assert_eq!(
        (
            ranks.list[0].key,
            ranks.list[0].value1,
            ranks.list[0].value2
        ),
        (10103, 3, Some(3))
    );
    let info = fixture.login_activity(&state, 1093);
    assert_eq!((info.data1, info.data2), (Some(2), Some(3)));
}

#[test]
fn manual_sign_grants_configured_item_and_projects_claim_after_reload() {
    let Some(fixture) = Fixture::new(1_740_000_000) else {
        return;
    };
    let state = fixture.load();
    enroll(
        &state,
        Activityinfo {
            id: 5082,
            ..Default::default()
        },
    );
    let ctx = fixture.context(&state);
    let mut request = Cs11202 {
        activity_id: 5082,
        cmd: 1,
        ..Default::default()
    };
    assert_eq!(
        permanent::operation(&ctx, ACCOUNT, request.clone())
            .unwrap()
            .response
            .result,
        0
    );
    request.cmd = 2;
    request.arg_list = vec![1];
    let award = permanent::operation(&ctx, ACCOUNT, request.clone())
        .unwrap()
        .response;
    assert_eq!(award.result, 0);
    assert_eq!(
        award.award_list,
        [Dropinfo {
            r#type: 2,
            id: 54016,
            number: 5
        }]
    );
    assert_ne!(
        permanent::operation(&ctx, ACCOUNT, request)
            .unwrap()
            .response
            .result,
        0
    );
    drop(state);
    let state = fixture.load();
    let login = fixture.login_activity(&state, 5082);
    assert_eq!((login.data1_list, login.data2_list), (vec![1], vec![1]));
    assert_inventory(&fixture, &state, &award.award_list);
}

#[test]
fn coloring_awards_completed_picture_once_and_restores_exact_drops() {
    let Some(fixture) = Fixture::new(1_771_000_000) else {
        return;
    };
    let state = fixture.load();
    let ctx = fixture.context(&state);
    let request = Cs26002 {
        act_id: 50414,
        id: 113,
    };
    assert_ne!(
        coloring_packets::achieve(&ctx, ACCOUNT, request.clone())
            .unwrap()
            .response
            .result,
        0
    );
    paint_picture(&ctx, 113);
    let response = coloring_packets::achieve(&ctx, ACCOUNT, request.clone())
        .unwrap()
        .response;
    assert_eq!(response.result, 0);
    assert_eq!(
        response
            .drop_list
            .iter()
            .map(|drop| drop.number)
            .sum::<u32>(),
        2
    );
    assert!(
        response
            .drop_list
            .iter()
            .all(|drop| drop.r#type == 2 && [16003, 16013, 16023].contains(&drop.id))
    );
    assert_ne!(
        coloring_packets::achieve(&ctx, ACCOUNT, request)
            .unwrap()
            .response
            .result,
        0
    );
    drop(state);
    let state = fixture.load();
    let progress =
        coloring_overview::coloring(&fixture.context(&state), ACCOUNT, Cs26008 { act_id: 50414 })
            .unwrap();
    assert_eq!(progress.id, 114);
    assert_eq!(
        progress.award_list,
        [Awardinfo {
            id: 113,
            award_list: response.drop_list.clone()
        }]
    );
    assert_inventory(&fixture, &state, &response.drop_list);

    enroll(
        &state,
        Activityinfo {
            id: 50416,
            data1: Some(2),
            ..Default::default()
        },
    );
    let ctx = fixture.context(&state);
    for id in [114, 115] {
        paint_picture(&ctx, id);
        let reply =
            coloring_packets::achieve(&ctx, ACCOUNT, Cs26002 { act_id: 50414, id }).unwrap();
        assert_eq!(reply.response.result, 0);
        if id == 114 {
            assert_eq!(
                reply.response.drop_list,
                [Dropinfo {
                    r#type: 8,
                    id: 60027,
                    number: 1
                }]
            );
        } else {
            assert_eq!(reply.pushes[0].packet_id, 12042);
            let push = Sc12042::decode(reply.pushes[0].payload.as_slice()).unwrap();
            assert_eq!(push.ship_list[0].template_id, 502041);
        }
    }
    drop(state);
    let state = fixture.load();
    assert_eq!(fixture.login_activity(&state, 50416).data1, Some(3));
    let saved_ship = state
        .read(Some(ACCOUNT.0), |doc| {
            doc.support_shop
                .as_ref()
                .unwrap()
                .ships
                .values()
                .any(|bytes| Shipinfo::decode(bytes.as_slice()).unwrap().template_id == 502041)
        })
        .unwrap();
    assert!(saved_ship);
}

fn paint_picture(ctx: &Ctx<'_>, id: u32) {
    let picture = ctx
        .gamedata
        .unwrap()
        .world_config("activity_coloring_template", id)
        .unwrap();
    let cell_list = serde_json::from_value::<Vec<[u32; 3]>>(picture["cells"].clone())
        .unwrap()
        .into_iter()
        .map(|[row, column, color]| Cellsinfo { row, column, color })
        .collect();
    let response = coloring_packets::cell(
        ctx,
        ACCOUNT,
        Cs26004 {
            act_id: 50414,
            id,
            cell_list,
        },
    )
    .unwrap();
    assert_eq!(response.result, 0);
}

#[test]
fn feast_fetch_restores_the_party_and_refresh_time_after_reload() {
    let Some(fixture) = Fixture::new(1_771_000_001) else {
        return;
    };
    let state = fixture.load();
    let ctx = fixture.context(&state);
    let initial = feast_data::get_feast_data(&ctx, ACCOUNT, Cs26156 { act_id: 4963 }).unwrap();
    assert_eq!(initial.ret, 0);
    assert!(!initial.party_roles.is_empty());
    let groups = vec![initial.party_roles.last().unwrap().tid];
    let request = Cs26158 {
        act_id: 4963,
        ship_group_id: groups,
    };
    let changed = event_packet_data::feast_random_ships(&ctx, ACCOUNT, request.clone()).unwrap();
    assert_eq!(changed.ret, 0);
    assert_eq!(changed.refresh_time, Some(fixture.clock.0));
    drop(state);
    let state = fixture.load();
    let ctx = fixture.context(&state);
    let fetched = feast_data::get_feast_data(&ctx, ACCOUNT, Cs26156 { act_id: 4963 }).unwrap();
    assert_eq!(fetched.refresh_time, changed.refresh_time);
    assert_eq!(fetched.party_roles, changed.party_roles);
    assert_ne!(
        event_packet_data::feast_random_ships(&ctx, ACCOUNT, request)
            .unwrap()
            .ret,
        0
    );
}

fn assert_inventory(fixture: &Fixture, state: &PlayerState, drops: &[Dropinfo]) {
    let inventory = Inventory::import_packets(
        fixture.snapshot.payload(11003).unwrap(),
        fixture.snapshot.payload(15001).unwrap(),
    )
    .unwrap();
    let effective = state
        .read(Some(ACCOUNT.0), |doc| {
            inventory.effective(doc.inventory.as_ref().unwrap())
        })
        .unwrap();
    for drop in drops {
        let kind = DropKind::from_lua(drop.r#type);
        assert_eq!(
            effective.balance(kind.clone(), drop.id),
            inventory.balance(kind, drop.id) + u64::from(drop.number)
        );
    }
}
