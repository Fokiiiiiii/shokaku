use crate::proto;
use prost::Message;

const INVALID: u32 = 1;
const SYSTEM_MAP: u32 = 4;
const SYSTEM_PLAN: u32 = 5;
const SYSTEM_ASSESS: u32 = 6;
const SYSTEM_TOPIC: u32 = 3;
const SYSTEM_TALENT: u32 = 2;
const SYSTEM_MIND: u32 = 9;
const EMPTY_NODE: u32 = 0;
const SHOP_REFRESH_PRICE: u32 = 150;
const SHOP_REFRESH_TICKET_ID: u32 = 305;
const PRIORITY_CHOOSE: u32 = 100;
const CHOICE_REFUNDS: &[(u32, u32, i32)] = &[(2, 301, 100)];
const EXTRA_DROP_REWARDS: [(u32, u32, i32); 2] = [(2, 1, 10), (2, 301, 10)];
const MAP_EVENTS: [&[(u32, u32)]; 2] = [
    &[
        (4101, 4101001),
        (4102, 4102001),
        (4103, 4103001),
        (4104, 4104001),
        (4105, 4105001),
        (4106, 4106001),
    ],
    &[
        (3200101, 3200101),
        (3200201, 3200201),
        (3200301, 3200301),
        (3200401, 3200401),
        (3200501, 3200501),
        (3200601, 3200601),
    ],
];

struct NormalSite {
    id: u32,
    character: u32,
    node: u32,
    cost_resource: u32,
    cost: u32,
    reward_type: u32,
    resource: u32,
    reward: u32,
}

fn normal_site(id: u32) -> Option<NormalSite> {
    if !(1..=12).contains(&id) {
        return None;
    }
    let character = (id - 1) / 6 + 1;
    let local = (id - 1) % 6;
    let level = (local % 3) as usize;
    let travel = local >= 3;
    Some(NormalSite {
        id,
        character,
        node: if character == 1 {
            30001 + local
        } else {
            3700801 + local
        },
        cost_resource: if character == 1 { 3 } else { 303 },
        cost: 1,
        reward_type: 2,
        resource: match (character, travel) {
            (1, false) => 1,
            (1, true) => 2,
            (2, false) => 301,
            _ => 302,
        },
        reward: if travel {
            [6, 10, 18][level]
        } else {
            [80, 120, 200][level]
        },
    })
}

fn configured_normal_site(
    data: Option<&crate::player::gamedata::GameData>,
    id: u32,
) -> Option<NormalSite> {
    let Some(row) = data.and_then(|data| data.child2_site_normal(id)) else {
        return normal_site(id);
    };
    let number = |value: &serde_json::Value| value.as_u64().and_then(|n| u32::try_from(n).ok());
    let element = |value: &serde_json::Value, index: usize| -> Option<serde_json::Value> {
        value
            .get(index)
            .or_else(|| value.get((index + 1).to_string()))
            .cloned()
    };
    let cost = row.get("cost")?;
    let reward = element(row.get("drop_display")?, 0)?;
    Some(NormalSite {
        id,
        character: number(row.get("character")?)?,
        node: number(row.get("node_id")?)?,
        cost_resource: number(&element(cost, 1)?)?,
        cost: number(&element(cost, 2)?)?,
        reward_type: number(&element(&reward, 0)?)?,
        resource: number(&element(&reward, 1)?)?,
        reward: number(&element(&reward, 2)?)?,
    })
}

fn empty_drops() -> proto::Tbdrops {
    proto::Tbdrops {
        base_drop: Vec::new(),
        benefit_drop: Vec::new(),
        display: proto::Tbdisplay::default(),
    }
}

fn decode_tb(
    character: &crate::educate::new_lifecycle::NewEducateCharacter,
) -> Option<proto::Tbinfo> {
    proto::Tbinfo::decode(character.tb.as_slice())
        .ok()
        .filter(|tb| tb.id != 0 && tb.round.round != 0 && tb.fsm.cache.len() == 1)
}

fn schedule_finished(tb: &proto::Tbinfo) -> bool {
    tb.fsm.cache[0].cache_plan.first().is_some_and(|plan| {
        plan.plans
            .last()
            .is_none_or(|last| plan.cur_index >= last.key)
    })
}

fn invalid_drops() -> proto::Tbdrops {
    empty_drops()
}

