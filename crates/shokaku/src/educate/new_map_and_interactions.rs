use super::{
    new_lifecycle::NewEducateCharacter,
    new_rules::{Reward, triggered},
};
use crate::{player::gamedata::GameData, proto};
use prost::Message;
use serde_json::Value;

const INVALID: u32 = 1;
const SYSTEM_MAP: u32 = 4;
const SYSTEM_PLAN: u32 = 5;
const SYSTEM_ASSESS: u32 = 6;
const SYSTEM_TOPIC: u32 = 3;
const SYSTEM_TALENT: u32 = 2;
const SYSTEM_MIND: u32 = 9;
const SYSTEM_CHOOSE: u32 = 10;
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

fn number(row: &Value, key: &str) -> Option<u32> {
    row.get(key)?.as_u64()?.try_into().ok()
}

fn element(row: &Value, index: usize) -> Option<&Value> {
    row.get(index).or_else(|| row.get((index + 1).to_string()))
}

fn read_drop(row: &Value) -> Option<proto::Tbdrop> {
    read_drop_with(row, |amount| amount.as_i64()?.try_into().ok())
}

fn read_drop_with(
    row: &Value,
    read_amount: impl FnOnce(&Value) -> Option<i32>,
) -> Option<proto::Tbdrop> {
    Some(proto::Tbdrop {
        r#type: element(row, 0)?.as_u64()?.try_into().ok()?,
        id: element(row, 1)?.as_u64()?.try_into().ok()?,
        number: read_amount(element(row, 2)?)?,
    })
}

fn roll_drop_amount(amount: &Value) -> Option<i32> {
    if let Some(amount) = amount.as_i64() {
        return amount.try_into().ok();
    }
    let min = i32::try_from(element(amount, 0)?.as_i64()?).ok()?;
    let max = i32::try_from(element(amount, 1)?.as_i64()?).ok()?;
    if min == max {
        return Some(min);
    }
    let width = u32::try_from(i64::from(max) - i64::from(min) + 1).ok()?;
    (width > 0).then(|| (i64::from(min) + i64::from(random_below(width))) as i32)
}

fn configured_cost(row: &Value, key: &str) -> Option<(u32, u32)> {
    let cost = row.get(key)?;
    if element(cost, 0)?.as_u64()? != 2 {
        return None;
    }
    Some((
        element(cost, 1)?.as_u64()?.try_into().ok()?,
        element(cost, 2)?.as_u64()?.try_into().ok()?,
    ))
}

fn pay(resources: &mut [proto::Kvdata], id: u32, amount: u32) -> Result<(), ()> {
    if amount == 0 {
        return Ok(());
    }
    let stock = resources
        .iter_mut()
        .find(|entry| entry.key == id)
        .ok_or(())?;
    stock.value = stock.value.checked_sub(amount).ok_or(())?;
    Ok(())
}

fn add_amount(entries: &mut Vec<proto::Kvdata>, id: u32, amount: i32, min: u32, max: u32) {
    let current = entries
        .iter()
        .find(|entry| entry.key == id)
        .map_or(0, |entry| entry.value);
    let value = current.saturating_add_signed(amount).clamp(min, max);
    if let Some(entry) = entries.iter_mut().find(|entry| entry.key == id) {
        entry.value = value;
    } else {
        entries.push(proto::Kvdata { key: id, value });
    }
}

