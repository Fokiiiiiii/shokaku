//! Commander level, story tasks, morale and the ships of older saves.
use super::{document::PlayerDocument, gamedata::GameData};
use crate::{
    activity::tasks::{TaskState, story},
    login::{
        Region, account_creation::AccountCreation, new_account::*, snapshot::Snapshot,
        tables::seed_document,
    },
    network::router::{Ctx, FixedClock},
    player::state::PlayerState,
    proto::*,
    protocol::Frame,
    ship::{affection, morale},
};
use prost::Message;
use std::{
    path::PathBuf,
    sync::atomic::{AtomicU32, Ordering},
};

const ID: u32 = 1;
const NOW: u32 = 1_700_000_000;
const DAY: u32 = 86_400;

struct World {
    root: PathBuf,
    data: GameData,
    snapshot: Snapshot,
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn world(name: &str) -> World {
    let root = std::env::temp_dir().join(format!("shokaku-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    for (name, value) in [
        (
            "gameset",
            r#"{"battle_consume_energy":{"key_value":2,"description":""}}"#,
        ),
        ("item_data_statistics", "{}"),
        ("skill_data_template", "{}"),
        ("ship_skin_template", "{}"),
        (
            "ship_data_statistics",
            r#"{"301051":{"name":"a","nationality":1},"2990011":{"name":"b","nationality":1}}"#,
        ),
        (
            "ship_data_template",
            r#"{"301051":{"group_type":30105,"star":2,"energy":150},"2990011":{"group_type":299001,"star":4,"energy":150}}"#,
        ),
        (
            "ship_data_group",
            r#"{"30105":{"group_type":30105},"299001":{"group_type":299001,"handbook_type":2}}"#,
        ),
        (
            "user_level",
            r#"{"1":{"exp":100},"2":{"exp":200},"3":{"exp":300},"4":{"exp":400}}"#,
        ),
        (
            "battle_cost_template",
            r#"{"1":{"enter_energy_cost":1},"3":{"enter_energy_cost":0}}"#,
        ),
        (
            "energy_template",
            r#"{"3":{"lower_bound":31,"upper_bound":120},"4":{"lower_bound":121,"upper_bound":150}}"#,
        ),
        ("intimacy_template", r#"{"7":{"upper_bound":20000}}"#),
        (
            "chapter_template",
            r#"{"101":{"id":101,"map":1,"type":1,"boss_expedition_id":[101010],"num_1":1,"num_2":5,"num_3":1}}"#,
        ),
        (
            "task_data_template",
            r#"{
                "1001":{"id":1001,"type":1,"sub_type":1020,"target_id":101,"target_num":1,"next_task":"1002"},
                "1002":{"id":1002,"type":1,"sub_type":30,"target_id":0,"target_num":3,"next_task":"0"},
                "2001":{"id":2001,"type":3,"sub_type":20,"target_id":0,"target_num":3,"next_task":"0"}
            }"#,
        ),
    ] {
        std::fs::write(root.join(format!("{name}.json")), value).unwrap();
    }
    let data = GameData::load(&root).unwrap();
    let account = NewAccount {
        name: "Commander".into(),
        ship_id: 301051,
        account_id: ID,
        now: NOW,
    };
    let snapshot = generate_created_without_data(account, Region::Jp).unwrap();
    World {
        root,
        data,
        snapshot,
    }
}

impl World {
    fn player(&self, change: impl FnOnce(&mut PlayerDocument)) -> PlayerState {
        let mut doc = PlayerDocument {
            region: "JP".into(),
            account_id: ID,
            commander_id: ID,
            ..Default::default()
        };
        seed_document(&mut doc, &self.snapshot);
        change(&mut doc);
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = self.root.join(format!("player-{number}.json"));
        std::fs::write(&path, serde_json::to_vec(&doc).unwrap()).unwrap();
        PlayerState::load(
            &path,
            Region::Jp,
            self.snapshot.authenticated_profile(ID).unwrap(),
            self.snapshot.owned_ship_ids(),
        )
        .unwrap()
    }

    fn at<'a>(&'a self, state: &'a PlayerState, clock: &'a FixedClock) -> Ctx<'a> {
        Ctx {
            player_state: Some(state),
            grant: None,
            snapshot: Some(&self.snapshot),
            gamedata: Some(&self.data),
            clock,
        }
    }
}

