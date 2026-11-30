use crate::common;

use prost::Message;
use serde_json::Value;
use shokaku::{
    educate::{new_choices, new_final, new_flow, new_lifecycle, new_map_and_interactions},
    login::{Region, snapshot::Snapshot},
    network::router::{Commander, Ctx, FixedClock},
    player::{gamedata::GameData, state::PlayerState},
    proto::*,
};
use std::{collections::BTreeMap, path::Path};

fn table(root: &Path, name: &str) -> BTreeMap<u32, Value> {
    let path = root.join("ShareCfg").join(format!("child2_{name}.json"));
    let data: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    data.as_array()
        .unwrap()
        .iter()
        .filter_map(|row| Some((row.get("id")?.as_u64()? as u32, row.clone())))
        .collect()
}

fn edit_tb(state: &PlayerState, id: u32, edit: impl FnOnce(&mut Tbinfo)) {
    let edited = state
        .write(Some(190001), |doc| {
            let character = doc
                .new_educate
                .as_mut()
                .unwrap()
                .characters
                .get_mut(&id)
                .unwrap();
            let mut tb = Tbinfo::decode(character.tb.as_slice()).unwrap();
            edit(&mut tb);
            character.tb = tb.encode_to_vec();
            Ok::<_, ()>(())
        })
        .unwrap();
    assert!(edited.is_ok(), "character {id}");
}

fn read(ctx: &Ctx<'_>, id: u32) -> Sc29002 {
    let reply = new_lifecycle::request(ctx, Commander(190001), Cs29001 { id }).unwrap();
    assert_eq!(reply.result, 0);
    reply
}

fn owns(tb: &Tbinfo, kind: u64, id: u64) -> u64 {
    let values = match kind {
        1 => &tb.res.attrs,
        2 => &tb.res.resource,
        _ => return 0,
    };
    values
        .iter()
        .find(|v| u64::from(v.key) == id)
        .map_or(0, |v| u64::from(v.value))
}

fn can_choose(tb: &Tbinfo, rule: &Value, conditions: &BTreeMap<u32, Value>) -> bool {
    if let Some(id) = rule.as_u64() {
        let cfg = &conditions[&(id as u32)];
        let args = &cfg["param"];
        let (value, operator, limit) = match cfg["type"].as_u64() {
            Some(1) => (
                owns(tb, args[0].as_u64().unwrap(), args[1].as_u64().unwrap()),
                &args[2],
                &args[3],
            ),
            Some(2) => (
                tb.res
                    .attrs
                    .iter()
                    .filter(|v| matches!(v.key, 101..=104 | 301..=304))
                    .map(|v| u64::from(v.value))
                    .sum(),
                &args[0],
                &args[1],
            ),
            _ => return false,
        };
        let limit = limit.as_u64().unwrap();
        return match operator.as_str() {
            Some(">=") => value >= limit,
            Some("<=") => value <= limit,
            Some(">") => value > limit,
            Some("<") => value < limit,
            Some("=" | "==") => value == limit,
            _ => false,
        };
    }
    let rules = rule.as_array().unwrap();
    match rules.first().and_then(Value::as_str) {
        Some("&&") => rules[1]
            .as_array()
            .unwrap()
            .iter()
            .all(|rule| can_choose(tb, rule, conditions)),
        Some("||") => rules[1]
            .as_array()
            .unwrap()
            .iter()
            .any(|rule| can_choose(tb, rule, conditions)),
        _ => rules.iter().all(|rule| can_choose(tb, rule, conditions)),
    }
}

fn finish_nodes(
    ctx: &Ctx<'_>,
    id: u32,
    mut node: u32,
    nodes: &BTreeMap<u32, Value>,
    conditions: &BTreeMap<u32, Value>,
) {
    for _ in 0..200 {
        if node == 0 {
            return;
        }
        let cfg = &nodes[&node];
        let branch =
            match cfg["next_type"].as_u64().unwrap() {
                2 => {
                    let tb = read(ctx, id).tb;
                    Some(
                        cfg["next"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|val| val.as_u64().unwrap() as u32)
                            .find(|branch| {
                                let option = &nodes[branch];
                                can_choose(&tb, &option["option_condition"], conditions)
                                    && option["option_cost"].as_array().unwrap().iter().all(
                                        |cost| {
                                            owns(
                                                &tb,
                                                cost[0].as_u64().unwrap(),
                                                cost[1].as_u64().unwrap(),
                                            ) >= cost[2].as_u64().unwrap()
                                        },
                                    )
                            })
                            .unwrap_or_else(|| panic!("no affordable branch for {id}/{node}")),
                    )
                }
                4 => Some(cfg["next"][0][0].as_u64().unwrap() as u32),
                _ => None,
            };
        let reply = new_flow::trigger_node(ctx, Commander(190001), Cs29030 { id, branch }).unwrap();
        assert_eq!(
            reply.result, 0,
            "character {id}, node {node}, branch {branch:?}"
        );
        node = reply.next_node;
    }
    panic!("node chain did not finish: {id}/{node}");
}

