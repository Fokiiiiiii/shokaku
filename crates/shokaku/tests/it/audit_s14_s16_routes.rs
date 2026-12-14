use prost::Message;
use shokaku::{
    gm::command::GmProgress,
    login::{
        Region,
        new_account::{NewAccount, generate_created},
        projection::project_with_data,
        snapshot::Snapshot,
    },
    network::{
        router::{Ctx, FixedClock, Router},
        routes::router,
        session::Session,
        tracking_packets::{Cs10991, Cs10992, Cs10993, TrackInfo},
    },
    operations::commission_run::{CommissionRun, refresh_for_login},
    player::{document::PlayerDocument, gamedata::GameData, state::PlayerState, store},
    proto::*,
    protocol::{Frame, read_frame},
    ship::ur_exchange_tracking,
    shop::protocols::{SkinPreviewRequest, SkinPreviewResponse},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

const ACCOUNT: u32 = 190001;
const DAY: u32 = 86_400;
const MIDNIGHT: u32 = 1_800_000_000 / DAY * DAY - 9 * 3600;

struct Fixture {
    data: GameData,
    path: PathBuf,
    router: Router,
    snapshot: Snapshot,
}

impl Fixture {
    fn new() -> Option<Self> {
        let data =
            GameData::load(PathBuf::from(std::env::var_os("SHOKAKU_TEST_GAMEDATA")?)).unwrap();
        let snapshot = generate_created(
            NewAccount {
                name: "Player".into(),
                ship_id: 301051,
                account_id: ACCOUNT,
                now: MIDNIGHT,
            },
            &data,
            Region::Jp,
        )
        .unwrap();
        Some(Self {
            data,
            path: crate::support::temp_dir().join("audit-state.json"),
            router: router(),
            snapshot,
        })
    }

    fn init(&self, mut doc: PlayerDocument) -> PlayerState {
        doc.account_id = ACCOUNT;
        doc.commander_id = ACCOUNT;
        doc.region = "JP".into();
        store::initialize(&self.path, &doc).unwrap();
        self.load()
    }

    fn load(&self) -> PlayerState {
        PlayerState::load(
            &self.path,
            Region::Jp,
            self.snapshot.authenticated_profile(ACCOUNT).unwrap(),
            &BTreeSet::from([1, 2]),
        )
        .unwrap()
    }

    fn context<'a>(&'a self, state: &'a PlayerState, clock: &'a FixedClock) -> Ctx<'a> {
        Ctx {
            player_state: Some(state),
            grant: None,
            snapshot: Some(&self.snapshot),
            gamedata: Some(&self.data),
            clock,
        }
    }

    fn send(
        &self,
        state: &PlayerState,
        now: u32,
        authenticated: bool,
        id: u16,
        payload: impl Message,
    ) -> Option<Vec<Frame>> {
        self.router.dispatch_all(
            &self.context(state, &FixedClock(now)),
            &Session {
                peer: "127.0.0.1:1".parse().unwrap(),
                authenticated: authenticated.then_some(ACCOUNT),
            },
            &frame(id, payload.encode_to_vec()),
        )
    }

    fn request<T: Message + Default>(
        &self,
        state: &PlayerState,
        now: u32,
        id: u16,
        payload: impl Message,
    ) -> T {
        let frames = self.send(state, now, true, id, payload).unwrap();
        assert_eq!(frames[0].packet_id, id + 1);
        T::decode(frames[0].payload.as_slice()).unwrap()
    }

    fn login(&self, state: &PlayerState, now: u32) -> BTreeMap<u16, Vec<Vec<u8>>> {
        refresh_for_login(&self.context(state, &FixedClock(now)), ACCOUNT).unwrap();
        let bytes = state
            .read(Some(ACCOUNT), |doc| {
                project_with_data(
                    &self.snapshot,
                    ACCOUNT,
                    &frame(11001, vec![8, 0]),
                    doc,
                    now,
                    None,
                    &Default::default(),
                    Some(&self.data),
                )
                .unwrap()
            })
            .unwrap();
        let mut input = bytes.as_slice();
        let mut result = BTreeMap::<u16, Vec<Vec<u8>>>::new();
        while let Some(frame) = read_frame(&mut input).unwrap() {
            result
                .entry(frame.packet_id)
                .or_default()
                .push(frame.payload);
        }
        result
    }
}

fn frame(packet_id: u16, payload: Vec<u8>) -> Frame {
    Frame {
        marker: 0,
        packet_id,
        packet_index: 1,
        payload,
    }
}