pub fn extra_drop(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29048,
) -> Option<proto::Sc29049> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        if tb.fsm.system_no != SYSTEM_PLAN
            || tb.fsm.current_node != EMPTY_NODE
            || !schedule_finished(&tb)
        {
            return Err(());
        }
        let reward = EXTRA_DROP_REWARDS
            .get((request.id - 1) as usize)
            .ok_or(())?;
        let awarded = character.extra_drop_round != tb.round.round;
        if awarded {
            if let Some(resource) = tb
                .res
                .resource
                .iter_mut()
                .find(|resource| resource.key == reward.1)
            {
                resource.value = resource.value.saturating_add(reward.2 as u32);
            } else {
                tb.res.resource.push(proto::Kvdata {
                    key: reward.1,
                    value: reward.2 as u32,
                });
            }
            character.extra_drop_round = tb.round.round;
            character.tb = tb.encode_to_vec();
        }
        Ok::<_, ()>((tb.res, *reward, awarded))
    })?;
    match result {
        Ok((res, reward, true)) => Some(proto::Sc29049 {
            result: 0,
            drop: proto::Tbdrops {
                base_drop: vec![proto::Tbdrop {
                    r#type: reward.0,
                    id: reward.1,
                    number: reward.2,
                }],
                ..empty_drops()
            },
            res,
        }),
        Ok((res, _, false)) => Some(proto::Sc29049 {
            result: 0,
            drop: empty_drops(),
            res,
        }),
        Err(_) => Some(proto::Sc29049 {
            result: INVALID,
            drop: invalid_drops(),
            res: proto::Tbres::default(),
        }),
    }
}

pub fn enter_assess(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29050,
) -> Option<proto::Sc29051> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        if tb.fsm.system_no != SYSTEM_PLAN
            || tb.fsm.current_node != EMPTY_NODE
            || !schedule_finished(&tb)
        {
            return Err(());
        }
        tb.fsm.system_no = SYSTEM_ASSESS;
        tb.fsm.current_node = EMPTY_NODE;
        if let Some(cache) = tb.fsm.cache.first_mut() {
            cache.cache_eval = vec![proto::Tbfsmcacheeval { is_finished: 0 }];
        }
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29051 {
        result: if result.is_ok() { 0 } else { INVALID },
        drop: empty_drops(),
    })
}

fn map_events(character: u32, mut random_below: impl FnMut(u32) -> u32) -> Vec<u32> {
    let mut candidates = MAP_EVENTS
        .get(character.saturating_sub(1) as usize)
        .copied()
        .unwrap_or_default()
        .to_vec();
    let mut selected = Vec::new();
    while !candidates.is_empty() && selected.len() < 3 {
        let index = random_below(candidates.len() as u32) as usize % candidates.len();
        selected.push(candidates.remove(index).0);
    }
    selected.sort_unstable();
    selected
}

pub fn get_map(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29060,
) -> Option<proto::Sc29061> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        if !matches!(
            tb.fsm.system_no,
            0 | SYSTEM_TALENT | SYSTEM_TOPIC | SYSTEM_MAP | SYSTEM_MIND
        ) || tb.fsm.current_node != EMPTY_NODE
        {
            return Err(());
        }
        let mut site = if character.map_round == tb.round.round {
            tb.fsm.cache[0].cache_site.first().cloned()
        } else {
            None
        }
        .unwrap_or_else(|| proto::Tbfsmcachesite {
            events: if tb.round.round >= 3 && tb.round.in_temp == 0 {
                map_events(request.id, |upper| {
                    let mut bytes = [0; 4];
                    let _ = getrandom::fill(&mut bytes);
                    u32::from_le_bytes(bytes) % upper
                })
            } else {
                Vec::new()
            },
            shops: initial_shop_inventory(request.id),
            buys: Vec::new(),
            state: proto::Kvdata { key: 0, value: 0 },
            character_this_round: Vec::new(),
            refresh_count: 0,
        });
        if site.shops.is_empty() {
            site.shops = initial_shop_inventory(request.id);
        }
        tb.fsm.system_no = SYSTEM_MAP;
        let cache = tb.fsm.cache.first_mut().ok_or(())?;
        cache.cache_site = vec![site.clone()];
        character.map_round = tb.round.round;
        if tb.site.works.is_empty() {
            tb.site.works = match request.id {
                1 => vec![1, 4],
                2 => vec![7, 10],
                _ => return Err(()),
            };
        }
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(site)
    })?;
    match result {
        Ok(fsm_site) => Some(proto::Sc29061 {
            result: 0,
            fsm_site: Some(fsm_site),
            characters: Vec::new(),
            drop: empty_drops(),
        }),
        Err(_) => Some(proto::Sc29061 {
            result: INVALID,
            fsm_site: Some(proto::Tbfsmcachesite {
                events: Vec::new(),
                shops: Vec::new(),
                buys: Vec::new(),
                state: proto::Kvdata { key: 0, value: 0 },
                character_this_round: Vec::new(),
                refresh_count: 0,
            }),
            characters: Vec::new(),
            drop: empty_drops(),
        }),
    }
}