pub(super) fn add_resource(tb: &mut proto::Tbinfo, data: Option<&GameData>, id: u32, amount: i32) {
    let limits = data.and_then(|data| data.child2_resource.get(&id));
    let min = limits.and_then(|row| number(row, "min_value")).unwrap_or(0);
    let max = limits
        .and_then(|row| number(row, "max_value"))
        .unwrap_or(match id {
            2 | 302 => 100,
            3 | 305 => 3,
            303 => 99,
            _ => u32::MAX,
        });
    add_amount(&mut tb.res.resource, id, amount, min, max.max(min));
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

fn configured_normal_site(data: Option<&GameData>, id: u32) -> Option<NormalSite> {
    let Some(row) = data.and_then(|data| data.child2_site_normal(id)) else {
        return normal_site(id);
    };
    let (cost_resource, cost) = configured_cost(row, "cost")?;
    let reward = element(row.get("drop_display")?, 0)?;
    Some(NormalSite {
        id,
        character: number(row, "character")?,
        node: number(row, "node_id")?,
        cost_resource,
        cost,
        reward_type: element(reward, 0)?.as_u64()?.try_into().ok()?,
        resource: element(reward, 1)?.as_u64()?.try_into().ok()?,
        reward: element(reward, 2)?.as_u64()?.try_into().ok()?,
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
        let finished = !super::new_lifecycle::has_assessment(ctx.gamedata, &tb);
        tb.fsm.system_no = SYSTEM_ASSESS;
        tb.fsm.current_node = EMPTY_NODE;
        if let Some(cache) = tb.fsm.cache.first_mut() {
            cache.cache_eval = vec![proto::Tbfsmcacheeval {
                is_finished: u32::from(finished),
            }];
        }
        let bonus = if finished {
            Vec::new()
        } else {
            triggered(ctx.gamedata, &tb, 16)
        };
        let drop = give_rewards(&mut tb, ctx.gamedata, Vec::new(), bonus);
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(drop)
    })?;
    Some(proto::Sc29051 {
        result: if result.is_ok() { 0 } else { INVALID },
        drop: result.unwrap_or_else(|_| empty_drops()),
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

fn displayed_sites(data: &GameData, character: u32, kind: u32) -> impl Iterator<Item = u32> + '_ {
    data.child2_site_display.values().filter_map(move |row| {
        (number(row, "character") == Some(character) && number(row, "type") == Some(kind))
            .then(|| number(row, "param"))
            .flatten()
    })
}

pub(super) fn random_below(upper: u32) -> u32 {
    let mut bytes = [0; 4];
    if getrandom::fill(&mut bytes).is_err() {
        return 0;
    }
    u32::from_le_bytes(bytes) % upper
}

fn unlocked(data: Option<&GameData>, id: u32, round: u32, name: &str, default: u32) -> bool {
    let minimum = data
        .and_then(|data| data.child2_data.get(&id))
        .and_then(|row| row.get("unlock"))
        .and_then(Value::as_array)
        .and_then(|items| {
            items.iter().find_map(|item| {
                (element(item, 0)?.as_str()? == name).then_some(element(item, 1)?.as_u64()?)
            })
        })
        .unwrap_or(u64::from(default));
    u64::from(round) >= minimum
}

fn take_random(mut candidates: Vec<u32>, count: usize) -> Vec<u32> {
    let mut selected = Vec::new();
    while !candidates.is_empty() && selected.len() < count {
        let index = random_below(candidates.len() as u32) as usize;
        selected.push(candidates.swap_remove(index));
    }
    selected.sort_unstable();
    selected
}

fn round_events(data: Option<&GameData>, tb: &proto::Tbinfo) -> Vec<u32> {
    if let Some(data) = data.filter(|data| !data.child2_site_display.is_empty()) {
        let mut candidates: Vec<_> = data
            .child2_site_display
            .values()
            .filter_map(|row| {
                let id = number(row, "param")?;
                let event = data.child2_site_event_group.get(&id)?;
                (number(row, "character") == Some(tb.id)
                    && number(row, "type") == Some(5)
                    && event
                        .get("condition")
                        .is_some_and(|condition| super::new_rules::matches(data, tb, condition)))
                .then_some((
                    id,
                    row.get("position")?,
                    number(event, "weight").unwrap_or(1).max(1),
                ))
            })
            .collect();
        let mut selected = Vec::new();
        while !candidates.is_empty() && selected.len() < 3 {
            let mut roll = random_below(candidates.iter().map(|(_, _, weight)| weight).sum());
            let index = candidates
                .iter()
                .position(|(_, _, weight)| {
                    if roll < *weight {
                        true
                    } else {
                        roll -= weight;
                        false
                    }
                })
                .expect("positive event weights");
            let (id, position, _) = candidates.swap_remove(index);
            selected.push(id);
            candidates.retain(|(other, at, _)| *other != id && *at != position);
        }
        selected.sort_unstable();
        return selected;
    }
    map_events(tb.id, random_below)
}

fn roll_ship_visits(
    data: Option<&GameData>,
    character: u32,
    round: u32,
    levels: &std::collections::BTreeMap<u32, u32>,
) -> Vec<u32> {
    if !unlocked(
        data,
        character,
        round,
        "char_event",
        if character == 1 { 10 } else { 6 },
    ) {
        return Vec::new();
    }
    let Some(data) = data.filter(|data| !data.child2_site_display.is_empty()) else {
        return Vec::new();
    };
    let mut blue = Vec::new();
    let mut red = Vec::new();
    for display in data
        .child2_site_display
        .values()
        .filter(|row| number(row, "character") == Some(character) && number(row, "type") == Some(1))
    {
        let Some(id) = number(display, "param") else {
            continue;
        };
        let Some(row) = data.child2_site_character.get(&id) else {
            continue;
        };
        let Some(group) = number(row, "group") else {
            continue;
        };
        let current = levels
            .get(&group)
            .map_or_else(|| number(row, "level") == Some(0), |&level| id == level);
        if !current || !number(row, "node_id").is_some_and(|node| node != 0) {
            continue;
        }
        match display.get("bg").and_then(Value::as_str) {
            Some("blue") => blue.push(id),
            Some("red") => red.push(id),
            _ => (),
        }
    }
    [blue, red]
        .into_iter()
        .filter_map(|ids| (!ids.is_empty()).then(|| ids[random_below(ids.len() as u32) as usize]))
        .collect()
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
            0 | 1 | SYSTEM_TALENT | SYSTEM_TOPIC | SYSTEM_MAP | SYSTEM_MIND | SYSTEM_CHOOSE
        ) || tb.fsm.current_node != EMPTY_NODE
        {
            return Err(());
        }
        repair_closed_map(&mut tb);
        let existing = if character.map_round == tb.round.round {
            tb.fsm.cache[0].cache_site.first().cloned()
        } else {
            None
        };
        let roll = existing.is_none();
        let site = existing.unwrap_or_else(|| proto::Tbfsmcachesite {
            events: if tb.round.in_temp == 0
                && unlocked(ctx.gamedata, tb.id, tb.round.round, "rand_event", 3)
            {
                round_events(ctx.gamedata, &tb)
            } else {
                Vec::new()
            },
            shops: if ctx.gamedata.is_none()
                || unlocked(ctx.gamedata, tb.id, tb.round.round, "shop", 8)
            {
                map_shop_inventory(ctx.gamedata, request.id, false)
            } else {
                Vec::new()
            },
            buys: Vec::new(),
            state: proto::Kvdata { key: 0, value: 0 },
            character_this_round: Vec::new(),
            refresh_count: 0,
        });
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
        if let Some(data) = ctx.gamedata {
            for id in &tb.site.characters {
                if let Some(group) = data
                    .child2_site_character
                    .get(id)
                    .and_then(|row| number(row, "group"))
                {
                    character.map_ship_levels.entry(group).or_insert(*id);
                }
            }
        }
        if roll && ctx.gamedata.is_some() {
            tb.site.characters = if tb.round.in_temp != 0 {
                Vec::new()
            } else {
                roll_ship_visits(
                    ctx.gamedata,
                    request.id,
                    tb.round.round,
                    &character.map_ship_levels,
                )
            };
        }
        let characters = tb.site.characters.clone();
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>((site, characters))
    })?;
    match result {
        Ok((fsm_site, characters)) => Some(proto::Sc29061 {
            result: 0,
            fsm_site: Some(fsm_site),
            characters,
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

pub(super) fn repair_closed_map(tb: &mut proto::Tbinfo) -> bool {
    if tb.fsm.system_no == SYSTEM_MAP && tb.fsm.current_node != EMPTY_NODE {
        return false;
    }
    let Some(site) = tb
        .fsm
        .cache
        .first_mut()
        .and_then(|cache| cache.cache_site.first_mut())
    else {
        return false;
    };
    if site.state == proto::Kvdata::default() {
        return false;
    }
    site.state = proto::Kvdata::default();
    true
}

fn resume_cached_map(tb: &mut proto::Tbinfo, map_round: u32) -> Result<(), ()> {
    if tb.fsm.current_node != EMPTY_NODE
        || tb.fsm.cache[0].cache_site.is_empty()
        || !tb.fsm.priority_fsm.is_empty()
        || !tb.fsm.tarot_selects.is_empty()
    {
        return Err(());
    }
    if map_round == tb.round.round
        && (matches!(tb.fsm.system_no, SYSTEM_CHOOSE | SYSTEM_MIND)
            || tb.fsm.system_no == SYSTEM_TOPIC
                && tb.fsm.cache[0]
                    .cache_chat
                    .first()
                    .is_some_and(|chat| chat.finished != 0))
    {
        tb.fsm.system_no = SYSTEM_MAP;
    }
    if tb.fsm.system_no != SYSTEM_MAP {
        return Err(());
    }
    repair_closed_map(tb);
    Ok(())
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
        resume_cached_map(&mut tb, character.map_round)?;
        if tb.id != site.character || !tb.site.works.contains(&site.id) {
            return Err(());
        }
        pay(&mut tb.res.resource, site.cost_resource, site.cost)?;
        let map_site = tb.fsm.cache[0].cache_site.first_mut().ok_or(())?;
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
        let drop = start_map_rewards(
            &mut tb,
            character,
            ctx.gamedata,
            vec![(site.reward_type, site.resource, site.reward as i32)],
        );
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>((site.node, drop))
    })?;
    let (result, first_node, drop) = match result {
        Ok((node, drop)) => (0, node, drop),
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
        resume_cached_map(&mut tb, character.map_round)?;
        let site = tb.fsm.cache[0].cache_site.first_mut().ok_or(())?;
        if !site.events.contains(&request.event) || request.event == 0 {
            return Err(());
        }
        let (node, action, amount) =
            event_site(ctx.gamedata, request.id, request.event).ok_or(())?;
        pay(&mut tb.res.resource, action, amount)?;
        site.events.retain(|id| *id != request.event);
        site.state = proto::Kvdata {
            key: 1,
            value: request.event,
        };
        add_amount(&mut tb.site.event_counter, request.event, 1, 0, u32::MAX);
        tb.fsm.current_node = node;
        let drop = start_map_rewards(&mut tb, character, ctx.gamedata, Vec::new());
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>((node, drop))
    })?;
    let (result, first_node, drop) = match result {
        Ok((node, drop)) => (0, node, drop),
        Err(_) => (INVALID, 0, empty_drops()),
    };
    Some(proto::Sc29065 {
        result,
        first_node,
        drop,
    })
}

fn event_site(data: Option<&GameData>, character: u32, id: u32) -> Option<(u32, u32, u32)> {
    if let Some(data) = data.filter(|data| !data.child2_site_display.is_empty()) {
        if !displayed_sites(data, character, 5).any(|candidate| candidate == id) {
            return None;
        }
        let row = data.child2_site_event_group.get(&id)?;
        let (cost_id, cost) = configured_cost(row, "event_cost")?;
        return Some((number(row, "node_id")?, cost_id, cost));
    }
    let node = MAP_EVENTS
        .get(character.checked_sub(1)? as usize)?
        .iter()
        .find(|(event, _)| *event == id)?
        .1;
    Some((node, if character == 1 { 3 } else { 303 }, 1))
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
        resume_cached_map(&mut tb, character.map_round)?;
        if request.num == 0 || request.num > 99 {
            return Err(());
        }
        let data = ctx.gamedata;
        let good = shop_good(data, request.id, request.shop).ok_or(())?;
        let site = tb.fsm.cache[0].cache_site.first().ok_or(())?;
        if !site.shops.contains(&request.shop) {
            return Err(());
        }
        let bought = site
            .buys
            .iter()
            .find(|v| v.key == request.shop)
            .map_or(0, |v| v.value);
        if good.limit >= 0 && i64::from(bought) + i64::from(request.num) > good.limit {
            return Err(());
        }
        let money_id = if request.id == 1 { 1 } else { 301 };
        let cost = shop_price(&tb, data, money_id, good.price)
            .checked_mul(request.num)
            .ok_or(())?;
        pay(&mut tb.res.resource, money_id, cost)?;
        let site = tb.fsm.cache[0].cache_site.first_mut().ok_or(())?;
        add_amount(
            &mut site.buys,
            request.shop,
            request.num as i32,
            0,
            u32::MAX,
        );
        let mut drops = empty_drops();
        let amount = good.amount.saturating_mul(request.num as i32);
        match good.kind {
            1 => {
                let effects = grant_shop_buff(&mut tb, data, good.id);
                drops.benefit_drop.extend(effects);
                drops.base_drop.push(proto::Tbdrop {
                    r#type: 4,
                    id: good.id,
                    number: amount,
                });
            }
            2 | 3 => {
                let kind = good.kind - 1;
                grant_amount(&mut tb, data, kind, good.id, amount);
                drops.base_drop.push(proto::Tbdrop {
                    r#type: kind,
                    id: good.id,
                    number: amount,
                });
            }
            4 => {
                for pool in good.pools {
                    for _ in 0..amount {
                        tb.fsm.priority_fsm.insert(
                            0,
                            proto::Tbfsm {
                                system_no: PRIORITY_CHOOSE,
                                current_node: pool,
                                cache: vec![proto::Tbfsmcache {
                                    cache_nin1: vec![proto::Tbfsmcachenin1 {
                                        is_from_shop: 1,
                                        ..Default::default()
                                    }],
                                    ..Default::default()
                                }],
                                ..Default::default()
                            },
                        );
                    }
                    drops.base_drop.push(proto::Tbdrop {
                        r#type: 5,
                        id: pool,
                        number: amount,
                    });
                }
            }
            5 => {
                for _ in 0..amount {
                    tb.fsm.priority_fsm.insert(
                        0,
                        proto::Tbfsm {
                            system_no: 101,
                            cache: vec![proto::Tbfsmcache {
                                cache_affix_up: vec![proto::Tbfsmcacheaffixup {}],
                                ..Default::default()
                            }],
                            ..Default::default()
                        },
                    );
                }
                drops.base_drop.push(proto::Tbdrop {
                    r#type: 6,
                    id: good.id,
                    number: amount,
                });
            }
            _ => return Err(()),
        }
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(drops)
    })?;
    Some(proto::Sc29067 {
        result: if result.is_ok() { 0 } else { INVALID },
        drop: result.unwrap_or_else(|_| empty_drops()),
    })
}

