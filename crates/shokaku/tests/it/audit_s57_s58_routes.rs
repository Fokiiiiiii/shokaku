use prost::Message;
use shokaku::{
    login::{
        Region,
        new_account::{NewAccount, generate_created},
        projection::project_with_data,
        snapshot::Snapshot,
    },
    minigame::arcade::{HubProgress, MiniGameState},
    network::{
        router::{Ctx, FixedClock},
        routes::router,
        session::Session,
    },
    player::{document::PlayerDocument, gamedata::GameData, state::PlayerState, store},
    proto::*,
    protocol::{Frame, encode_frame, read_frame},
};
use std::{collections::BTreeSet, path::PathBuf};

const ACCOUNT: u32 = 190001;
const FEB_12: u32 = 1_770_822_000;

struct Fixture {
    data: GameData,
    snapshot: Snapshot,
    path: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let data = GameData::load(crate::support::real_gamedata()).unwrap();
        let snapshot = generate_created(
            NewAccount {
                name: "Player".into(),
                ship_id: 301051,
                account_id: ACCOUNT,
                now: FEB_12,
            },
            &data,
            Region::Jp,
        )
        .unwrap();
        Self {
            data,
            snapshot,
            path: crate::support::temp_dir().join("s57-s58.json"),
        }
    }

    fn add_snapshot_activity(&mut self, info: Activityinfo) {
        let mut bytes = Vec::new();
        for frame in self.snapshot.frames() {
            let payload = if frame.packet_id == 11200 {
                Sc11200 {
                    activity_list: vec![info.clone()],
                    ..Default::default()
                }
                .encode_to_vec()
            } else {
                frame.payload.clone()
            };
            bytes.extend(encode_frame(frame.packet_id, frame.packet_index, &payload).unwrap());
        }
        let path = self.path.with_extension("frames");
        std::fs::write(&path, bytes).unwrap();
        self.snapshot = Snapshot::load(path, Region::Jp, ACCOUNT).unwrap();
    }

    fn init(&self, doc: PlayerDocument) -> PlayerState {
        store::initialize(
            &self.path,
            &PlayerDocument {
                account_id: ACCOUNT,
                commander_id: ACCOUNT,
                region: "JP".into(),
                ..doc
            },
        )
        .unwrap();
        self.load()
    }

    fn load(&self) -> PlayerState {
        PlayerState::load(
            &self.path,
            Region::Jp,
            self.snapshot.authenticated_profile(ACCOUNT).unwrap(),
            &BTreeSet::new(),
        )
        .unwrap()
    }

    fn send(&self, state: &PlayerState, now: u32, id: u16, message: impl Message) -> Vec<Frame> {
        router()
            .dispatch_all(
                &Ctx {
                    player_state: Some(state),
                    grant: None,
                    snapshot: Some(&self.snapshot),
                    gamedata: Some(&self.data),
                    clock: &FixedClock(now),
                },
                &Session {
                    peer: "127.0.0.1:1".parse().unwrap(),
                    authenticated: Some(ACCOUNT),
                },
                &Frame {
                    marker: 0,
                    packet_id: id,
                    packet_index: 1,
                    payload: message.encode_to_vec(),
                },
            )
            .unwrap()
    }

    fn login<M: Message + Default>(&self, state: &PlayerState, now: u32, id: u16) -> M {
        let bytes = state
            .read(Some(ACCOUNT), |doc| {
                project_with_data(
                    &self.snapshot,
                    ACCOUNT,
                    &Frame {
                        marker: 0,
                        packet_id: 11001,
                        packet_index: 1,
                        payload: vec![8, 0],
                    },
                    doc,
                    now,
                    None,
                    &Default::default(),
                    Some(&self.data),
                )
                .unwrap()
            })
            .unwrap();
        let mut remaining = bytes.as_slice();
        while let Some(frame) = read_frame(&mut remaining).unwrap() {
            if frame.packet_id == id {
                return M::decode(frame.payload.as_slice()).unwrap();
            }
        }
        panic!("missing login packet {id}");
    }
}

#[test]
#[ignore = "needs SHOKAKU_TEST_GAMEDATA"]
fn audit_s57_s58_minigame_awards_and_tracking_survive_reload() {
    let f = Fixture::new();
    let state = f.init(PlayerDocument {
        mini_games: Some(MiniGameState {
            hubs: [(39, 6), (68, 3)]
                .into_iter()
                .map(|(id, used_cnt)| {
                    (
                        id,
                        HubProgress {
                            available_cnt: 1,
                            used_cnt,
                            ..Default::default()
                        },
                    )
                })
                .collect(),
            ..Default::default()
        }),
        ..Default::default()
    });
    let complete = |hubid, game| Cs26103 {
        hubid,
        cmd: 1,
        args1: vec![0, 0, game],
    };
    let skin = f.send(&state, FEB_12, 26103, complete(68, 81));
    let response = Sc26104::decode(skin[0].payload.as_slice()).unwrap();
    assert_eq!(
        (response.result, response.hub.unwrap().used_cnt),
        (0, Some(4))
    );
    assert_eq!(
        response.award_list,
        [Dropinfo {
            r#type: 9,
            id: 908,
            number: 1
        }]
    );

    let ships = f.send(
        &state,
        FEB_12,
        26105,
        Cs26105 {
            combine: vec![complete(39, 47)],
        },
    );
    assert_eq!(
        ships.iter().map(|f| f.packet_id).collect::<Vec<_>>(),
        [26104, 12042]
    );
    let response = Sc26104::decode(ships[0].payload.as_slice()).unwrap();
    assert_eq!(
        (response.result, response.hub.unwrap().used_cnt),
        (0, Some(7))
    );
    assert_eq!(
        response.award_list,
        [Dropinfo {
            r#type: 4,
            id: 301721,
            number: 1
        }]
    );
    let ship = &Sc12042::decode(ships[1].payload.as_slice())
        .unwrap()
        .ship_list[0];
    assert_eq!(ship.template_id, 301721);

    for (cmd, args1, result) in [
        (5, vec![58, 0], 0),
        (5, vec![58, 1], 0),
        (5, vec![58, 2], 1),
        (100, vec![58, 103], 0),
        (100, vec![47, 103], 1),
    ] {
        let reply = f.send(
            &state,
            FEB_12,
            26103,
            Cs26103 {
                hubid: 49,
                cmd,
                args1,
            },
        );
        assert_eq!(
            Sc26104::decode(reply[0].payload.as_slice()).unwrap().result,
            result
        );
    }
    drop(state);
    let state = f.load();
    state
        .read(Some(ACCOUNT), |doc| {
            let games = doc.mini_games.as_ref().unwrap();
            assert_eq!(games.play_tracking[&58], [1, 1]);
            assert_eq!(games.rank_opens[&58], 1);
            assert_eq!(games.hubs[&49].used_cnt, 0);
            assert!(
                doc.support_shop
                    .as_ref()
                    .unwrap()
                    .ships
                    .contains_key(&ship.id)
            );
        })
        .unwrap();
    assert!(
        f.login::<Sc14101>(&state, FEB_12, 14101)
            .equip_skin_list
            .iter()
            .any(|skin| skin.id == 908 && skin.count == 1)
    );
}