pub fn map_normal(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29062,
) -> Option<proto::Sc29063> {
    let site = configured_normal_site(ctx.gamedata, request.work_id);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let site = site.as_ref().ok_or(())?;
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        if tb.id != site.character
            || tb.fsm.system_no != SYSTEM_MAP
            || tb.fsm.current_node != EMPTY_NODE
            || tb.fsm.cache[0].cache_site.is_empty()
            || !tb.site.works.contains(&site.id)
        {
            return Err(());
        }
        let map_site = tb.fsm.cache[0].cache_site.first_mut().ok_or(())?;
        if map_site.state.key != 0 {
            return Err(());
        }
        let resource = tb
            .res
            .resource
            .iter_mut()
            .find(|resource| resource.key == site.cost_resource)
            .ok_or(())?;
        if resource.value < site.cost {
            return Err(());
        }
        resource.value -= site.cost;
        if let Some(reward) = tb
            .res
            .resource
            .iter_mut()
            .find(|resource| resource.key == site.resource)
        {
            reward.value = reward.value.saturating_add(site.reward);
        } else {
            tb.res.resource.push(proto::Kvdata {
                key: site.resource,
                value: site.reward,
            });
        }
        let count = tb
            .site
            .work_counter
            .iter_mut()
            .find(|entry| entry.key == site.id);
        if let Some(count) = count {
            count.value = count.value.saturating_add(1);
        } else {
            tb.site.work_counter.push(proto::Kvdata {
                key: site.id,
                value: 1,
            });
        }
        map_site.state = proto::Kvdata {
            key: 2,
            value: site.id,
        };
        tb.fsm.current_node = site.node;
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(site.node)
    })?;
    let (result, first_node, drop) = match result {
        Ok(node) => (
            0,
            node,
            proto::Tbdrops {
                base_drop: vec![proto::Tbdrop {
                    r#type: site
                        .as_ref()
                        .map(|site| site.reward_type)
                        .unwrap_or_default(),
                    id: site.as_ref().map(|site| site.resource).unwrap_or_default(),
                    number: site
                        .as_ref()
                        .map(|site| site.reward as i32)
                        .unwrap_or_default(),
                }],
                benefit_drop: Vec::new(),
                display: proto::Tbdisplay::default(),
            },
        ),
        Err(_) => (INVALID, EMPTY_NODE, empty_drops()),
    };
    Some(proto::Sc29063 {
        result,
        first_node,
        drop,
    })
}

pub fn map_event(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29064,
) -> Option<proto::Sc29065> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        let site = tb.fsm.cache[0].cache_site.first_mut().ok_or(())?;
        if tb.fsm.system_no != SYSTEM_MAP
            || tb.fsm.current_node != EMPTY_NODE
            || !site.events.contains(&request.event)
            || request.event == 0
        {
            return Err(());
        }
        if site.state.key != 0 {
            return Err(());
        }
        let (event, node) = MAP_EVENTS
            .get(request.id.saturating_sub(1) as usize)
            .and_then(|events| events.iter().find(|(id, _)| *id == request.event))
            .copied()
            .ok_or(())?;
        let action = if request.id == 1 { 3 } else { 303 };
        let cost = tb
            .res
            .resource
            .iter_mut()
            .find(|v| v.key == action)
            .ok_or(())?;
        if cost.value == 0 {
            return Err(());
        }
        cost.value -= 1;
        site.events.retain(|id| *id != request.event);
        site.state = proto::Kvdata {
            key: 1,
            value: request.event,
        };
        if let Some(count) = tb.site.event_counter.iter_mut().find(|v| v.key == event) {
            count.value += 1;
        } else {
            tb.site.event_counter.push(proto::Kvdata {
                key: event,
                value: 1,
            });
        }
        tb.fsm.current_node = node;
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(node)
    })?;
    let (result, first_node) = match result {
        Ok(node) => (0, node),
        Err(_) => (INVALID, 0),
    };
    Some(proto::Sc29065 {
        result,
        first_node,
        drop: empty_drops(),
    })
}