struct ShopGood {
    kind: u32,
    id: u32,
    amount: i32,
    price: u32,
    limit: i64,
    pools: Vec<u32>,
}

fn shop_character(id: u32) -> u32 {
    match id {
        1..3000 => 1,
        3000..4000 => 2,
        _ => 0,
    }
}

fn shop_good(data: Option<&GameData>, character: u32, shop: u32) -> Option<ShopGood> {
    if shop_character(shop) != character {
        return None;
    }
    if let Some(data) = data.filter(|data| !data.child2_shop.is_empty()) {
        let row = data.child2_shop.get(&shop)?;
        let kind = number(row, "goods_type")?;
        return Some(ShopGood {
            kind,
            id: number(row, "goods_id")?,
            amount: row.get("goods_num")?.as_i64()?.try_into().ok()?,
            price: number(row, "resource_num")?,
            limit: row.get("limit_num")?.as_i64()?,
            pools: row
                .get("goods_id_list")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|value| value.as_u64()?.try_into().ok())
                .collect(),
        });
    }
    let (_, price, kind, id, amount) = shop_config(character, shop)?;
    Some(ShopGood {
        kind,
        id,
        amount: amount as i32,
        price,
        limit: 1,
        pools: Vec::new(),
    })
}

fn grant_amount(tb: &mut proto::Tbinfo, data: Option<&GameData>, kind: u32, id: u32, amount: i32) {
    match kind {
        1 => {
            let max = if matches!(id, 201 | 305) {
                300
            } else {
                u32::MAX
            };
            add_amount(&mut tb.res.attrs, id, amount, 0, max);
        }
        2 => add_resource(tb, data, id, amount),
        _ => (),
    }
}