fn created(doc: &mut PlayerDocument) {
    doc.account_creation = Some(AccountCreation {
        id: ID,
        name: "Commander".into(),
        ship_id: 301051,
        created_at: NOW,
    });
}

fn task_state(rows: &[(u32, u32, u32)]) -> TaskState {
    let entries: serde_json::Map<_, _> = rows
        .iter()
        .map(|(id, progress, submit_time)| {
            let entry = serde_json::json!({
                "progress": progress, "accept_time": NOW, "submit_time": submit_time,
            });
            (id.to_string(), entry)
        })
        .collect();
    serde_json::from_value(serde_json::json!({ "entries": entries, "order": [] })).unwrap()
}

fn tasks(state: &PlayerState) -> Vec<(u32, u32)> {
    state
        .read(Some(ID), |doc| {
            let saved = serde_json::to_value(&doc.tasks).unwrap();
            let mut tasks: Vec<_> = saved["entries"]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(id, entry)| {
                    (
                        id.parse().unwrap(),
                        entry["progress"].as_u64().unwrap() as u32,
                    )
                })
                .collect();
            tasks.sort_unstable();
            tasks
        })
        .unwrap()
}

fn ship(state: &PlayerState, id: u32) -> Shipinfo {
    state
        .read(Some(ID), |doc| {
            Shipinfo::decode(doc.ship_rows[&id].body.as_slice()).unwrap()
        })
        .unwrap()
}

fn frame(packet_id: u16, message: &impl Message) -> Frame {
    Frame {
        marker: 0,
        packet_id,
        packet_index: 1,
        payload: message.encode_to_vec(),
    }
}

#[test]
fn a_created_account_gets_its_first_story_task_and_a_captured_one_keeps_its_own() {
    let world = world("story-start");
    let clock = FixedClock(NOW);
    let state = world.player(created);
    story::refresh_for_login(&world.at(&state, &clock), ID);
    assert_eq!(tasks(&state), [(1001, 0)]);
    let captured = world.player(|_| {});
    story::refresh_for_login(&world.at(&captured, &clock), ID);
    assert_eq!(tasks(&captured), []);
}

#[test]
fn story_tasks_keep_the_place_that_a_save_has_reached() {
    let world = world("story-place");
    let clock = FixedClock(NOW + DAY);
    let state = world.player(|doc| {
        created(doc);
        doc.tasks = Some(task_state(&[(1001, 1, NOW), (1002, 2, 0), (2001, 3, NOW)]));
    });
    story::refresh_for_login(&world.at(&state, &clock), ID);
    // Only the daily task starts again.
    assert_eq!(tasks(&state), [(1001, 1), (1002, 2), (2001, 0)]);
}

#[test]
fn building_ships_moves_the_story_task_that_asks_for_it() {
    let world = world("story-build");
    let clock = FixedClock(NOW);
    let state = world.player(|doc| {
        created(doc);
        doc.tasks = Some(task_state(&[(1002, 0, 0)]));
    });
    let ctx = world.at(&state, &clock);
    let request = frame(
        12002,
        &Cs12002 {
            id: 1,
            count: 2,
            ..Default::default()
        },
    );
    let refused = frame(
        12003,
        &Sc12003 {
            result: 1,
            ..Default::default()
        },
    );
    assert!(story::after_request(&ctx, ID, &request, &refused).is_none());
    let accepted = frame(12003, &Sc12003::default());
    let push = story::after_request(&ctx, ID, &request, &accepted).unwrap();
    assert_eq!(push.packet_id, 20002);
    let info = Sc20002::decode(push.payload.as_slice()).unwrap().info;
    assert_eq!((info[0].id, info[0].progress), (1002, 2));
    story::after_request(&ctx, ID, &request, &accepted).unwrap();
    assert_eq!(tasks(&state), [(1002, 3)]);
    assert!(story::after_request(&ctx, ID, &request, &accepted).is_none());
}