pub fn shopping(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29066,
) -> Option<proto::Sc29067> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        if tb.fsm.system_no != SYSTEM_MAP
            || tb.fsm.current_node != EMPTY_NODE
            || request.num == 0
            || request.num > 99
        {
            return Err(());
        }
        let site = tb.fsm.cache[0].cache_site.first_mut().ok_or(())?;
        if !site.shops.contains(&request.shop) {
            return Err(());
        }
        let (money_id, cost, reward_type, reward_id, reward_number) =
            shop_config(request.id, request.shop).ok_or(())?;
        let total_cost = cost.checked_mul(request.num).ok_or(())?;
        let resource = tb
            .res
            .resource
            .iter_mut()
            .find(|v| v.key == money_id)
            .ok_or(())?;
        if resource.value < total_cost {
            return Err(());
        }
        resource.value -= total_cost;
        let buy = site.buys.iter_mut().find(|v| v.key == request.shop);
        if let Some(buy) = buy {
            if buy.value.saturating_add(request.num) > 1 {
                return Err(());
            }
            buy.value += request.num;
        } else {
            if request.num > 1 {
                return Err(());
            }
            site.buys.push(proto::Kvdata {
                key: request.shop,
                value: request.num,
            });
        }
        site.state = proto::Kvdata {
            key: 4,
            value: request.shop,
        };
        if reward_type == 1 {
            for _ in 0..request.num {
                tb.benefit.actives.push(proto::Tbbf {
                    id: reward_id,
                    round: tb.round.round,
                    is_pending: 1,
                });
            }
        } else if let Some(attr) = tb.res.attrs.iter_mut().find(|v| v.key == reward_id) {
            attr.value = attr
                .value
                .saturating_add(reward_number.saturating_mul(request.num));
        } else {
            tb.res.attrs.push(proto::Kvdata {
                key: reward_id,
                value: reward_number.saturating_mul(request.num),
            });
        }
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(())
    })?;
    let success = result.is_ok();
    let drop = result
        .map(|_| {
            let (_, _, reward_type, reward_id, reward_number) =
                shop_config(request.id, request.shop).unwrap_or_default();
            proto::Tbdrops {
                base_drop: vec![proto::Tbdrop {
                    r#type: if reward_type == 1 { 4 } else { 1 },
                    id: reward_id,
                    number: reward_number.saturating_mul(request.num) as i32,
                }],
                ..empty_drops()
            }
        })
        .unwrap_or_else(|_| empty_drops());
    Some(proto::Sc29067 {
        result: if success { 0 } else { INVALID },
        drop,
    })
}

fn shop_config(character: u32, id: u32) -> Option<(u32, u32, u32, u32, u32)> {
    const GOODS: [(u32, u32, u32, u32, u32); 8] = [
        (1, 1, 15, 1, 2022),
        (1, 2, 15, 1, 2023),
        (1, 3, 15, 1, 2024),
        (1, 4, 15, 1, 2025),
        (2, 3001, 15, 2, 301),
        (2, 3002, 15, 2, 302),
        (2, 3003, 15, 2, 303),
        (2, 3004, 15, 2, 304),
    ];
    GOODS
        .iter()
        .find(|(char_id, shop, _, _, _)| *char_id == character && *shop == id)
        .map(|(_, _, cost, reward_type, reward_id)| {
            let number = if *reward_type == 1 { 1 } else { 10 };
            let money_id = if character == 1 { 1 } else { 301 };
            (money_id, *cost, *reward_type, *reward_id, number)
        })
}