pub(super) fn buff_effects(data: &GameData, id: u32) -> impl Iterator<Item = &Value> {
    data.child2_benefit_list
        .get(&id)
        .and_then(|row| row.get("content"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|value| {
            data.child2_benefit
                .get(&u32::try_from(value.as_u64()?).ok()?)
        })
}

fn grant_shop_buff(tb: &mut proto::Tbinfo, data: Option<&GameData>, id: u32) -> Vec<proto::Tbdrop> {
    let mut granted = Vec::new();
    if let Some(data) = data {
        for effect in buff_effects(data, id)
            .filter(|row| number(row, "trigger") == Some(13))
            .filter_map(|row| row.get("effect")?.as_array())
            .flatten()
        {
            if element(effect, 0).and_then(Value::as_u64) != Some(2) {
                continue;
            }
            if let Some(reward) =
                element(effect, 1).and_then(|row| read_drop_with(row, roll_drop_amount))
            {
                grant_amount(tb, Some(data), reward.r#type, reward.id, reward.number);
                granted.push(reward);
            }
        }
    }
    tb.benefit.actives.retain(|active| active.id != id);
    tb.benefit.actives.push(proto::Tbbf {
        id,
        round: tb.round.round,
        is_pending: u32::from(matches!(tb.fsm.system_no, 5..=7)),
    });
    granted
}

fn shop_price(tb: &proto::Tbinfo, data: Option<&GameData>, money: u32, price: u32) -> u32 {
    let Some(data) = data else {
        return price;
    };
    let personality = tb
        .res
        .attrs
        .iter()
        .find(|v| v.key == 305)
        .map_or(0, |v| v.value);
    let (mut value, mut ratio) = (0i64, 0i64);
    for active in &tb.benefit.actives {
        let duration = data
            .child2_benefit_list
            .get(&active.id)
            .and_then(|row| row.get("during_time"))
            .and_then(Value::as_i64)
            .unwrap_or(-1);
        if duration >= 0 && i64::from(tb.round.round) >= i64::from(active.round) + duration {
            continue;
        }
        for row in buff_effects(data, active.id) {
            let Some(conditions) = row.get("condition").and_then(Value::as_array) else {
                continue;
            };
            if !conditions.is_empty()
                && !(personality >= 155 && matches!(number(row, "id"), Some(38108811 | 38208811)))
            {
                continue;
            }
            for effect in row
                .get("effect")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                if element(effect, 0).and_then(Value::as_u64) != Some(23) {
                    continue;
                }
                let Some(params) = element(effect, 1) else {
                    continue;
                };
                if element(params, 0).and_then(Value::as_u64) != Some(2)
                    || element(params, 1).and_then(Value::as_u64) != Some(u64::from(money))
                {
                    continue;
                }
                let amount = element(params, 3).and_then(Value::as_i64).unwrap_or(0);
                match element(params, 2).and_then(Value::as_u64) {
                    Some(1) => value += amount,
                    Some(2) => ratio += amount,
                    _ => (),
                }
            }
        }
    }
    (i64::from(price) * (10000 + ratio))
        .div_euclid(10000)
        .saturating_add(value)
        .clamp(0, i64::from(u32::MAX)) as u32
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
        resume_cached_map(&mut tb, character.map_round)?;
        let (node, next, cost_id, cost) =
            ship_site(ctx.gamedata, request.id, request.character).ok_or(())?;
        let site = tb.fsm.cache[0].cache_site.first_mut().ok_or(())?;
        if !tb.site.characters.contains(&request.character)
            || site.character_this_round.contains(&request.character)
        {
            return Err(());
        }
        pay(&mut tb.res.resource, cost_id, cost)?;
        site.state = proto::Kvdata {
            key: 3,
            value: request.character,
        };
        tb.fsm.current_node = node;
        let index = tb
            .site
            .characters
            .iter()
            .position(|id| *id == request.character)
            .ok_or(())?;
        tb.site.characters[index] = next;
        site.character_this_round.push(next);
        if let Some(group) = ctx
            .gamedata
            .and_then(|data| data.child2_site_character.get(&next))
            .and_then(|row| number(row, "group"))
        {
            character.map_ship_levels.insert(group, next);
        }
        let drop = start_map_rewards(
            &mut tb,
            character,
            ctx.gamedata,
            ship_drops(ctx.gamedata, request.character),
        );
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>((node, drop))
    })?;
    let (result, first_node, drop) = match result {
        Ok((node, drop)) => (0, node, drop),
        Err(_) => (INVALID, 0, empty_drops()),
    };
    Some(proto::Sc29069 {
        result,
        first_node,
        drop,
    })
}

