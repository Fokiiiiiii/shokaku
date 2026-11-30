use crate::{packet::Packet, player::gamedata::GameData, proto};
use prost::Message;

const INVALID: u32 = 1;
const SYSTEM_PHASE: u32 = 7;
const SYSTEM_ASSESS: u32 = 6;
const ROUND_MOBILITY: u32 = 3;
const ROUND_SHOP_REFRESH: u32 = 1;
type NodeCost = (u32, u32, u32);
const FAVOR_EXP: [&[u32]; 2] = [&[100, 50, 50, 100], &[100, 50, 50, 100]];
const FAVOR_REWARDS: [[(u32, u32, i32); 4]; 2] = [
    [(2, 2, 8), (2, 2, 8), (2, 2, 16), (2, 2, 16)],
    [(2, 302, 8), (2, 302, 8), (2, 302, 16), (2, 302, 16)],
];

include!("new_node_data.rs");
include!("new_plan_data.rs");

pub struct Schedule;
impl Packet for Schedule {
    const REQUEST: u16 = 29040;
    const RESPONSE: u16 = 29041;
    type Request = proto::Cs29040;
    type Response = proto::Sc29041;
}

pub struct NextPlan;
impl Packet for NextPlan {
    const REQUEST: u16 = 29042;
    const RESPONSE: u16 = 29043;
    type Request = proto::Cs29042;
    type Response = proto::Sc29043;
}

pub struct UpgradePlan;
impl Packet for UpgradePlan {
    const REQUEST: u16 = 29044;
    const RESPONSE: u16 = 29045;
    type Request = proto::Cs29044;
    type Response = proto::Sc29045;
}

pub struct SkipSchedule;
impl Packet for SkipSchedule {
    const REQUEST: u16 = 29046;
    const RESPONSE: u16 = 29047;
    type Request = proto::Cs29046;
    type Response = proto::Sc29047;
}

pub struct ChangePhase;
impl Packet for ChangePhase {
    const REQUEST: u16 = 29025;
    const RESPONSE: u16 = 29026;
    type Request = proto::Cs29025;
    type Response = proto::Sc29026;
}

pub struct UpgradeFavor;
impl Packet for UpgradeFavor {
    const REQUEST: u16 = 29027;
    const RESPONSE: u16 = 29028;
    type Request = proto::Cs29027;
    type Response = proto::Sc29028;
}

pub struct TriggerNode;
impl Packet for TriggerNode {
    const REQUEST: u16 = 29030;
    const RESPONSE: u16 = 29031;
    type Request = proto::Cs29030;
    type Response = proto::Sc29031;
}

pub struct ClearNodeChain;
impl Packet for ClearNodeChain {
    const REQUEST: u16 = 29032;
    const RESPONSE: u16 = 29033;
    type Request = proto::Cs29032;
    type Response = proto::Sc29033;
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

fn next_nodes(id: u32) -> Option<&'static [u32]> {
    NODE_TRANSITIONS
        .iter()
        .find(|(node, _)| *node == id)
        .map(|(_, next)| *next)
        .or_else(|| {
            PLAN_NODE_TRANSITIONS
                .iter()
                .find(|(node, _)| *node == id)
                .map(|(_, next)| *next)
        })
}

fn round_plan_groups(character: u32, difficulty: u32, round: u32) -> &'static [u32] {
    ROUND_PLAN_GROUPS
        .iter()
        .find(|(id, mode, number, _)| *id == character && *mode == difficulty && *number == round)
        .map_or(&[], |(_, _, _, groups)| *groups)
}

fn plan_config(id: u32) -> Option<&'static PlanConfig> {
    PLAN_CONFIGS.iter().find(|plan| plan.id == id)
}

fn available_plan_ids(tb: &proto::Tbinfo, data: Option<&GameData>) -> Vec<u32> {
    let configured;
    let groups = if let Some(groups) = data
        .and_then(|data| super::new_rules::round(data, tb))
        .and_then(|row| row["plan_group"].as_array())
    {
        configured = groups
            .iter()
            .filter_map(super::new_rules::u32_value)
            .collect::<Vec<_>>();
        &configured[..]
    } else {
        round_plan_groups(tb.id, tb.difficulty, tb.round.round)
    };
    groups
        .iter()
        .filter_map(|group| {
            let upgraded = tb
                .plan
                .plan_upgrade
                .iter()
                .filter_map(|id| plan_config(*id))
                .filter(|plan| plan.group == *group)
                .max_by_key(|plan| plan.level)
                .map(|plan| plan.id);
            upgraded.or_else(|| {
                PLAN_CONFIGS
                    .iter()
                    .filter(|plan| plan.group == *group)
                    .min_by_key(|plan| plan.level)
                    .map(|plan| plan.id)
            })
        })
        .collect()
}