pub fn map_ship(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29068,
) -> Option<proto::Sc29069> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        if tb.fsm.system_no != SYSTEM_MAP || tb.fsm.current_node != EMPTY_NODE {
            return Err(());
        }
        let ship = site_ship_config(request.character).ok_or(())?;
        let site = tb.fsm.cache[0].cache_site.first_mut().ok_or(())?;
        if !tb.site.characters.contains(&request.character)
            || site.character_this_round.contains(&request.character)
            || site.state.key != 0
        {
            return Err(());
        }
        let resource = tb.res.resource.iter_mut().find(|v| v.key == 3).ok_or(())?;
        if resource.value < 1 {
            return Err(());
        }
        resource.value -= 1;
        site.character_this_round.push(request.character);
        site.state = proto::Kvdata {
            key: 3,
            value: request.character,
        };
        tb.fsm.current_node = ship.0;
        if ship.1 != 0 {
            if let Some(index) = tb
                .site
                .characters
                .iter()
                .position(|id| *id == request.character)
            {
                tb.site.characters[index] = ship.1;
            }
            site.character_this_round.push(ship.1);
        }
        let node = tb.fsm.current_node;
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(node)
    })?;
    let (result, first_node) = match result {
        Ok(node) => (0, node),
        Err(_) => (INVALID, 0),
    };
    Some(proto::Sc29069 {
        result,
        first_node,
        drop: empty_drops(),
    })
}

fn site_ship_config(id: u32) -> Option<(u32, u32)> {
    const SHIPS: [(u32, u32, u32); 8] = [
        (1, 50001, 2),
        (2, 51001, 3),
        (3, 52001, 4),
        (5, 50101, 6),
        (6, 51101, 7),
        (7, 52101, 8),
        (9, 50201, 10),
        (10, 51201, 11),
    ];
    SHIPS
        .iter()
        .find(|(ship, _, _)| *ship == id)
        .map(|(_, node, next)| (*node, *next))
}

pub fn upgrade_normal(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29070,
) -> Option<proto::Sc29071> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        if tb.fsm.system_no != SYSTEM_MAP || tb.fsm.current_node != EMPTY_NODE {
            return Err(());
        }
        let current = configured_normal_site(ctx.gamedata, request.work_id)
            .filter(|site| site.character == request.id)
            .ok_or(())?;
        let level = (current.id - 1) % 3;
        if level == 2 {
            return Err(());
        }
        let next = current.id + 1;
        let work = tb
            .site
            .works
            .iter_mut()
            .find(|id| **id == current.id)
            .ok_or(())?;
        *work = next;
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29071 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

fn initial_shop_inventory(character: u32) -> Vec<u32> {
    shop_options(character).to_vec()
}

fn shop_options(character: u32) -> &'static [u32] {
    match character {
        1 => &[1, 2, 3, 4],
        2 => &[3001, 3002, 3003, 3004],
        _ => &[],
    }
}

fn choose_shop_inventory(character: u32, mut random_below: impl FnMut(u32) -> u32) -> Vec<u32> {
    let mut candidates = shop_options(character).to_vec();
    let mut selected = Vec::new();
    while selected.len() < 2 && !candidates.is_empty() {
        let index = random_below(candidates.len() as u32) as usize;
        selected.push(candidates.remove(index.min(candidates.len() - 1)));
    }
    selected
}

fn refreshed_shop_inventory(character: u32) -> Vec<u32> {
    let mut bytes = [0_u8; 4];
    let mut failed = false;
    let selected = choose_shop_inventory(character, |upper| {
        if failed {
            return 0;
        }
        let threshold = upper.wrapping_neg() % upper;
        loop {
            if getrandom::fill(&mut bytes).is_err() {
                failed = true;
                return 0;
            }
            let value = u32::from_le_bytes(bytes);
            if value >= threshold {
                return value % upper;
            }
        }
    });
    if failed {
        shop_options(character).iter().take(2).copied().collect()
    } else {
        selected
    }
}

pub fn refresh_shop(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29072,
) -> Option<proto::Sc29073> {
    let mut shops = Vec::new();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        if tb.fsm.system_no != SYSTEM_MAP || tb.fsm.current_node != EMPTY_NODE {
            return Err(());
        }
        let site = tb.fsm.cache[0].cache_site.first_mut().ok_or(())?;
        let ticket_id = (request.id == 2).then_some(SHOP_REFRESH_TICKET_ID);
        let ticket = ticket_id.and_then(|id| {
            tb.res
                .resource
                .iter_mut()
                .find(|resource| resource.key == id)
        });
        if let Some(ticket) = ticket.filter(|ticket| ticket.value > 0) {
            ticket.value -= 1;
        } else {
            let money_id = if request.id == 1 { 1 } else { 301 };
            let money = tb
                .res
                .resource
                .iter_mut()
                .find(|resource| resource.key == money_id)
                .ok_or(())?;
            if money.value < SHOP_REFRESH_PRICE {
                return Err(());
            }
            money.value -= SHOP_REFRESH_PRICE;
        }
        site.refresh_count = site.refresh_count.saturating_add(1);
        site.shops = refreshed_shop_inventory(request.id);
        site.buys.clear();
        site.state = proto::Kvdata { key: 0, value: 0 };
        shops = site.shops.clone();
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29073 {
        result: if result.is_ok() { 0 } else { INVALID },
        shops: if result.is_ok() { shops } else { Vec::new() },
    })
}

