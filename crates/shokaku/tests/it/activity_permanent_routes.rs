use prost::Message;
use shokaku::{
    activity::{coloring_packets, event_packet_data, feast_data, permanent, queries, vote_packets},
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
        let _ = std::fs::remove_file(self.path.with_extension("json.lock"));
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
        queries::coloring(&fixture.context(&state), ACCOUNT, Cs26008 { act_id: 50414 }).unwrap();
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
    let inventory = Inventory::from_login(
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