fn drop_for_plan(plan: &PlanConfig) -> Vec<proto::Tbdrop> {
    plan.rewards
        .iter()
        .map(|drop| proto::Tbdrop {
            r#type: drop.kind,
            id: drop.id,
            number: drop.amount as i32,
        })
        .collect()
}

fn add_plan_rewards(tb: &mut proto::Tbinfo, data: Option<&GameData>, drops: &[proto::Tbdrop]) {
    for drop in drops {
        if drop.number <= 0 {
            continue;
        }
        let values = match drop.r#type {
            1 => &mut tb.res.attrs,
            2 => {
                super::new_map_and_interactions::add_resource(tb, data, drop.id, drop.number);
                continue;
            }
            _ => continue,
        };
        if let Some(value) = values.iter_mut().find(|value| value.key == drop.id) {
            value.value = value.value.saturating_add(drop.number as u32);
        } else {
            values.push(proto::Kvdata {
                key: drop.id,
                value: drop.number as u32,
            });
        }
    }
}

fn plan_drops(plans: &[&PlanConfig]) -> Vec<proto::Tbdrop> {
    let mut totals = std::collections::BTreeMap::new();
    for plan in plans {
        for drop in drop_for_plan(plan) {
            let amount = totals.entry((drop.r#type, drop.id)).or_insert(0_i32);
            *amount = amount.saturating_add(drop.number);
        }
    }
    totals
        .into_iter()
        .map(|((kind, id), number)| proto::Tbdrop {
            r#type: kind,
            id,
            number,
        })
        .collect()
}

fn drops_message(base_drop: Vec<proto::Tbdrop>) -> proto::Tbdrops {
    proto::Tbdrops {
        base_drop,
        benefit_drop: Vec::new(),
        display: proto::Tbdisplay::default(),
    }
}

fn pay_plan_costs(tb: &mut proto::Tbinfo, plans: &[&PlanConfig]) -> Result<(), ()> {
    let mut totals = std::collections::BTreeMap::new();
    for plan in plans {
        for cost in plan.costs {
            if cost.kind != 2 {
                return Err(());
            }
            let amount = totals.entry(cost.id).or_insert(0_u32);
            *amount = amount.checked_add(cost.amount).ok_or(())?;
        }
    }
    for (id, amount) in &totals {
        let available = tb
            .res
            .resource
            .iter()
            .find(|value| value.key == *id)
            .map_or(0, |value| value.value);
        if available < *amount {
            return Err(());
        }
    }
    for (id, amount) in totals {
        let value = tb
            .res
            .resource
            .iter_mut()
            .find(|value| value.key == id)
            .ok_or(())?;
        value.value -= amount;
    }
    Ok(())
}

fn condition_matches(tb: &proto::Tbinfo, condition: &PlanCondition) -> bool {
    let value = if condition.kind == 3 {
        super::new_rules::attr_sum(tb)
    } else {
        let values = match condition.kind {
            1 => &tb.res.attrs,
            2 => &tb.res.resource,
            _ => return false,
        };
        values
            .iter()
            .find(|value| value.key == condition.id)
            .map_or(0, |value| u64::from(value.value))
    };
    let amount = u64::from(condition.amount);
    match condition.operator {
        ">=" => value >= amount,
        ">" => value > amount,
        "<=" => value <= amount,
        "<" => value < amount,
        "==" => value == amount,
        "~=" => value != amount,
        _ => false,
    }
}

fn plan_conditions_match(tb: &proto::Tbinfo, plan: &PlanConfig) -> bool {
    plan.conditions
        .iter()
        .all(|condition| condition_matches(tb, condition))
}

pub fn schedule(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29040,
) -> Option<proto::Sc29041> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        let allowed_system = matches!(tb.fsm.system_no, 1 | 2 | 3 | 4 | 9 | 10);
        let available = available_plan_ids(&tb, ctx.gamedata);
        let max_slot = ctx
            .gamedata
            .and_then(|data| super::new_rules::round(data, &tb))
            .and_then(|row| super::new_rules::field(row, "plan_num"))
            .unwrap_or(PLAN_SLOTS);
        if tb.id != request.id
            || !allowed_system
            || tb.fsm.current_node != 0
            || available.is_empty()
        {
            return Err(());
        }
        let mut plans = request.plans.clone();
        plans.sort_by_key(|plan| plan.key);
        if plans
            .iter()
            .any(|plan| plan.key == 0 || plan.key > max_slot || !available.contains(&plan.value))
            || plans.windows(2).any(|pair| pair[0].key == pair[1].key)
        {
            return Err(());
        }
        let configs = plans
            .iter()
            .map(|plan| plan_config(plan.value).ok_or(()))
            .collect::<Result<Vec<_>, _>>()?;
        pay_plan_costs(&mut tb, &configs)?;
        tb.fsm.system_no = 5;
        tb.fsm.cache[0].cache_plan = vec![proto::Tbfsmcacheplan {
            cur_index: 0,
            plans: plans.clone(),
        }];
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(plans)
    })?;
    let (plans, result_code) = match result {
        Ok(plans) => (plans, 0),
        Err(_) => (request.plans, INVALID),
    };
    Some(proto::Sc29041 {
        result: result_code,
        plans,
        drop: empty_drops(),
    })
}