pub fn select_mind(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29090,
) -> Option<proto::Sc29091> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        if !matches!(
            tb.fsm.system_no,
            0 | SYSTEM_TALENT | SYSTEM_TOPIC | SYSTEM_MAP | SYSTEM_MIND
        ) || tb.fsm.current_node != EMPTY_NODE
        {
            return Err(());
        }
        tb.fsm.system_no = SYSTEM_MIND;
        if let Some(cache) = tb.fsm.cache.first_mut() {
            cache.cache_mind = vec![proto::Tbfsmcachemind {}];
        }
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29091 {
        result: if result.is_ok() { 0 } else { INVALID },
        first_node: EMPTY_NODE,
        drop: empty_drops(),
    })
}

pub fn refresh(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29092,
) -> Option<proto::Sc29093> {
    let mut response_tb = proto::Tbinfo::default();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if request.id != 1 && request.id != 2
            || request.difficulty > 1
            || request.id == 1 && request.difficulty == 1
        {
            return Err(());
        }
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        if request.difficulty == 1 && character.finished_endings.is_empty() {
            return Err(());
        }
        let permanent = proto::Tbpermanent::decode(character.permanent.as_slice())
            .ok()
            .ok_or(())?;
        let mut fresh = crate::educate::new_lifecycle::initial_character(
            request.id,
            request.difficulty,
            permanent.ng_plus_count,
        );
        fresh.permanent = character.permanent.clone();
        fresh.finished_endings = character.finished_endings.clone();
        character.tb = fresh.tb.clone();
        character.map_round = 0;
        character.seen_chats.clear();
        character.extra_drop_round = 0;
        response_tb = proto::Tbinfo::decode(fresh.tb.as_slice()).map_err(|_| ())?;
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29093 {
        result: if result.is_ok() { 0 } else { INVALID },
        tb: response_tb,
    })
}