fn balance(profile: &Sc11003, id: u32) -> u32 {
    profile
        .resource_list
        .iter()
        .find(|row| row.r#type == id)
        .map_or(0, |row| row.num)
}

#[test]
fn audit_s14_tracking_records_authenticated_payloads_and_preview_toggles() {
    let Some(fixture) = Fixture::new() else {
        return;
    };
    let state = fixture.init(PlayerDocument::default());
    let action = Cs10993 {
        action_system: 2,
        action_id: 7,
        action_des: "preview".into(),
        action_arg: Some(0),
    };
    assert!(
        fixture
            .send(&state, MIDNIGHT, false, 10993, action.clone())
            .is_none()
    );
    assert!(
        fixture
            .send(&state, MIDNIGHT, true, 10993, action)
            .unwrap()
            .is_empty()
    );
    assert!(
        fixture
            .send(&state, MIDNIGHT, true, 10993, Cs10991::default())
            .unwrap()
            .is_empty()
    );
    assert!(
        fixture
            .send(
                &state,
                MIDNIGHT,
                true,
                10991,
                Cs10991 {
                    infos: vec![TrackInfo {
                        track_typ: 4,
                        track_time: 6,
                        int_args: vec![-2],
                        str_args: vec![]
                    }]
                }
            )
            .unwrap()
            .is_empty()
    );
    assert!(
        fixture
            .send(
                &state,
                MIDNIGHT,
                true,
                10992,
                Cs10992 {
                    track_type: 1,
                    event_id: 9,
                    para1: "event".into(),
                    para2: String::new(),
                    para3: String::new(),
                }
            )
            .unwrap()
            .is_empty()
    );
    assert!(
        fixture
            .send(
                &state,
                MIDNIGHT,
                true,
                11212,
                ur_exchange_tracking::Request {
                    track_typ: 1,
                    ship_tid: 19901,
                    from: 2,
                }
            )
            .unwrap()
            .is_empty()
    );
    for (flag, result) in [(1, 0), (0, 0), (2, 1)] {
        let ack: SkinPreviewResponse = fixture.request(
            &state,
            MIDNIGHT,
            16203,
            SkinPreviewRequest { flag: Some(flag) },
        );
        assert_eq!(
            ack.ret,
            Some(result),
            "flag {flag}, stored {:?}",
            state.read(Some(ACCOUNT), |doc| doc.tracking_events.len())
        );
    }
    drop(state);
    fixture
        .load()
        .read(Some(ACCOUNT), |doc| {
            let events = &doc.tracking_events;
            assert_eq!(
                events.iter().map(|event| event.packet).collect::<Vec<_>>(),
                [10993, 10991, 10992, 11212, 16203, 16203]
            );
            assert_eq!(events[0].data["action_des"], "preview");
            assert_eq!(events[1].data["infos"][0]["int_args"][0], -2);
            assert_eq!(events[2].data["event_id"], 9);
            assert_eq!(events[3].data["ship_tid"], 19901);
            assert_eq!(events[4].data["flag"], 1);
            assert_eq!(events[5].data["flag"], 0);
        })
        .unwrap();
}

#[test]
fn audit_s15_shop_spends_configured_currencies_and_projects_minigame_rewards() {
    let Some(fixture) = Fixture::new() else {
        return;
    };
    let mut value = serde_json::to_value(PlayerDocument::default()).unwrap();
    value["gm_event"] = serde_json::json!({"past": {"51141": {
        "starts": MIDNIGHT, "ends": MIDNIGHT + DAY, "points": 300
    }}});
    value["inventory"] =
        serde_json::json!({"deltas": [{"kind": "Resource", "id": 12, "amount": 15000}]});
    let state = fixture.init(serde_json::from_value(value).unwrap());
    let exchange = |state: &PlayerState, id| {
        fixture.request::<Sc11203>(
            state,
            MIDNIGHT,
            11202,
            Cs11202 {
                activity_id: 51136,
                cmd: 1,
                arg1: Some(id),
                arg2: Some(1),
                ..Default::default()
            },
        )
    };
    assert_eq!(exchange(&state, 4173).result, 1);
    let bought = exchange(&state, 4174);
    assert_eq!(bought.result, 0);
    assert_eq!(
        bought.award_list,
        [Dropinfo {
            r#type: 1,
            id: 752,
            number: 1
        }]
    );
    drop(state);
    let state = fixture.load();
    let profile = Sc11003::decode(fixture.login(&state, MIDNIGHT)[&11003][0].as_slice()).unwrap();
    assert_eq!((balance(&profile, 751), balance(&profile, 752)), (150, 1));
    let bought = exchange(&state, 4173);
    assert_eq!(bought.result, 0);
    assert_eq!(
        bought.award_list,
        [Dropinfo {
            r#type: 1,
            id: 1,
            number: 100
        }]
    );
    assert_eq!(exchange(&state, 4173).result, 1);
    for (goodsid, id, kind) in [(31, 169, 5), (41, 601, 14)] {
        let request = Cs26152 {
            goodsid,
            selected: vec![SelectInfo { id, num: 1 }],
        };
        let reply: Sc26153 = fixture.request(&state, MIDNIGHT, 26152, request.clone());
        assert_eq!(reply.result, 0);
        assert_eq!(
            reply.drop_list,
            [Dropinfo {
                r#type: kind,
                id,
                number: 1
            }]
        );
        let duplicate: Sc26153 = fixture.request(&state, MIDNIGHT, 26152, request);
        assert_eq!(duplicate.result, 1);
    }
    drop(state);
    let frames = fixture.login(&fixture.load(), MIDNIGHT);
    let updated = Sc11003::decode(frames[&11003][0].as_slice()).unwrap();
    assert_eq!(balance(&updated, 751), 150);
    assert_eq!(balance(&updated, 752), 0);
    assert_eq!(balance(&updated, 1), balance(&profile, 1) + 100);
    assert_eq!(balance(&updated, 12), balance(&profile, 12) - 15_000);
    let dorm = Sc19001::decode(frames[&19001][0].as_slice()).unwrap();
    assert!(
        dorm.furniture_id_list
            .iter()
            .any(|row| row.id == 169 && row.count == 1)
    );
    let skins = Sc14101::decode(frames[&14101][0].as_slice()).unwrap();
    assert!(
        skins
            .equip_skin_list
            .iter()
            .any(|row| row.id == 601 && row.count == 1)
    );
}

#[test]
fn captured_commission_keeps_its_running_ship_and_does_not_seed_offers() {
    let Some(fixture) = Fixture::new() else {
        return;
    };
    let doc = PlayerDocument {
        gm: Some(GmProgress {
            commander_level: Some(20),
            ..Default::default()
        }),
        commission_runs: BTreeMap::from([(
            101,
            CommissionRun {
                finish_time: MIDNIGHT + 3600,
                ship_ids: vec![1],
                over_time: Some(0),
                offered: true,
                completed: false,
            },
        )]),
        ..Default::default()
    };
    let state = fixture.init(doc);
    let frames = fixture.login(&state, MIDNIGHT);
    let list = Sc13002::decode(frames[&13002][0].as_slice()).unwrap();
    assert_eq!(list.max_team, 0);
    assert_eq!(list.collection_list.len(), 1);
    assert_eq!(list.collection_list[0].id, 101);
    assert_eq!(list.collection_list[0].finish_time, MIDNIGHT + 3600);
    assert_eq!(list.collection_list[0].ship_id_list, [1]);
}

#[test]
fn audit_s16_commissions_unlock_refresh_and_keep_claimed_rewards_on_login() {
    let Some(fixture) = Fixture::new() else {
        return;
    };
    let mut doc = PlayerDocument::default();
    let mut ship = Sc12001::decode(fixture.snapshot.payload(12001).unwrap())
        .unwrap()
        .shiplist
        .into_iter()
        .find(|ship| ship.id == 1)
        .unwrap();
    ship.id = 3;
    doc.gm = Some(GmProgress {
        commander_level: Some(11),
        ships: BTreeMap::from([(3, ship.encode_to_vec())]),
        ..Default::default()
    });
    let state = fixture.init(doc);
    let before_night = MIDNIGHT + 21 * 3600 - 1;
    let list = |frames: &BTreeMap<u16, Vec<Vec<u8>>>| {
        Sc13002::decode(frames[&13002][0].as_slice()).unwrap()
    };
    assert_eq!(list(&fixture.login(&state, before_night)).max_team, 0);
    state
        .write(Some(ACCOUNT), |doc| {
            doc.gm.as_mut().unwrap().commander_level = Some(12);
            doc.chat_room_id = Some(7);
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();
    let unlocked = fixture
        .send(&state, before_night, true, 13009, Cs13009 { r#type: 0 })
        .unwrap();
    assert_eq!(unlocked[1].packet_id, 13002);
    let advertised = Sc13002::decode(unlocked[1].payload.as_slice()).unwrap();
    let initial = fixture.login(&state, before_night);
    let initial_list = list(&initial);
    assert_eq!(initial_list.max_team, 2);
    assert_eq!(initial_list, advertised);
    assert!(
        initial_list
            .collection_list
            .iter()
            .any(|event| event.id == 101)
    );
    let ship_ids = vec![1, 3];
    let start = |state: &PlayerState, now, id| {
        fixture.request::<Sc13004>(
            state,
            now,
            13003,
            Cs13003 {
                id,
                ship_id_list: ship_ids.clone(),
            },
        )
    };
    let flush = |state: &PlayerState, now| {
        fixture.request::<Sc13010>(state, now, 13009, Cs13009 { r#type: 0 })
    };
    assert_eq!(start(&state, before_night, 101).result, 0);
    let night = flush(&state, before_night + 1);
    assert_eq!(night.result, 0);
    let night_end = MIDNIGHT + DAY + 3 * 3600;
    let night_ids = |list: &[Collectioninfo]| {
        list.iter()
            .filter(|row| row.over_time == night_end)
            .map(|row| row.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(night_ids(&night.collection_list).len(), 4);
    drop(state);
    let state = fixture.load();
    let midnight = flush(&state, MIDNIGHT + DAY);
    assert_eq!(
        night_ids(&midnight.collection_list),
        night_ids(&night.collection_list)
    );
    let running = midnight
        .collection_list
        .iter()
        .find(|row| row.id == 101)
        .unwrap();
    assert_eq!(running.ship_id_list, ship_ids);
    assert_eq!(running.finish_time, before_night + 1800);
    assert!(midnight.collection_list.iter().any(|row| {
        row.over_time == 0
            && !initial_list
                .collection_list
                .iter()
                .any(|old| old.id == row.id)
    }));
    assert_eq!(flush(&state, MIDNIGHT + DAY), midnight);
    assert!(night_ids(&flush(&state, night_end).collection_list).is_empty());
    let finish = |state: &PlayerState, now, id| {
        fixture.request::<Sc13006>(state, now, 13005, Cs13005 { id })
    };
    let reward = finish(&state, night_end, 101);
    assert_eq!(reward.result, 0);
    assert!(
        reward
            .drop_list
            .iter()
            .any(|drop| (drop.r#type, drop.id, drop.number) == (1, 1, 20))
    );
    assert_eq!(finish(&state, night_end, 101).result, 1);
    drop(state);
    let state = fixture.load();
    let frames = fixture.login(&state, night_end);
    let profile = Sc11003::decode(frames[&11003][0].as_slice()).unwrap();
    let base = Sc11003::decode(initial[&11003][0].as_slice()).unwrap();
    assert_eq!(profile.collect_attack_count, base.collect_attack_count + 1);
    assert_eq!(profile.chat_room_id, 7);
    assert_eq!(balance(&profile, 1), balance(&base, 1) + 20);
    assert_eq!(balance(&profile, 16), balance(&base, 16));
    state
        .read(Some(ACCOUNT), |doc| {
            for id in &ship_ids {
                let ship = Shipinfo::decode(doc.trained_ship(*id).unwrap().as_slice()).unwrap();
                assert_eq!(ship.exp, reward.exp);
            }
        })
        .unwrap();
    assert!(
        state
            .write(Some(ACCOUNT), |doc| {
                doc.commission_runs.insert(
                    106,
                    CommissionRun {
                        finish_time: night_end + 1,
                        ship_ids: ship_ids.clone(),
                        offered: true,
                        ..Default::default()
                    },
                );
                Ok::<_, ()>(())
            })
            .is_some_and(|result| result.is_ok())
    );
    let fuel = finish(&state, night_end + 1, 106);
    assert_eq!(fuel.result, 0);
    assert!(
        fuel.drop_list
            .iter()
            .any(|drop| (drop.r#type, drop.id, drop.number) == (1, 2, 12))
    );
    assert!(
        fuel.drop_list
            .iter()
            .any(|drop| (drop.r#type, drop.id, drop.number) == (2, 15008, 4))
    );
    drop(state);
    let state = fixture.load();
    let next = fixture.login(&state, night_end + 1);
    let updated = Sc11003::decode(next[&11003][0].as_slice()).unwrap();
    assert_eq!(balance(&updated, 2), balance(&profile, 2) + 12);
    assert_eq!(balance(&updated, 17), balance(&profile, 17));
    assert_eq!(updated.collect_attack_count, base.collect_attack_count + 2);
    let count = |payload: &[u8]| {
        Sc15001::decode(payload)
            .unwrap()
            .item_list
            .iter()
            .find(|row| row.id == 15008)
            .map_or(0, |row| row.count)
    };
    assert_eq!(count(&next[&15001][0]), count(&frames[&15001][0]) + 4);
    let login_ships = next[&12001]
        .iter()
        .chain(next.get(&12010).into_iter().flatten())
        .flat_map(|payload| Sc12001::decode(payload.as_slice()).unwrap().shiplist)
        .map(|ship| (ship.id, (ship.level, ship.exp)))
        .collect::<BTreeMap<_, _>>();
    state
        .read(Some(ACCOUNT), |doc| {
            for id in &ship_ids {
                let ship = Shipinfo::decode(doc.trained_ship(*id).unwrap().as_slice()).unwrap();
                assert_eq!(login_ships[id], (ship.level, ship.exp));
            }
        })
        .unwrap();
}