#[test]
fn battles_cost_morale_and_time_gives_it_back() {
    let world = world("morale");
    let state = world.player(|_| {});
    let clock = FixedClock(NOW);
    let ctx = world.at(&state, &clock);
    assert_eq!(morale::battle_cost(&world.data, 1), 2);
    assert_eq!(morale::battle_cost(&world.data, 3), 0);
    morale::recover_for_login(&ctx, ID);
    let full = ship(&state, 1).energy;
    let spend = |times| {
        state
            .write(Some(ID), |doc| {
                for _ in 0..times {
                    morale::consume(&ctx, doc, &[1], 2);
                }
                Ok::<_, ()>(())
            })
            .unwrap()
            .ok()
            .unwrap();
    };
    spend(1);
    assert_eq!(ship(&state, 1).energy, full - 2);
    spend(25);
    assert_eq!(ship(&state, 1).energy, full - 52);
    let later = FixedClock(NOW + 3 * 360 + 10);
    morale::recover_for_login(&world.at(&state, &later), ID);
    assert_eq!(ship(&state, 1).energy, full - 52 + 6);
    let next_day = FixedClock(NOW + DAY);
    morale::recover_for_login(&world.at(&state, &next_day), ID);
    assert_eq!(ship(&state, 1).energy, 119);
    spend(1_000);
    assert_eq!(ship(&state, 1).energy, 0);
}

#[test]
fn old_saves_get_the_starting_affection_once_and_keep_what_ships_gained() {
    let world = world("affection");
    let row = |id, intimacy| {
        Shipinfo {
            id,
            template_id: 301051,
            level: 1,
            energy: 150,
            intimacy,
            ..Default::default()
        }
        .encode_to_vec()
    };
    let state = world.player(|doc| {
        doc.insert_built_ship(100, row(100, 0));
        doc.insert_built_ship(101, row(101, 340));
        doc.insert_built_ship(102, row(102, 5_000));
        doc.insert_reward_ship(103, row(103, 9_900));
        // The snapshot's own ship really has this little.
        let own = doc.ship_rows.get_mut(&1).unwrap();
        let mut ship = Shipinfo::decode(own.body.as_slice()).unwrap();
        ship.intimacy = 1_200;
        own.body = ship.encode_to_vec();
    });
    let clock = FixedClock(NOW);
    for _ in 0..2 {
        crate::ship::rows::repair_for_login(&world.at(&state, &clock), ID).unwrap();
        for (id, intimacy) in [
            (1, 1_200),
            (100, 5_000),
            (101, 5_340),
            (102, 5_000),
            (103, 9_900),
        ] {
            assert_eq!(ship(&state, id).intimacy, intimacy, "ship {id}");
        }
    }
}

#[test]
fn old_saves_link_research_ships_without_touching_finished_research() {
    let world = world("research");
    let row = |id, level| {
        Shipinfo {
            id,
            template_id: 2_990_011,
            level,
            energy: 150,
            intimacy: 5_000,
            ..Default::default()
        }
        .encode_to_vec()
    };
    let link = |doc: &PlayerDocument| {
        doc.technology_research
            .as_ref()
            .and_then(|research| research.blueprint_ids.get(&299_001).copied())
    };
    let clock = FixedClock(NOW);
    let state = world.player(|doc| {
        doc.insert_reward_ship(200, row(200, 1));
        doc.insert_reward_ship(201, row(201, 70));
    });
    crate::ship::rows::repair_for_login(&world.at(&state, &clock), ID).unwrap();
    assert_eq!(state.read(Some(ID), link).unwrap(), Some(201));
    let finished = world.player(|doc| {
        doc.insert_reward_ship(200, row(200, 1));
        doc.insert_reward_ship(201, row(201, 70));
        doc.technology_research
            .get_or_insert_with(Default::default)
            .blueprint_ids
            .insert(299_001, 200);
    });
    crate::ship::rows::repair_for_login(&world.at(&finished, &clock), ID).unwrap();
    assert_eq!(finished.read(Some(ID), link).unwrap(), Some(200));
}