pub fn give_up_choice(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29101,
) -> Option<proto::Sc29102> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        if tb
            .fsm
            .priority_fsm
            .first()
            .is_none_or(|state| state.system_no != PRIORITY_CHOOSE)
        {
            return Err(());
        }
        tb.fsm.priority_fsm.remove(0);
        let mut drops = empty_drops();
        if let Some((_, resource_id, amount)) = CHOICE_REFUNDS.iter().find(|r| r.0 == request.id) {
            if let Some(resource) = tb.res.resource.iter_mut().find(|r| r.key == *resource_id) {
                resource.value += *amount as u32;
            } else {
                tb.res.resource.push(proto::Kvdata {
                    key: *resource_id,
                    value: *amount as u32,
                });
            }
            drops.base_drop.push(proto::Tbdrop {
                r#type: 2,
                id: *resource_id,
                number: *amount,
            });
        }
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(drops)
    })?;
    Some(proto::Sc29102 {
        result: if result.is_ok() { 0 } else { INVALID },
        drop: result.unwrap_or_else(|_| empty_drops()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        login::Region,
        network::router::{Commander, Ctx, FixedClock},
        player::{commander_lookup::AuthenticatedProfile, state::PlayerState},
    };
    use prost::Message;
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!(
                "new-educate-packets-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn upgraded_map_sites_can_be_used_and_persisted() {
        let temp = TempDir::new();
        let path = temp.0.join("state.json");
        fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
        let profile = AuthenticatedProfile {
            account_id: 77,
            commander_id: 77,
            level: 1,
        };
        let player = PlayerState::load(&path, Region::Jp, profile, &Default::default()).unwrap();
        let clock = FixedClock(100);
        let ctx = Ctx {
            player_state: Some(&player),
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let commander = Commander(77);
        for id in 1..=2 {
            crate::educate::new_lifecycle::request(&ctx, commander, proto::Cs29001 { id }).unwrap();
            get_map(&ctx, commander, proto::Cs29060 { id }).unwrap();
            player
                .write(Some(77), |doc| {
                    let character = doc
                        .new_educate
                        .as_mut()
                        .unwrap()
                        .characters
                        .get_mut(&id)
                        .unwrap();
                    let mut tb = decode_tb(character).unwrap();
                    tb.round.round = 11;
                    let action = if id == 1 { 3 } else { 303 };
                    tb.res
                        .resource
                        .iter_mut()
                        .find(|r| r.key == action)
                        .unwrap()
                        .value = 1;
                    character.tb = tb.encode_to_vec();
                    Ok::<_, ()>(())
                })
                .unwrap()
                .ok()
                .unwrap();
            let first = if id == 1 { 1 } else { 7 };
            for work_id in first..first + 2 {
                assert_eq!(
                    upgrade_normal(&ctx, commander, proto::Cs29070 { id, work_id })
                        .unwrap()
                        .result,
                    0
                );
            }
            let response = map_normal(
                &ctx,
                commander,
                proto::Cs29062 {
                    id,
                    work_id: first + 2,
                },
            )
            .unwrap();
            assert_eq!(response.result, 0);
            assert_eq!(response.first_node, normal_site(first + 2).unwrap().node);
            assert_eq!(response.drop.base_drop[0].number, 200);
        }
        drop(player);
        let player = PlayerState::load(&path, Region::Jp, profile, &Default::default()).unwrap();
        player
            .write(Some(77), |doc| {
                for (id, work) in [(1, 3), (2, 9)] {
                    let tb = decode_tb(
                        doc.new_educate
                            .as_ref()
                            .unwrap()
                            .characters
                            .get(&id)
                            .unwrap(),
                    )
                    .unwrap();
                    assert!(tb.site.works.contains(&work));
                    assert_eq!(tb.site.work_counter[0].key, work);
                }
                Ok::<_, ()>(())
            })
            .unwrap()
            .ok()
            .unwrap();
    }

    #[test]
    fn map_events_are_persisted_and_spend_each_characters_action_points() {
        let temp = TempDir::new();
        let path = temp.0.join("state.json");
        fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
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
        for id in 1..=2 {
            assert_eq!(
                crate::educate::new_lifecycle::request(&ctx, commander, proto::Cs29001 { id })
                    .unwrap()
                    .result,
                0
            );
            assert!(
                player
                    .write(Some(77), |doc| {
                        let character = doc
                            .new_educate
                            .as_mut()
                            .unwrap()
                            .characters
                            .get_mut(&id)
                            .unwrap();
                        let mut tb = decode_tb(character).unwrap();
                        tb.round.round = 3;
                        let action = if id == 1 { 3 } else { 303 };
                        tb.res
                            .resource
                            .iter_mut()
                            .find(|v| v.key == action)
                            .unwrap()
                            .value = 2;
                        character.tb = tb.encode_to_vec();
                        Ok::<_, ()>(())
                    })
                    .unwrap()
                    .is_ok()
            );
            let map = get_map(&ctx, commander, proto::Cs29060 { id })
                .unwrap()
                .fsm_site
                .unwrap();
            assert_eq!(map.events.len(), 3);
            assert_eq!(
                get_map(&ctx, commander, proto::Cs29060 { id })
                    .unwrap()
                    .fsm_site
                    .unwrap()
                    .events,
                map.events
            );
            let event = map.events[0];
            let response = map_event(&ctx, commander, proto::Cs29064 { id, event }).unwrap();
            assert_eq!(response.result, 0);
            assert_eq!(
                response.first_node,
                MAP_EVENTS[(id - 1) as usize]
                    .iter()
                    .find(|v| v.0 == event)
                    .unwrap()
                    .1
            );
            assert!(
                player
                    .write(Some(77), |doc| {
                        let character = doc
                            .new_educate
                            .as_ref()
                            .unwrap()
                            .characters
                            .get(&id)
                            .unwrap();
                        let tb = decode_tb(character).unwrap();
                        let action = if id == 1 { 3 } else { 303 };
                        assert_eq!(
                            tb.res
                                .resource
                                .iter()
                                .find(|v| v.key == action)
                                .unwrap()
                                .value,
                            1
                        );
                        assert_eq!(tb.site.event_counter[0].key, event);
                        assert_eq!(tb.site.event_counter[0].value, 1);
                        assert!(!tb.fsm.cache[0].cache_site[0].events.contains(&event));
                        Ok::<_, ()>(())
                    })
                    .unwrap()
                    .is_ok()
            );
        }
    }

    #[test]
    fn shop_mind_refresh_and_give_up_follow_client_flow() {
        let temp = TempDir::new();
        let path = temp.0.join("state.json");
        fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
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
            crate::educate::new_lifecycle::request(&ctx, commander, proto::Cs29001 { id: 2 })
                .unwrap()
                .result,
            0
        );
        let map = get_map(&ctx, commander, proto::Cs29060 { id: 2 }).unwrap();
        assert_eq!(map.result, 0);
        assert_eq!(map.fsm_site.unwrap().shops, initial_shop_inventory(2));
        let refreshed = refresh_shop(&ctx, commander, proto::Cs29072 { id: 2 }).unwrap();
        assert_eq!(refreshed.result, 0);
        assert_eq!(refreshed.shops.len(), 2);
        assert!(
            refreshed
                .shops
                .iter()
                .all(|shop| (3001..=3004).contains(shop))
        );
        let mind = select_mind(&ctx, commander, proto::Cs29090 { id: 2 }).unwrap();
        assert_eq!(mind.result, 0);
        assert_eq!(mind.first_node, EMPTY_NODE);
        let refresh = refresh(
            &ctx,
            commander,
            proto::Cs29092 {
                id: 2,
                difficulty: 0,
            },
        )
        .unwrap();
        assert_eq!(refresh.result, 0);
        assert_eq!(refresh.tb.difficulty, 0);
        player.write(Some(77), |doc| {
            let character = doc
                .new_educate
                .as_mut()
                .unwrap()
                .characters
                .get_mut(&2)
                .unwrap();
            let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
            tb.fsm.priority_fsm.push(proto::Tbfsm {
                system_no: PRIORITY_CHOOSE,
                ..proto::Tbfsm::default()
            });
            character.tb = tb.encode_to_vec();
            Ok::<_, ()>(())
        });
        assert_eq!(
            give_up_choice(&ctx, commander, proto::Cs29101 { id: 2 })
                .unwrap()
                .result,
            0
        );
    }

    #[test]
    fn give_up_choice_refunds_and_persists_resource() {
        let temp = TempDir::new();
        let path = temp.0.join("state.json");
        fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
        let profile = AuthenticatedProfile {
            account_id: 77,
            commander_id: 77,
            level: 1,
        };
        let player = PlayerState::load(&path, Region::Jp, profile, &Default::default()).unwrap();
        let clock = FixedClock(100);
        let ctx = Ctx {
            player_state: Some(&player),
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let commander = Commander(77);
        let before =
            crate::educate::new_lifecycle::request(&ctx, commander, proto::Cs29001 { id: 2 })
                .unwrap()
                .tb;
        let value = before
            .res
            .resource
            .iter()
            .find(|r| r.key == 301)
            .map_or(0, |r| r.value);
        let choices =
            crate::educate::new_choices::request_choices(&ctx, commander, proto::Cs29107 { id: 2 })
                .unwrap();
        assert_eq!(choices.result, 0);
        let response = give_up_choice(&ctx, commander, proto::Cs29101 { id: 2 }).unwrap();
        assert_eq!(response.result, 0);
        assert_eq!(
            response.drop.base_drop,
            vec![proto::Tbdrop {
                r#type: 2,
                id: 301,
                number: 100
            }]
        );
        assert_ne!(
            give_up_choice(&ctx, commander, proto::Cs29101 { id: 2 })
                .unwrap()
                .result,
            0
        );
        drop(player);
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
            clock: &clock,
        };
        let after =
            crate::educate::new_lifecycle::request(&ctx, commander, proto::Cs29001 { id: 2 })
                .unwrap()
                .tb;
        assert_eq!(
            after
                .res
                .resource
                .iter()
                .find(|r| r.key == 301)
                .unwrap()
                .value,
            value + 100
        );
        assert!(after.fsm.priority_fsm.is_empty());
    }

    #[test]
    fn shop_stock_selection_is_injectable_and_without_replacement() {
        let mut rolls = [0, 0].into_iter();
        assert_eq!(
            choose_shop_inventory(1, |_| rolls.next().unwrap()),
            vec![1, 2]
        );
    }
}