#[test]
#[ignore = "needs SHOKAKU_TEST_GAMEDATA"]
fn audit_s57_s58_love_letter_activity_follows_jp_schedule() {
    let f = Fixture::new();
    let state = f.init(PlayerDocument::default());
    for (now, expected) in [
        (FEB_12 - 1, false),
        (FEB_12, true),
        (FEB_12 + 3 * 86_400, false),
    ] {
        let login: Sc11200 = f.login(&state, now, 11200);
        let parent = login.activity_list.iter().find(|info| info.id == 50400);
        assert_eq!(parent.is_some(), expected);
        assert_eq!(
            login.activity_list.iter().any(|info| info.id == 50401),
            expected
        );
        assert!(!login.activity_list.iter().any(|info| info.id == 6024));
        if let Some(parent) = parent {
            assert!(parent.data1.is_some_and(|group| group > 0));
        }
    }
}

#[test]
#[ignore = "needs SHOKAKU_TEST_GAMEDATA"]
fn audit_s57_s58_love_letter_mail_claim_persists_group_and_flag() {
    let mut f = Fixture::new();
    f.snapshot = f.snapshot.with_commander_level(15).unwrap();
    f.add_snapshot_activity(Activityinfo {
        id: 6024,
        stop_time: FEB_12 + 86_400,
        ..Default::default()
    });
    let state = f.init(PlayerDocument::default());
    let accept = || Cs11202 {
        activity_id: 6024,
        cmd: 1,
        ..Default::default()
    };
    let response = f.send(&state, FEB_12, 11202, accept());
    assert_eq!(
        Sc11203::decode(response[0].payload.as_slice())
            .unwrap()
            .result,
        0
    );
    assert_eq!(response[1].packet_id, 30001);
    let attachments = f.send(
        &state,
        FEB_12,
        30006,
        Cs30006 {
            cmd: 5,
            match_list: Vec::new(),
        },
    );
    assert_eq!(
        Sc30007::decode(attachments[0].payload.as_slice())
            .unwrap()
            .drop_list,
        [Dropinfo {
            r#type: 19,
            id: 44004,
            number: 30105
        }]
    );
    drop(state);
    let state = f.load();
    let rejected = f.send(&state, FEB_12, 11202, accept());
    assert_eq!(
        Sc11203::decode(rejected[0].payload.as_slice())
            .unwrap()
            .result,
        1
    );
    assert_eq!(rejected.len(), 1);
    let login: Sc11200 = f.login(&state, FEB_12, 11200);
    assert!(
        login
            .activity_list
            .iter()
            .any(|info| info.id == 6024 && info.data1 == Some(1))
    );
    let bag: Sc15001 = f.login(&state, FEB_12, 15001);
    assert!(
        bag.item_misc_list
            .iter()
            .any(|item| item.id == 44004 && item.data == 30105)
    );
}

#[test]
#[ignore = "needs SHOKAKU_TEST_GAMEDATA"]
fn audit_s57_s58_boss_rush_rank_reads_only_the_requested_event() {
    let f = Fixture::new();
    let mut doc = PlayerDocument::default();
    doc.activity_permanent
        .get_or_insert_with(Default::default)
        .operation_activities
        .insert(
            51403,
            Activityinfo {
                id: 51403,
                data1: Some(12345),
                ..Default::default()
            }
            .encode_to_vec(),
        );
    let state = f.init(doc);
    let now = 1_795_650_000;
    for (id, points) in [
        (Some(51403), 12345),
        (None, 12345),
        (Some(51402), 0),
        (Some(50014), 0),
    ] {
        let page = f.send(
            &state,
            now,
            18201,
            Cs18201 {
                page: 1,
                r#type: 10,
                act_id: id,
            },
        );
        let list = Sc18202::decode(page[0].payload.as_slice()).unwrap().list;
        let own = f.send(
            &state,
            now,
            18203,
            Cs18203 {
                r#type: 10,
                act_id: id,
            },
        );
        let own = Sc18204::decode(own[0].payload.as_slice()).unwrap();
        assert_eq!((own.point, own.rank), (points, u32::from(points != 0)));
        assert_eq!(
            list.first().map(|row| (row.user_id, row.point)),
            (points != 0).then_some((ACCOUNT, points))
        );
    }
}