pub fn next_plan(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29042,
) -> Option<proto::Sc29043> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        let cache = tb
            .fsm
            .cache
            .first_mut()
            .and_then(|cache| cache.cache_plan.first_mut())
            .ok_or(())?;
        if tb.id != request.id
            || tb.fsm.system_no != 5
            || tb.fsm.current_node != 0
            || cache.plans.is_empty()
        {
            return Err(());
        }
        let next = cache
            .plans
            .iter()
            .find(|plan| plan.key > cache.cur_index)
            .ok_or(())?;
        let config = plan_config(next.value).ok_or(())?;
        cache.cur_index = next.key;
        tb.fsm.current_node = config.node;
        let drops = drop_for_plan(config);
        add_plan_rewards(&mut tb, ctx.gamedata, &drops);
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>((config.node, drops))
    })?;
    let (first_node, drop, result_code) = match result {
        Ok((node, drops)) => (node, drops_message(drops), 0),
        Err(_) => (0, empty_drops(), INVALID),
    };
    Some(proto::Sc29043 {
        result: result_code,
        first_node,
        drop,
    })
}

pub fn upgrade_plan(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29044,
) -> Option<proto::Sc29045> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        let available = available_plan_ids(&tb, ctx.gamedata);
        let candidates = if request.plan_ids.is_empty() {
            available.clone()
        } else {
            request.plan_ids.clone()
        };
        let mut seen = std::collections::BTreeSet::new();
        if tb.id != request.id
            || tb.fsm.current_node != 0
            || !matches!(tb.fsm.system_no, 1 | 2 | 3 | 4 | 9 | 10)
            || candidates
                .iter()
                .any(|id| !seen.insert(*id) || !available.contains(id))
        {
            return Err(());
        }
        for id in &candidates {
            let mut current = plan_config(*id).ok_or(())?;
            while let Some(next) = PLAN_CONFIGS.iter().find(|candidate| {
                candidate.group == current.group && candidate.level == current.level + 1
            }) {
                if !plan_conditions_match(&tb, current) {
                    break;
                }
                if !tb.plan.plan_upgrade.contains(&next.id) {
                    tb.plan.plan_upgrade.push(next.id);
                }
                current = next;
            }
        }
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc29045 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

pub fn skip_schedule(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29046,
) -> Option<proto::Sc29047> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        let (remaining, last_index) = {
            let cache = tb
                .fsm
                .cache
                .first_mut()
                .and_then(|cache| cache.cache_plan.first_mut())
                .ok_or(())?;
            if tb.id != request.id
                || tb.fsm.system_no != 5
                || cache.plans.is_empty()
                || tb.fsm.current_node != 0
            {
                return Err(());
            }
            let remaining = cache
                .plans
                .iter()
                .filter(|plan| plan.key > cache.cur_index)
                .map(|plan| plan_config(plan.value).ok_or(()))
                .collect::<Result<Vec<_>, _>>()?;
            (remaining, cache.plans.last().map_or(0, |plan| plan.key))
        };
        let drops = plan_drops(&remaining);
        add_plan_rewards(&mut tb, ctx.gamedata, &drops);
        if let Some(cache) = tb
            .fsm
            .cache
            .first_mut()
            .and_then(|cache| cache.cache_plan.first_mut())
        {
            cache.cur_index = last_index;
        }
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(drops)
    })?;
    let (drop, result_code) = match result {
        Ok(drops) => (drops_message(drops), 0),
        Err(_) => (empty_drops(), INVALID),
    };
    Some(proto::Sc29047 {
        result: result_code,
        drop,
    })
}

fn node_costs(id: u32) -> &'static [NodeCost] {
    NODE_COSTS
        .iter()
        .find(|(node, _)| *node == id)
        .map_or(&[], |(_, costs)| *costs)
}

fn spend_node_costs(tb: &mut proto::Tbinfo, costs: &[NodeCost]) -> Result<(), ()> {
    let mut totals = std::collections::BTreeMap::new();
    for (kind, id, amount) in costs {
        if !matches!(kind, 1 | 2) {
            return Err(());
        }
        let total = totals.entry((*kind, *id)).or_insert(0_u32);
        *total = total.checked_add(*amount).ok_or(())?;
    }
    for ((kind, id), amount) in &totals {
        let values = match kind {
            1 => &mut tb.res.attrs,
            2 => &mut tb.res.resource,
            _ => return Err(()),
        };
        let value = values.iter().find(|value| value.key == *id).ok_or(())?;
        if value.value < *amount {
            return Err(());
        }
    }
    for ((kind, id), amount) in totals {
        let values = match kind {
            1 => &mut tb.res.attrs,
            2 => &mut tb.res.resource,
            _ => return Err(()),
        };
        let value = values.iter_mut().find(|value| value.key == id).ok_or(())?;
        value.value -= amount;
    }
    Ok(())
}