#[test]
fn the_commander_level_follows_battle_experience_and_the_console() {
    let world = world("level");
    let data = Some(&world.data);
    let state = world.player(|_| {});
    let gain = |exp| {
        state
            .write(Some(ID), |doc| {
                doc.battle_packets
                    .get_or_insert_with(Default::default)
                    .world_player_exp += exp;
                Ok::<_, ()>(())
            })
            .unwrap()
            .ok()
            .unwrap();
    };
    let progress = || {
        state
            .read(Some(ID), |doc| doc.commander_progress(data))
            .unwrap()
    };
    gain(90);
    assert_eq!(progress(), Some((1, 90)));
    gain(30);
    assert_eq!(progress(), Some((2, 20)));
    state
        .write(Some(ID), |doc| {
            doc.set_commander_level(3);
            Ok::<_, ()>(())
        })
        .unwrap()
        .ok()
        .unwrap();
    assert_eq!(progress(), Some((3, 0)));
    gain(10);
    assert_eq!(progress(), Some((3, 10)));
}

#[test]
fn battles_raise_affection_by_what_the_client_is_told() {
    let world = world("battle-affection");
    let state = world.player(|doc| {
        for (id, intimacy, propose, energy) in [
            (100, 5_000, 0, 100),
            (101, 5_000, 0, 100),
            (102, 9_990, 0, 100),
            (103, 19_998, 1, 100),
            (104, 5_000, 0, 29),
            (105, 5_000, 0, 28),
            (106, 5_000, 0, 0),
        ] {
            let ship = Shipinfo {
                id,
                template_id: 301051,
                level: 1,
                energy,
                intimacy,
                propose,
                ..Default::default()
            };
            doc.insert_built_ship(id, ship.encode_to_vec());
        }
    });
    let clock = FixedClock(NOW);
    let ctx = world.at(&state, &clock);
    let mut shown: Vec<u32> = (100..107).map(|id| ship(&state, id).intimacy).collect();
    let mut fight = |system, score, mvp| {
        let request = Cs40003 {
            statistics: (100..107)
                .chain([100, 999])
                .map(|ship_id| Statisticsinfo {
                    ship_id,
                    damage_cause: u32::from(ship_id == mvp),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        };
        assert_eq!(affection::mvp(&request), mvp);
        let results = state
            .write(Some(ID), |doc| {
                let mut results = affection::result_rows(doc, &request);
                let cost = morale::battle_cost(&world.data, system);
                affection::award(&ctx, doc, cost, score, mvp, &mut results);
                Ok::<_, ()>(results)
            })
            .unwrap()
            .ok()
            .unwrap();
        assert_eq!(results.len(), 7);
        for (value, result) in shown.iter_mut().zip(&results) {
            *value += result.intimacy - 10_000;
            assert_eq!(ship(&state, result.ship_id).intimacy, *value);
        }
        shown.clone()
    };
    let before = fight(1, 1, 100);
    assert_eq!(before, [5_000, 5_000, 9_990, 19_998, 5_000, 5_000, 5_000]);
    assert_eq!(fight(3, 4, 100), before);
    assert_eq!(
        fight(1, 4, 100),
        [5_012, 5_006, 9_996, 20_000, 5_006, 5_000, 5_000]
    );
    assert_eq!(
        fight(1, 2, 100),
        [5_025, 5_012, 10_000, 20_000, 5_012, 5_000, 5_000]
    );
    // Sixteen battles make one point on the ship's page.
    for _ in 0..14 {
        fight(1, 4, 100);
    }
    let after = fight(1, 1, 100);
    assert_eq!(after, [5_200, 5_100, 10_000, 20_000, 5_100, 5_000, 5_000]);
}