fn ship_drops(data: Option<&GameData>, id: u32) -> Vec<(u32, u32, i32)> {
    data.and_then(|data| data.child2_site_character.get(&id))
        .and_then(|row| row.get("drop_display"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(read_drop)
        .filter(|drop| drop.number != 0)
        .map(|drop| (drop.r#type, drop.id, drop.number))
        .collect()
}

pub(super) fn give_map_rewards(
    tb: &mut proto::Tbinfo,
    data: Option<&GameData>,
    rewards: Vec<Reward>,
) -> proto::Tbdrops {
    let mut drop = empty_drops();
    for (kind, id, number) in rewards {
        match kind {
            1 | 2 => grant_amount(tb, data, kind, id, number),
            4 if number > 0 => drop.benefit_drop.extend(grant_shop_buff(tb, data, id)),
            4 => tb.benefit.actives.retain(|active| active.id != id),
            7 => tb.round.temp_round = tb.round.temp_round.saturating_add_signed(number),
            _ => continue,
        }
        drop.base_drop.push(proto::Tbdrop {
            r#type: kind,
            id,
            number,
        });
    }
    drop
}

fn start_map_rewards(
    tb: &mut proto::Tbinfo,
    character: &mut NewEducateCharacter,
    data: Option<&GameData>,
    rewards: Vec<Reward>,
) -> proto::Tbdrops {
    let bonus = triggered(data, tb, 6);
    if data.is_some_and(|data| !data.child2_node.is_empty()) {
        character.map_pending = rewards;
        character.map_bonus_pending = bonus;
        empty_drops()
    } else {
        character.map_pending.clear();
        character.map_bonus_pending.clear();
        give_rewards(tb, data, rewards, bonus)
    }
}

pub(super) fn give_rewards(
    tb: &mut proto::Tbinfo,
    data: Option<&GameData>,
    base: Vec<Reward>,
    bonus: Vec<Reward>,
) -> proto::Tbdrops {
    let mut drop = give_map_rewards(tb, data, base);
    let extra = give_map_rewards(tb, data, bonus);
    drop.benefit_drop.extend(extra.base_drop);
    drop.benefit_drop.extend(extra.benefit_drop);
    drop
}

pub(super) fn take_map_rewards(
    tb: &mut proto::Tbinfo,
    character: &mut NewEducateCharacter,
    data: Option<&GameData>,
    next: u32,
) -> proto::Tbdrops {
    if tb.fsm.system_no == SYSTEM_MAP
        && (next == 0
            || data
                .and_then(|data| data.child2_node.get(&tb.fsm.current_node))
                .and_then(|row| number(row, "type"))
                == Some(102))
    {
        give_rewards(
            tb,
            data,
            std::mem::take(&mut character.map_pending),
            std::mem::take(&mut character.map_bonus_pending),
        )
    } else {
        empty_drops()
    }
}

fn ship_site(data: Option<&GameData>, character: u32, id: u32) -> Option<(u32, u32, u32, u32)> {
    if let Some(data) = data.filter(|data| !data.child2_site_display.is_empty()) {
        if !displayed_sites(data, character, 1).any(|candidate| candidate == id) {
            return None;
        }
        let row = data.child2_site_character.get(&id)?;
        let (cost_id, cost) = configured_cost(row, "cost")?;
        let group = number(row, "group")?;
        let level = number(row, "level")?.checked_add(1)?;
        let next = displayed_sites(data, character, 1).find(|candidate| {
            data.child2_site_character
                .get(candidate)
                .is_some_and(|row| {
                    number(row, "group") == Some(group) && number(row, "level") == Some(level)
                })
        })?;
        let node = number(row, "node_id")?;
        return (node != 0).then_some((node, next, cost_id, cost));
    }
    let (node, next) = site_ship_config(id).filter(|_| character == 1)?;
    Some((node, next, 3, 1))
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
        if !tb.fsm.priority_fsm.is_empty()
            || !tb.fsm.tarot_selects.is_empty()
            || character.map_round != tb.round.round
            || tb.fsm.cache[0].cache_site.is_empty()
        {
            return Err(());
        }
        let current = configured_normal_site(ctx.gamedata, request.work_id)
            .filter(|site| site.character == request.id)
            .ok_or(())?;
        let level = (current.id - 1) % 3;
        if level == 2 {
            return Err(());
        }
        let next = if let Some((data, row)) = ctx
            .gamedata
            .and_then(|data| Some((data, data.child2_site_normal(current.id)?)))
        {
            let kind = number(row, "type").ok_or(())?;
            let level = number(row, "site_lv").ok_or(())?;
            if tb.round.round <= if level == 1 { 5 } else { 10 } {
                return Err(());
            }
            data.child2_site_normal
                .iter()
                .find_map(|(&id, row)| {
                    (number(row, "character") == Some(request.id)
                        && number(row, "type") == Some(kind)
                        && number(row, "site_lv") == level.checked_add(1))
                    .then_some(id)
                })
                .ok_or(())?
        } else {
            current.id + 1
        };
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

fn map_shop_inventory(data: Option<&GameData>, character: u32, refresh: bool) -> Vec<u32> {
    if let Some(data) = data.filter(|data| !data.child2_shop.is_empty()) {
        return take_random(
            data.child2_shop
                .iter()
                .filter(|(id, row)| {
                    shop_character(**id) == character
                        && (!refresh || number(row, "is_refresh") == Some(1))
                })
                .map(|(&id, _)| id)
                .collect(),
            6,
        );
    }
    if refresh {
        refreshed_shop_inventory(character)
    } else {
        initial_shop_inventory(character)
    }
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
        resume_cached_map(&mut tb, character.map_round)?;
        let site = tb.fsm.cache[0].cache_site.first_mut().ok_or(())?;
        if site.shops.is_empty() {
            return Err(());
        }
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
            let price = ctx
                .gamedata
                .and_then(|data| data.gameset_number("child2_shop_refresh_price"))
                .unwrap_or(SHOP_REFRESH_PRICE);
            let limit = ctx
                .gamedata
                .and_then(|data| data.gameset_number("child2_shop_refresh_count"))
                .unwrap_or(1);
            if limit > 0 && site.refresh_count >= limit {
                return Err(());
            }
            let money_id = if request.id == 1 { 1 } else { 301 };
            pay(&mut tb.res.resource, money_id, price)?;
            site.refresh_count = site.refresh_count.saturating_add(1);
        }
        site.shops = map_shop_inventory(ctx.gamedata, request.id, true);
        site.buys.clear();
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
            0 | SYSTEM_TALENT | SYSTEM_TOPIC | SYSTEM_MAP | SYSTEM_MIND | SYSTEM_CHOOSE
        ) || tb.fsm.current_node != EMPTY_NODE
            || tb.round.in_temp != 0
            || !tb.fsm.cache[0].cache_mind.is_empty()
            || !tb.fsm.priority_fsm.is_empty()
            || !tb.fsm.tarot_selects.is_empty()
        {
            return Err(());
        }
        let node = if let Some(data) = ctx.gamedata.filter(|data| !data.child2_round.is_empty()) {
            let row = data
                .child2_round
                .values()
                .find(|row| {
                    number(row, "character") == Some(tb.id)
                        && number(row, "round") == Some(tb.round.round)
                        && number(row, "is_hard_mode") == Some(tb.difficulty)
                        && number(row, "round_type") == Some(1)
                })
                .ok_or(())?;
            let personality_id = if tb.id == 1 { 201 } else { 305 };
            let personality = tb
                .res
                .attrs
                .iter()
                .find(|v| v.key == personality_id)
                .map_or(150, |v| v.value);
            let tag = if personality < 150 { "tag1" } else { "tag2" };
            row.get("main_event_chat_node_id")
                .and_then(Value::as_array)
                .and_then(|choices| {
                    choices.iter().find_map(|choice| {
                        (element(choice, 0)?.as_str()? == tag)
                            .then_some(u32::try_from(element(choice, 1)?.as_u64()?).ok()?)
                    })
                })
                .filter(|&node| node != 0)
                .ok_or(())?
        } else {
            EMPTY_NODE
        };
        tb.fsm.system_no = SYSTEM_MIND;
        tb.fsm.current_node = node;
        if let Some(cache) = tb.fsm.cache.first_mut() {
            cache.cache_mind = vec![proto::Tbfsmcachemind {}];
        }
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(node)
    })?;
    Some(proto::Sc29091 {
        result: if result.is_ok() { 0 } else { INVALID },
        first_node: result.unwrap_or(EMPTY_NODE),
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
        character.map_ship_levels.clear();
        character.map_pending.clear();
        character.map_bonus_pending.clear();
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
        let previous = tb.fsm.priority_fsm.remove(0);
        let mut drops = empty_drops();
        let from_shop = previous
            .cache
            .first()
            .and_then(|cache| cache.cache_nin1.first())
            .is_some_and(|choice| choice.is_from_shop != 0);
        let refund = if let Some(row) = ctx
            .gamedata
            .and_then(|data| data.child2_data.get(&request.id))
        {
            let key = if from_shop {
                "shop_disclaim_refund"
            } else {
                "event_disclaim_refund"
            };
            row.get(key)
                .and_then(|refunds| element(refunds, 1))
                .and_then(read_drop)
        } else {
            CHOICE_REFUNDS
                .iter()
                .find(|r| r.0 == request.id)
                .map(|&(_, id, number)| proto::Tbdrop {
                    r#type: 2,
                    id,
                    number,
                })
        };
        if let Some(refund) = refund {
            grant_amount(
                &mut tb,
                ctx.gamedata,
                refund.r#type,
                refund.id,
                refund.number,
            );
            drops.base_drop.push(refund);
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
#[test]
#[ignore = "needs SHOKAKU_TEST_GAMEDATA"]
fn jp_map_catalog_resolves_all_displayed_destinations() {
    let path = std::env::var_os("SHOKAKU_TEST_GAMEDATA").expect("SHOKAKU_TEST_GAMEDATA is not set");
    let data = GameData::load(path).unwrap();
    for (character, events, normal_range) in [(1, 248, 1..=6), (2, 295, 7..=12)] {
        let event_ids: Vec<_> = displayed_sites(&data, character, 5).collect();
        assert_eq!(event_ids.len(), events);
        for event in event_ids {
            let (node, action, amount) = event_site(Some(&data), character, event).unwrap();
            assert!(data.child2_node.contains_key(&node), "event {event}");
            assert_eq!((action, amount), (if character == 1 { 3 } else { 303 }, 1));
        }
        let ship_ids: Vec<_> = displayed_sites(&data, character, 1).collect();
        assert_eq!(ship_ids.len(), 24);
        for ship in ship_ids {
            let row = &data.child2_site_character[&ship];
            let level = number(row, "level").unwrap();
            let visit = ship_site(Some(&data), character, ship);
            if level == 3 {
                assert!(visit.is_none(), "ship {ship}");
            } else {
                let (node, next, action, amount) = visit.unwrap();
                assert_eq!(Some(node), number(row, "node_id"));
                assert!(data.child2_node.contains_key(&node), "ship {ship}");
                assert_eq!(
                    number(&data.child2_site_character[&next], "level"),
                    Some(level + 1)
                );
                assert_eq!((action, amount), (if character == 1 { 3 } else { 303 }, 1));
            }
        }
        for work in normal_range {
            let site = configured_normal_site(Some(&data), work).unwrap();
            assert_eq!(site.character, character);
            assert_eq!(site.id, work);
            assert!(data.child2_node.contains_key(&site.node), "work {work}");
        }
        assert_eq!(displayed_sites(&data, character, 2).count(), 1);
        let goods: Vec<_> = data
            .child2_shop
            .keys()
            .filter(|&&id| shop_character(id) == character)
            .collect();
        assert_eq!(goods.len(), if character == 1 { 63 } else { 84 });
        for &id in goods {
            assert!((1..=5).contains(&shop_good(Some(&data), character, id).unwrap().kind));
        }
    }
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
            assert_eq!(
                get_map(&ctx, commander, proto::Cs29060 { id })
                    .unwrap()
                    .result,
                0
            );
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