fn favor_resource_id(id: u32) -> Option<u32> {
    match id {
        1 => Some(4),
        2 => Some(304),
        _ => None,
    }
}

pub fn change_phase(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29025,
) -> Option<proto::Sc29026> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        let last = super::new_rules::last_round(ctx.gamedata, &tb);
        let has_endless = super::new_rules::has_endless(ctx.gamedata, &tb);
        let can_advance = match tb.fsm.system_no {
            SYSTEM_ASSESS => {
                (tb.round.round < last
                    || tb.round.temp_round > 0
                    || (tb.round.round > last && has_endless))
                    && (ctx.gamedata.is_none()
                        || super::new_lifecycle::assessment_finished(ctx.gamedata, &tb))
            }
            8 => {
                tb.round.round == last
                    && has_endless
                    && tb.fsm.cache[0]
                        .cache_end
                        .first()
                        .is_some_and(|state| state.select != 0)
            }
            _ => false,
        };
        if tb.id != request.id || tb.fsm.current_node != 0 || tb.eval_fail != 0 || !can_advance {
            return Err(());
        }
        if tb.round.temp_round > 0 {
            tb.round.temp_round -= 1;
            tb.round.in_temp = 1;
        } else {
            tb.round.round += 1;
            tb.round.in_temp = 0;
        }
        tb.fsm.system_no = SYSTEM_PHASE;
        let row = ctx
            .gamedata
            .and_then(|data| super::new_rules::round(data, &tb));
        let rule = |key, fallback| {
            row.and_then(|row| super::new_rules::field(row, key))
                .unwrap_or(fallback)
        };
        tb.fsm.current_node = rule("stage_change_event_node_id", 0);
        tb.fsm.cache[0] = proto::Tbfsmcache::default();
        tb.fsm.priority_fsm.clear();
        tb.fsm.tarot_selects.clear();
        tb.site.characters.clear();
        character.map_round = 0;
        character.extra_drop_round = 0;
        character.map_pending.clear();
        character.map_bonus_pending.clear();
        let (action_id, refresh_id) = if tb.id == 1 {
            (3, None)
        } else {
            (303, Some(305))
        };
        for resource in &mut tb.res.resource {
            if resource.key == action_id {
                resource.value = rule("map_mobility", ROUND_MOBILITY);
            } else if Some(resource.key) == refresh_id {
                resource.value = rule("refresh_refill", ROUND_SHOP_REFRESH);
            }
        }
        let mut permanent =
            proto::Tbpermanent::decode(character.permanent.as_slice()).map_err(|_| ())?;
        permanent.max_round = permanent.max_round.max(tb.round.round);
        if let Some(data) = ctx.gamedata {
            tb.benefit.actives.retain_mut(|active| {
                if active.is_pending != 0 {
                    active.is_pending = 0;
                    active.round = tb.round.round;
                }
                let duration = data
                    .child2_benefit_list
                    .get(&active.id)
                    .and_then(|row| row["during_time"].as_i64())
                    .unwrap_or(-1);
                duration < 0 || i64::from(tb.round.round) < i64::from(active.round) + duration
            });
        }
        character.permanent = permanent.encode_to_vec();
        let bonus = super::new_rules::triggered(ctx.gamedata, &tb, 5);
        let drop =
            super::new_map_and_interactions::give_rewards(&mut tb, ctx.gamedata, Vec::new(), bonus);
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>((tb.fsm.current_node, drop))
    })?;
    let (status, first_node, drop) = match result {
        Ok((first_node, drop)) => (0, first_node, drop),
        Err(_) => (INVALID, 0, empty_drops()),
    };
    Some(proto::Sc29026 {
        result: status,
        first_node,
        drop,
    })
}

pub fn upgrade_favor(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29027,
) -> Option<proto::Sc29028> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        if tb.id != request.id || !matches!(request.id, 1 | 2) {
            return Err(());
        }
        let level = tb.favor_lv as usize;
        let Some(required) = FAVOR_EXP[request.id as usize - 1].get(level).copied() else {
            return Err(());
        };
        let favor_id = favor_resource_id(request.id).ok_or(())?;
        let available = tb
            .res
            .resource
            .iter()
            .find(|resource| resource.key == favor_id)
            .map_or(0, |resource| resource.value);
        let accumulated = FAVOR_EXP[request.id as usize - 1][..level]
            .iter()
            .sum::<u32>();
        if available.saturating_sub(accumulated) < required {
            return Err(());
        }
        tb.favor_lv += 1;
        let (kind, item, amount) = FAVOR_REWARDS[request.id as usize - 1][level];
        let reward = proto::Tbdrop {
            r#type: kind,
            id: item,
            number: amount,
        };
        add_plan_rewards(&mut tb, ctx.gamedata, std::slice::from_ref(&reward));
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(proto::Tbdrop {
            r#type: kind,
            id: item,
            number: amount,
        })
    })?;
    let drop = match result.as_ref() {
        Ok(item) => proto::Tbdrops {
            base_drop: vec![item.clone()],
            benefit_drop: Vec::new(),
            display: proto::Tbdisplay::default(),
        },
        Err(_) => empty_drops(),
    };
    Some(proto::Sc29028 {
        result: if result.is_ok() { 0 } else { INVALID },
        drop,
    })
}