#[test]
fn jp_new_educate_playthroughs_persist_through_endings() {
    let (Some(path), Some(root)) = (
        std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE"),
        std::env::var_os("SHOKAKU_TEST_GAMEDATA"),
    ) else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let root = std::path::PathBuf::from(root);
    let data = GameData::load(&root).unwrap();
    let rounds = table(&root, "round");
    let targets = table(&root, "target");
    let nodes = table(&root, "node");
    let conditions = table(&root, "condition");
    let events = table(&root, "site_event_group");
    let shops = table(&root, "shop");
    let snapshot = Snapshot::load(&path, Region::Jp, 190001).unwrap();
    let (server, state_path, _, _) = common::start(&path, &snapshot);
    drop(server);
    let load = || {
        PlayerState::load(
            &state_path,
            Region::Jp,
            snapshot.authenticated_profile(190001).unwrap(),
            snapshot.owned_ship_ids(),
        )
        .unwrap()
    };
    let clock = FixedClock(3_000_000);
    let commander = Commander(190001);
    macro_rules! context {
        ($state:expr) => {
            Ctx {
                grant: None,
                player_state: Some($state),
                snapshot: Some(&snapshot),
                gamedata: Some(&data),
                clock: &clock,
            }
        };
    }

    for (id, normal, travel, shop, branch_event) in [(1, 1, 4, 5, 4101), (2, 7, 10, 3002, 3200101)]
    {
        let finish = |ctx: &Ctx<'_>, node| finish_nodes(ctx, id, node, &nodes, &conditions);
        let mut state = load();
        for turn in 1..=20 {
            let ctx = context!(&state);
            assert_eq!(read(&ctx, id).tb.round.round, turn);
            let row = &rounds[&(if id == 1 { turn } else { 100 + turn })];
            let event = new_lifecycle::main_event(&ctx, commander, Cs29011 { id }).unwrap();
            assert_eq!(event.result, 0);
            finish(&ctx, event.first_node);
            if row["benefit_select"]
                .as_array()
                .is_some_and(|v| !v.is_empty())
            {
                let reply = new_choices::get_talents(&ctx, commander, Cs29019 { id }).unwrap();
                assert_eq!(reply.result, 0);
                let owned = read(&ctx, id).tb.talent.talents;
                assert!(reply.talents.iter().all(|talent| !owned.contains(talent)));
                let talent = reply.talents[0];
                assert_eq!(
                    new_choices::select_talent(&ctx, commander, Cs29023 { id, talent })
                        .unwrap()
                        .result,
                    0
                );
            } else {
                assert_eq!(
                    new_choices::get_talents(&ctx, commander, Cs29019 { id })
                        .unwrap()
                        .result,
                    0
                );
            }
            let choose = new_final::get_choose(&ctx, commander, Cs29126 { id }).unwrap();
            assert_eq!(choose.result, 0);
            if id == 2 && turn == 1 {
                let fsm = choose.fsm.unwrap();
                assert_eq!(fsm.priority_fsm[0].system_no, 100);
                let options =
                    new_choices::request_choices(&ctx, commander, Cs29107 { id }).unwrap();
                assert_eq!(options.result, 0);
                let options = options.cache.unwrap();
                assert_eq!(options.selects.len(), 3);
                assert!(options.selects.iter().all(|drop| drop.r#type == 10_000));
                let picked =
                    new_choices::make_choice(&ctx, commander, Cs29103 { id, index: 1 }).unwrap();
                assert_eq!(picked.result, 0);
                let tb = read(&ctx, id).tb;
                assert!(tb.fsm.priority_fsm.is_empty());
                assert!(
                    tb.benefit
                        .actives
                        .iter()
                        .any(|active| active.id == options.selects[0].id)
                );
            }
            let map = new_map_and_interactions::get_map(&ctx, commander, Cs29060 { id }).unwrap();
            assert_eq!(map.result, 0);
            let site = map.fsm_site.unwrap();
            if turn == 8 {
                assert!(!site.shops.is_empty(), "character {id}");
                let money = if id == 1 { 1 } else { 301 };
                let price = shops[&shop]["resource_num"].as_u64().unwrap() as u32;
                edit_tb(&state, id, |tb| {
                    tb.fsm.cache[0].cache_site[0].shops = vec![shop];
                    if let Some(balance) = tb.res.resource.iter_mut().find(|v| v.key == money) {
                        balance.value = balance.value.max(4 * price);
                    } else {
                        tb.res.resource.push(Kvdata {
                            key: money,
                            value: 4 * price,
                        });
                    }
                });
                let request = || Cs29066 { id, shop, num: 1 };
                let reply = new_map_and_interactions::shopping(&ctx, commander, request()).unwrap();
                assert_eq!(reply.result, 0, "character {id}, shop {shop}");
                assert!(!reply.drop.base_drop.is_empty());
                drop(state);
                state = load();
                let ctx = context!(&state);
                let reopened = new_map_and_interactions::get_map(&ctx, commander, Cs29060 { id })
                    .unwrap()
                    .fsm_site
                    .unwrap();
                assert_eq!(reopened.shops, [shop]);
                assert_eq!(
                    reopened.buys,
                    [Kvdata {
                        key: shop,
                        value: 1
                    }]
                );
                assert_ne!(
                    new_map_and_interactions::shopping(&ctx, commander, request())
                        .unwrap()
                        .result,
                    0
                );
            }
            let ctx = context!(&state);
            if turn == 2 || turn == 3 {
                for work_id in [travel, travel, normal] {
                    let visit = new_map_and_interactions::map_normal(
                        &ctx,
                        commander,
                        Cs29062 { id, work_id },
                    )
                    .unwrap();
                    assert_eq!(
                        visit.result, 0,
                        "character {id}, turn {turn}, work {work_id}"
                    );
                    finish(&ctx, visit.first_node);
                }
            }
            if turn == 4 {
                assert!(!site.events.is_empty(), "character {id}");
                edit_tb(&state, id, |tb| {
                    let events = &mut tb.fsm.cache[0].cache_site[0].events;
                    if !events.contains(&branch_event) {
                        events.push(branch_event);
                    }
                });
                let request = || Cs29064 {
                    id,
                    event: branch_event,
                };
                let visit =
                    new_map_and_interactions::map_event(&ctx, commander, request()).unwrap();
                assert_eq!(visit.result, 0, "character {id}, event {branch_event}");
                let node = events[&branch_event]["node_id"].as_u64().unwrap() as u32;
                assert_eq!(visit.first_node, node);
                assert_eq!(nodes[&node]["next_type"].as_u64(), Some(2));
                finish(&ctx, node);
                assert_ne!(
                    new_map_and_interactions::map_event(&ctx, commander, request())
                        .unwrap()
                        .result,
                    0
                );
            }
            if turn == 12 {
                let character = map.characters[0];
                let visit =
                    new_map_and_interactions::map_ship(&ctx, commander, Cs29068 { id, character })
                        .unwrap();
                assert_eq!(visit.result, 0);
                finish(&ctx, visit.first_node);
            }
            let value = match (id, row["stage"].as_u64().unwrap() > 1) {
                (1, false) => 1106,
                (1, true) => 1122,
                (_, false) => 1206,
                (_, true) => 1222,
            };
            let plan = new_flow::schedule(
                &ctx,
                commander,
                Cs29040 {
                    id,
                    plans: vec![Kvdata { key: 1, value }],
                },
            )
            .unwrap();
            assert_eq!(plan.result, 0, "character {id}, turn {turn}, plan {value}");
            let step = new_flow::next_plan(&ctx, commander, Cs29042 { id }).unwrap();
            assert_eq!(step.result, 0);
            finish(&ctx, step.first_node);
            assert_eq!(
                new_map_and_interactions::extra_drop(&ctx, commander, Cs29048 { id })
                    .unwrap()
                    .result,
                0
            );
            assert_eq!(
                new_map_and_interactions::enter_assess(&ctx, commander, Cs29050 { id })
                    .unwrap()
                    .result,
                0
            );
            let target_id = row["target_id"].as_u64().unwrap() as u32;
            if target_id != 0 {
                let tb = read(&ctx, id).tb;
                let sum: u64 = tb
                    .res
                    .attrs
                    .iter()
                    .filter(|v| matches!(v.key, 101..=104 | 301..=304))
                    .map(|v| u64::from(v.value))
                    .sum();
                let rank = targets[&target_id]["attr_sum_level"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .rposition(|v| sum >= v.as_u64().unwrap())
                    .unwrap() as u32
                    + 1;
                let assessment =
                    new_lifecycle::assess(&ctx, commander, Cs29013 { id, rank }).unwrap();
                assert_eq!(
                    assessment.result, 0,
                    "character {id}, turn {turn}, rank {rank}"
                );
                finish(&ctx, assessment.first_node);
            }
            if turn != 20 {
                let phase = new_flow::change_phase(&ctx, commander, Cs29025 { id }).unwrap();
                assert_eq!(phase.result, 0, "character {id}, turn {turn}");
                finish(&ctx, phase.first_node);
            }
            if turn == 10 {
                let before = read(&ctx, id).tb;
                drop(state);
                state = load();
                assert_eq!(read(&context!(&state), id).tb, before);
            }
        }
        let ctx = context!(&state);
        let endings = new_lifecycle::get_endings(&ctx, commander, Cs29003 { id }).unwrap();
        assert_eq!(endings.result, 0);
        let ending_id = endings.endings[0];
        assert_eq!(
            new_lifecycle::select_ending(&ctx, commander, Cs29005 { id, ending_id })
                .unwrap()
                .result,
            0
        );
        drop(state);
        let state = load();
        let ctx = context!(&state);
        assert_eq!(
            read(&ctx, id).tb.fsm.cache[0].cache_end[0].select,
            ending_id
        );
        if id == 2 {
            let phase = new_flow::change_phase(&ctx, commander, Cs29025 { id }).unwrap();
            assert_eq!(phase.result, 0);
            assert_eq!(read(&ctx, id).tb.round.round, 21);
        }
    }
    std::fs::remove_file(state_path).unwrap();
}