fn select_node(id: u32, branch: u32, random_below: impl FnOnce(u32) -> u32) -> Option<(u32, bool)> {
    let options = next_nodes(id)?;
    let Some((_, kind, pairs)) = NODE_BRANCHES.iter().find(|(node, _, _)| *node == id) else {
        return Some((options.first().copied().unwrap_or(0), false));
    };
    match kind {
        2 => pairs
            .iter()
            .find(|(node, _)| *node == branch)
            .map(|_| (branch, true)),
        3 => {
            let total: u32 = pairs.iter().map(|(_, weight)| weight).sum();
            if total == 0 {
                return Some((0, false));
            }
            let mut roll = random_below(total) % total;
            for (node, weight) in *pairs {
                if roll < *weight {
                    return Some((*node, false));
                }
                roll -= weight;
            }
            Some((0, false))
        }
        4 => Some((
            pairs
                .iter()
                .find(|(flag, _)| *flag == branch)
                .or_else(|| pairs.first())
                .map_or(0, |(_, node)| *node),
            false,
        )),
        _ => None,
    }
}

fn configured_node(
    data: &GameData,
    tb: &proto::Tbinfo,
    branch: u32,
) -> Option<(u32, Vec<NodeCost>)> {
    use super::new_rules::{field, matches, u32_value};
    let node = data.child2_node.get(&tb.fsm.current_node)?;
    let next = &node["next"];
    let target = match field(node, "next_type")? {
        1 => u32_value(next).unwrap_or(0),
        2 => {
            if !next
                .as_array()?
                .iter()
                .any(|v| u32_value(v) == Some(branch))
            {
                return None;
            }
            let option = data.child2_node.get(&branch)?;
            if !matches(data, tb, &option["option_condition"]) {
                return None;
            }
            let costs = option["option_cost"]
                .as_array()?
                .iter()
                .map(|cost| {
                    Some((
                        u32_value(&cost[0])?,
                        u32_value(&cost[1])?,
                        u32_value(&cost[2])?,
                    ))
                })
                .collect::<Option<Vec<_>>>()?;
            return Some((branch, costs));
        }
        3 => {
            let choices = next.as_array()?;
            let total = choices
                .iter()
                .filter_map(|pair| u32_value(&pair[1]))
                .sum::<u32>();
            if total == 0 {
                return Some((0, Vec::new()));
            }
            let mut roll = super::new_map_and_interactions::random_below(total);
            choices.iter().find_map(|pair| {
                let weight = u32_value(&pair[1])?;
                if roll < weight {
                    u32_value(&pair[0])
                } else {
                    roll -= weight;
                    None
                }
            })?
        }
        4 => {
            let choices = next.as_array()?;
            let pair = choices
                .iter()
                .find(|pair| u32_value(&pair[0]) == Some(branch))
                .or_else(|| choices.first())?;
            u32_value(&pair[1])?
        }
        _ => return None,
    };
    Some((target, Vec::new()))
}

pub fn trigger_node(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29030,
) -> Option<proto::Sc29031> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        let branch = request.branch.unwrap_or(0);
        let selected = if let Some(data) = ctx
            .gamedata
            .filter(|data| data.child2_node.contains_key(&tb.fsm.current_node))
        {
            let (next, costs) = configured_node(data, &tb, branch).ok_or(())?;
            spend_node_costs(&mut tb, &costs)?;
            next
        } else {
            let (next, is_option) = select_node(
                tb.fsm.current_node,
                branch,
                super::new_map_and_interactions::random_below,
            )
            .ok_or(())?;
            if is_option {
                spend_node_costs(&mut tb, node_costs(next))?;
            }
            next
        };
        let drop = if tb.fsm.system_no == SYSTEM_ASSESS && !character.assessment_bonus.is_empty() {
            super::new_map_and_interactions::give_rewards(
                &mut tb,
                ctx.gamedata,
                Vec::new(),
                std::mem::take(&mut character.assessment_bonus),
            )
        } else {
            super::new_map_and_interactions::take_map_rewards(
                &mut tb,
                character,
                ctx.gamedata,
                selected,
            )
        };
        tb.fsm.current_node = selected;
        super::new_map_and_interactions::repair_closed_map(&mut tb);
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>((selected, drop))
    })?;
    let (status, next_node, drop) = match result {
        Ok((node, drop)) => (0, node, drop),
        Err(_) => (INVALID, 0, empty_drops()),
    };
    Some(proto::Sc29031 {
        result: status,
        next_node,
        drop,
    })
}

pub fn clear_node_chain(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs29032,
) -> Option<proto::Sc29033> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let character = doc
            .new_educate
            .as_mut()
            .and_then(|state| state.characters.get_mut(&request.id))
            .ok_or(())?;
        let mut tb = decode_tb(character).ok_or(())?;
        if tb.id != request.id || next_nodes(tb.fsm.current_node).is_none() {
            return Err(());
        }
        tb.fsm.current_node = 0;
        character.map_pending.clear();
        character.map_bonus_pending.clear();
        super::new_map_and_interactions::repair_closed_map(&mut tb);
        character.tb = tb.encode_to_vec();
        Ok::<_, ()>(tb.fsm)
    })?;
    Some(proto::Sc29033 {
        result: if result.is_ok() { 0 } else { INVALID },
        fsm: result.unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::{
        FAVOR_EXP, FAVOR_REWARDS, available_plan_ids, next_nodes, next_plan, schedule,
        skip_schedule, trigger_node, upgrade_plan,
    };
    use crate::{
        educate::new_lifecycle as new_educate,
        educate::new_map_and_interactions as new_educate_packets,
        login::Region,
        network::router::{Commander, Ctx, FixedClock},
        player::{commander_lookup::AuthenticatedProfile, state::PlayerState},
        proto,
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
                "new-educate-flow-{}-{}",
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
    fn round_transition_and_favor_rewards_are_persisted() {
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
        new_educate::request(&ctx, commander, proto::Cs29001 { id: 2 }).unwrap();
        assert!(
            player
                .write(Some(77), |doc| {
                    let character = doc
                        .new_educate
                        .as_mut()
                        .unwrap()
                        .characters
                        .get_mut(&2)
                        .unwrap();
                    let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
                    tb.fsm.system_no = 6;
                    tb.fsm.cache[0].cache_mind.push(proto::Tbfsmcachemind {});
                    tb.res
                        .resource
                        .iter_mut()
                        .find(|r| r.key == 304)
                        .unwrap()
                        .value = 100;
                    tb.res
                        .resource
                        .iter_mut()
                        .find(|r| r.key == 305)
                        .unwrap()
                        .value = 0;
                    character.tb = tb.encode_to_vec();
                    Ok::<_, ()>(())
                })
                .is_some_and(|result| result.is_ok())
        );
        let reward = super::upgrade_favor(&ctx, commander, proto::Cs29027 { id: 2 }).unwrap();
        assert_eq!(reward.result, 0);
        assert_eq!(reward.drop.base_drop[0].number, 8);
        assert_eq!(
            super::change_phase(&ctx, commander, proto::Cs29025 { id: 2 })
                .unwrap()
                .result,
            0
        );
        let (tb, permanent) = player
            .read(Some(77), |doc| {
                let character = &doc.new_educate.as_ref().unwrap().characters[&2];
                (
                    proto::Tbinfo::decode(character.tb.as_slice()).unwrap(),
                    proto::Tbpermanent::decode(character.permanent.as_slice()).unwrap(),
                )
            })
            .unwrap();
        assert_eq!(tb.round.round, 2);
        assert_eq!(permanent.max_round, 2);
        assert!(tb.fsm.cache[0].cache_mind.is_empty());
        assert_eq!(
            tb.res.resource.iter().find(|r| r.key == 302).unwrap().value,
            58
        );
        assert_eq!(
            tb.res.resource.iter().find(|r| r.key == 303).unwrap().value,
            3
        );
        assert_eq!(
            tb.res.resource.iter().find(|r| r.key == 305).unwrap().value,
            1
        );
    }

    #[test]
    fn node_choices_charge_selected_option_and_persist() {
        assert_eq!(super::select_node(3, 5, |_| 0), Some((5, true)));
        assert_eq!(super::select_node(30004, 0, |_| 0), Some((0, false)));
        assert_eq!(super::select_node(30004, 0, |_| 99), Some((30007, false)));
        assert_eq!(super::select_node(400, 2, |_| 0), Some((402, false)));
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
            new_educate::request(&ctx, commander, proto::Cs29001 { id: 2 })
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
                        .get_mut(&2)
                        .unwrap();
                    let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
                    tb.fsm.current_node = 3200201;
                    tb.res.resource.retain(|v| v.key != 301);
                    tb.res.resource.push(proto::Kvdata {
                        key: 301,
                        value: 30,
                    });
                    character.tb = tb.encode_to_vec();
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );
        let reply = trigger_node(
            &ctx,
            commander,
            proto::Cs29030 {
                id: 2,
                branch: Some(3200208),
            },
        )
        .unwrap();
        assert_eq!((reply.result, reply.next_node), (0, 3200208));
        let tb = player
            .read(Some(77), |doc| {
                proto::Tbinfo::decode(
                    doc.new_educate.as_ref().unwrap().characters[&2]
                        .tb
                        .as_slice(),
                )
                .unwrap()
            })
            .unwrap();
        assert_eq!(tb.fsm.current_node, 3200208);
        assert_eq!(
            tb.res.resource.iter().find(|v| v.key == 301).unwrap().value,
            20
        );
        let reply = trigger_node(
            &ctx,
            commander,
            proto::Cs29030 {
                id: 2,
                branch: None,
            },
        )
        .unwrap();
        assert_eq!((reply.result, reply.next_node), (0, 3200209));
        let tb = player
            .read(Some(77), |doc| {
                proto::Tbinfo::decode(
                    doc.new_educate.as_ref().unwrap().characters[&2]
                        .tb
                        .as_slice(),
                )
                .unwrap()
            })
            .unwrap();
        assert_eq!(
            tb.res.resource.iter().find(|v| v.key == 301).unwrap().value,
            20
        );
    }

    #[test]
    fn lua_favor_progression_and_node_transitions_are_loaded() {
        assert_eq!(
            FAVOR_EXP,
            [&[100, 50, 50, 100][..], &[100, 50, 50, 100][..]]
        );
        assert_eq!(FAVOR_REWARDS[0][2], (2, 2, 16));
        assert_eq!(FAVOR_REWARDS[1][3], (2, 302, 16));
        assert_eq!(next_nodes(3501001), Some(&[3501002][..]));
        assert_eq!(next_nodes(440), Some(&[][..]));
    }

    #[test]
    fn schedule_next_plan_nodes_and_skip_apply_lua_costs_and_rewards() {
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
            new_educate::request(&ctx, commander, proto::Cs29001 { id: 1 })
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
                        .get_mut(&1)
                        .unwrap();
                    let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
                    tb.fsm.system_no = 4;
                    tb.round.round = 6;
                    for attr in &mut tb.res.attrs {
                        if attr.key == 101 {
                            attr.value = 1000;
                        } else if (102..=104).contains(&attr.key) {
                            attr.value = 500;
                        }
                    }
                    for resource in &mut tb.res.resource {
                        if matches!(resource.key, 1 | 2) {
                            resource.value = 100;
                        }
                    }
                    character.tb = tb.encode_to_vec();
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );

        assert_eq!(
            upgrade_plan(
                &ctx,
                commander,
                proto::Cs29044 {
                    id: 1,
                    plan_ids: Vec::new(),
                },
            )
            .unwrap()
            .result,
            0
        );
        let upgraded = player
            .read(Some(77), |doc| {
                let character = doc
                    .new_educate
                    .as_ref()
                    .unwrap()
                    .characters
                    .get(&1)
                    .unwrap();
                proto::Tbinfo::decode(character.tb.as_slice()).unwrap()
            })
            .unwrap();
        assert!(upgraded.plan.plan_upgrade.contains(&1109));
        assert!(available_plan_ids(&upgraded, None).contains(&1109));

        let scheduled = schedule(
            &ctx,
            commander,
            proto::Cs29040 {
                id: 1,
                plans: vec![
                    proto::Kvdata {
                        key: 1,
                        value: 1109,
                    },
                    proto::Kvdata {
                        key: 2,
                        value: 1109,
                    },
                ],
            },
        )
        .unwrap();
        assert_eq!(scheduled.result, 0);
        assert_eq!(
            next_plan(&ctx, commander, proto::Cs29042 { id: 1 })
                .map(|response| (response.result, response.first_node)),
            Some((0, 20017))
        );
        let mut node = 20017;
        for _ in 0..10 {
            if node == 0 {
                break;
            }
            let response = trigger_node(
                &ctx,
                commander,
                proto::Cs29030 {
                    id: 1,
                    branch: Some(0),
                },
            )
            .unwrap();
            assert_eq!(response.result, 0);
            node = response.next_node;
        }
        assert_eq!(node, 0);
        let skipped = skip_schedule(&ctx, commander, proto::Cs29046 { id: 1 }).unwrap();
        assert_eq!(skipped.result, 0);
        assert_eq!(skipped.drop.base_drop[0].id, 101);
        assert_eq!(skipped.drop.base_drop[0].number, 40);
        let state = player
            .read(Some(77), |doc| {
                let character = doc
                    .new_educate
                    .as_ref()
                    .unwrap()
                    .characters
                    .get(&1)
                    .unwrap();
                proto::Tbinfo::decode(character.tb.as_slice()).unwrap()
            })
            .unwrap();
        assert_eq!(
            state
                .res
                .resource
                .iter()
                .find(|value| value.key == 1)
                .unwrap()
                .value,
            20
        );
        assert_eq!(
            state
                .res
                .resource
                .iter()
                .find(|value| value.key == 2)
                .unwrap()
                .value,
            84
        );
        assert_eq!(
            state
                .res
                .attrs
                .iter()
                .find(|value| value.key == 101)
                .unwrap()
                .value,
            1080
        );
    }

    #[test]
    fn new_educate_map_and_assessment_packets_follow_lua_flow() {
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
            new_educate::request(&ctx, commander, proto::Cs29001 { id: 1 })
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
                        .get_mut(&1)
                        .unwrap();
                    let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
                    tb.res
                        .resource
                        .iter_mut()
                        .find(|value| value.key == 3)
                        .unwrap()
                        .value = 1;
                    character.tb = tb.encode_to_vec();
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );
        assert_eq!(
            new_educate_packets::get_map(&ctx, commander, proto::Cs29060 { id: 1 })
                .unwrap()
                .result,
            0
        );
        let visit =
            new_educate_packets::map_normal(&ctx, commander, proto::Cs29062 { id: 1, work_id: 1 })
                .unwrap();
        assert_eq!((visit.result, visit.first_node), (0, 30001));
        assert_eq!(visit.drop.base_drop[0].number, 80);
        let map_state = player
            .read(Some(77), |doc| {
                let character = doc
                    .new_educate
                    .as_ref()
                    .unwrap()
                    .characters
                    .get(&1)
                    .unwrap();
                proto::Tbinfo::decode(character.tb.as_slice()).unwrap()
            })
            .unwrap();
        assert_eq!(map_state.fsm.current_node, 30001);
        assert_eq!(
            map_state
                .res
                .resource
                .iter()
                .find(|value| value.key == 1)
                .unwrap()
                .value,
            130
        );
        assert!(
            player
                .write(Some(77), |doc| {
                    let character = doc
                        .new_educate
                        .as_mut()
                        .unwrap()
                        .characters
                        .get_mut(&1)
                        .unwrap();
                    let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
                    tb.fsm.system_no = 5;
                    tb.fsm.current_node = 0;
                    tb.fsm.cache[0].cache_plan = vec![proto::Tbfsmcacheplan {
                        cur_index: 1,
                        plans: vec![proto::Kvdata {
                            key: 1,
                            value: 1109,
                        }],
                    }];
                    character.tb = tb.encode_to_vec();
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );
        let extra =
            new_educate_packets::extra_drop(&ctx, commander, proto::Cs29048 { id: 1 }).unwrap();
        assert_eq!(extra.result, 0);
        assert_eq!(extra.drop.base_drop[0].number, 10);
        let repeated_extra =
            new_educate_packets::extra_drop(&ctx, commander, proto::Cs29048 { id: 1 }).unwrap();
        assert_eq!(repeated_extra.result, 0);
        assert!(repeated_extra.drop.base_drop.is_empty());
        assert_eq!(
            new_educate_packets::enter_assess(&ctx, commander, proto::Cs29050 { id: 1 })
                .unwrap()
                .result,
            0
        );
        let assess_state = player
            .read(Some(77), |doc| {
                let character = doc
                    .new_educate
                    .as_ref()
                    .unwrap()
                    .characters
                    .get(&1)
                    .unwrap();
                proto::Tbinfo::decode(character.tb.as_slice()).unwrap()
            })
            .unwrap();
        assert_eq!(assess_state.fsm.system_no, 6);
        assert!(
            player
                .write(Some(77), |doc| {
                    let character = doc
                        .new_educate
                        .as_mut()
                        .unwrap()
                        .characters
                        .get_mut(&1)
                        .unwrap();
                    let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
                    tb.round.round = 2;
                    tb.fsm.system_no = 4;
                    tb.fsm.current_node = 0;
                    tb.res
                        .resource
                        .iter_mut()
                        .find(|value| value.key == 3)
                        .unwrap()
                        .value = 1;
                    character.tb = tb.encode_to_vec();
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );
        let next_round_map =
            new_educate_packets::get_map(&ctx, commander, proto::Cs29060 { id: 1 }).unwrap();
        assert_eq!(next_round_map.result, 0);
        assert_eq!(next_round_map.fsm_site.unwrap().state.key, 0);
        assert_eq!(
            new_educate_packets::map_normal(&ctx, commander, proto::Cs29062 { id: 1, work_id: 1 })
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
                        .get_mut(&1)
                        .unwrap();
                    let mut tb = proto::Tbinfo::decode(character.tb.as_slice()).unwrap();
                    tb.fsm.system_no = 5;
                    tb.fsm.current_node = 0;
                    tb.fsm.cache[0].cache_plan = vec![proto::Tbfsmcacheplan {
                        cur_index: 1,
                        plans: vec![proto::Kvdata {
                            key: 1,
                            value: 1109,
                        }],
                    }];
                    character.tb = tb.encode_to_vec();
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );
        assert_eq!(
            new_educate_packets::extra_drop(&ctx, commander, proto::Cs29048 { id: 1 })
                .unwrap()
                .drop
                .base_drop[0]
                .number,
            10
        );
    }
}
