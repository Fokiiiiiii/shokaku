use crate::{packet::Packet, proto};
use prost::Message;
use serde_json::Value;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

const DAILY_RESET_OFFSET_SECONDS: u32 = 9 * 60 * 60;
const DAILY_TASK_REFRESH_SECONDS: u32 = 24 * 60 * 60;
const DAILY_TASK_LIMIT: usize = 12;
const ACTIVE_TASK_LIMIT: usize = 7;
const DAILY_TASK_POOL: [u32; 37] = [
    210200, 210100, 210000, 219000, 219100, 219200, 219300, 219400, 219500, 219600, 210300, 210800,
    210600, 210400, 213000, 213200, 213400, 213600, 213800, 211000, 210900, 210700, 210500, 213500,
    216300, 216500, 216700, 216900, 211100, 213100, 213300, 213700, 213900, 216400, 216600, 216800,
    217000,
];
const REPAIR_MONEY_ID: u32 = 100;
const REPAIR_RATES: [(f64, f64); 4] = [(50.0, 0.5), (100.0, 1.0), (120.0, 1.2), (999.0, 1.5)];
const REPAIR_PRICES: [(f64, f64); 5] = [
    (4000.0, 400.0),
    (7000.0, 300.0),
    (9000.0, 200.0),
    (9500.0, 100.0),
    (10000.0, 50.0),
];

pub struct WorldShipRepair;
impl Packet for WorldShipRepair {
    const REQUEST: u16 = 33407;
    const RESPONSE: u16 = 33408;
    type Request = proto::Cs33407;
    type Response = proto::Sc33408;
}

pub struct WorldFleetRedeploy;
impl Packet for WorldFleetRedeploy {
    const REQUEST: u16 = 33409;
    const RESPONSE: u16 = 33410;
    type Request = proto::Cs33409;
    type Response = proto::Sc33410;
}

pub struct WorldDailyTasks;
impl Packet for WorldDailyTasks {
    const REQUEST: u16 = 33413;
    const RESPONSE: u16 = 33414;
    type Request = proto::Cs33413;
    type Response = proto::Sc33414;
}

pub struct WorldTriggerDailyTasks;
impl Packet for WorldTriggerDailyTasks {
    const REQUEST: u16 = 33415;
    const RESPONSE: u16 = 33416;
    type Request = proto::Cs33415;
    type Response = proto::Sc33416;
}

pub(crate) fn next_server_midnight(now: u32) -> u32 {
    (now.saturating_add(DAILY_RESET_OFFSET_SECONDS) / DAILY_RESET_SECONDS)
        .saturating_add(1)
        .saturating_mul(DAILY_RESET_SECONDS)
        .saturating_sub(DAILY_RESET_OFFSET_SECONDS)
}
const DAILY_RESET_SECONDS: u32 = DAILY_TASK_REFRESH_SECONDS;

fn daily_task_count(now: u32) -> usize {
    let server_day = now.saturating_add(DAILY_RESET_OFFSET_SECONDS) / DAILY_RESET_SECONDS;
    let weekday = (server_day + 4) % 7;
    if matches!(weekday, 0 | 6) { 6 } else { 5 }
}

fn number(row: &Value, key: &str) -> Option<u32> {
    row.get(key)?
        .as_u64()
        .and_then(|value| u32::try_from(value).ok())
}

fn task_info(task: &crate::world::tasks::WorldTask) -> proto::TaskInfo {
    proto::TaskInfo {
        id: task.id,
        progress: task.progress,
        accept_time: task.accept_time,
        submite_time: task.submit_time,
        event_map_id: task.event_map_id,
    }
}

fn repair_table(
    data: Option<&crate::player::gamedata::GameData>,
    key: &str,
    fallback: &[(f64, f64)],
) -> Vec<(f64, f64)> {
    data.and_then(|data| data.gameset(key))
        .and_then(|entry| entry.description.as_ref())
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let values = row.as_array()?;
                    Some((values.first()?.as_f64()?, values.get(1)?.as_f64()?))
                })
                .collect::<Vec<_>>()
        })
        .filter(|rows| !rows.is_empty())
        .unwrap_or_else(|| fallback.to_vec())
}

fn repair_cost(
    world: &crate::world::state::WorldProgress,
    ids: &[u32],
    levels: &BTreeMap<u32, u32>,
    rates: &[(f64, f64)],
    prices: &[(f64, f64)],
    broken: (&[(f64, f64)], f64),
) -> u32 {
    let world_level = world
        .world_fleets
        .values()
        .filter(|fleet| !fleet.is_empty())
        .map(|fleet| {
            fleet
                .iter()
                .map(|id| levels.get(id).copied().unwrap_or(1))
                .sum::<u32>()
                / fleet.len() as u32
        })
        .max()
        .unwrap_or_else(|| {
            if world.ship_ids.is_empty() {
                0
            } else {
                world
                    .ship_ids
                    .iter()
                    .map(|id| levels.get(id).copied().unwrap_or(1))
                    .sum::<u32>()
                    / world.ship_ids.len() as u32
            }
        });
    let lookup = |table: &[(f64, f64)], value: f64| {
        table
            .iter()
            .find(|entry| value <= entry.0)
            .unwrap_or_else(|| table.last().unwrap())
            .1
    };
    ids.iter()
        .map(|id| {
            let hp = world.ship_hp.get(id).copied().unwrap_or(10000);
            let diff = f64::from(levels.get(id).copied().unwrap_or(1)) - f64::from(world_level);
            if world.broken_ships.contains(id) {
                lookup(broken.0, diff) * broken.1
            } else if hp < 10000 {
                lookup(rates, diff) * lookup(prices, f64::from(hp))
            } else {
                0.0
            }
        })
        .sum::<f64>()
        .floor() as u32
}

pub fn repair(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs33407,
) -> Option<proto::Sc33408> {
    let snapshot = ctx.snapshot?;
    let rates = repair_table(ctx.gamedata, "world_port_service_1_interval", &REPAIR_RATES);
    let prices = repair_table(ctx.gamedata, "world_port_service_1_price", &REPAIR_PRICES);
    let broken_rates = repair_table(
        ctx.gamedata,
        "world_port_service_2_interval",
        &[(100.0, 0.5), (999.0, 1.0)],
    );
    let broken_price = ctx
        .gamedata
        .and_then(|data| data.gameset("world_port_service_2_price"))
        .map_or(600.0, |entry| entry.key_value as f64);
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let Some(world) = document.world.as_ref().filter(|world| world.valid()) else {
            return Ok::<_, ()>(false);
        };
        let unique = request.ship_list.iter().copied().collect::<BTreeSet<_>>();
        if unique.is_empty()
            || unique.len() != request.ship_list.len()
            || request
                .ship_list
                .iter()
                .any(|id| !world.ship_ids.contains(id))
        {
            return Ok(false);
        }
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, document);
        let levels = world
            .ship_ids
            .iter()
            .filter_map(|id| {
                let bytes = roster.ship_bytes(*id)?;
                let ship = proto::Shipinfo::decode(bytes.as_slice()).ok()?;
                Some((*id, ship.level))
            })
            .collect::<BTreeMap<_, _>>();
        let cost = repair_cost(
            world,
            &request.ship_list,
            &levels,
            &rates,
            &prices,
            (&broken_rates, broken_price),
        );
        let world = document.world.as_mut().unwrap();
        let money = world
            .world_items
            .get(&REPAIR_MONEY_ID)
            .copied()
            .unwrap_or(0);
        if money < cost {
            return Ok(false);
        }
        if cost > 0 {
            world.world_items.insert(REPAIR_MONEY_ID, money - cost);
        }
        for id in &request.ship_list {
            world.ship_hp.insert(*id, 10000);
            world.broken_ships.remove(id);
        }
        Ok(true)
    })?;
    Some(proto::Sc33408 {
        result: u32::from(!matches!(result, Ok(true))),
    })
}

pub fn redeploy(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs33409,
) -> Option<proto::Sc33410> {
    let mut response = proto::Sc33410 {
        result: 1,
        group_list: Vec::new(),
    };
    let state = ctx.player_state?;
    let outcome = state.write(Some(commander.0), |document| {
        let Some(world) = document.world.as_mut().filter(|world| world.valid()) else {
            return Ok::<_, ()>(false);
        };
        if request.elite_fleet_list.is_empty() || request.elite_fleet_list.len() > 8 {
            return Ok(false);
        }
        let mut seen_ships = BTreeSet::new();
        for fleet in &request.elite_fleet_list {
            if fleet.ship_id_list.is_empty()
                || fleet.ship_id_list.len() > 6
                || fleet
                    .ship_id_list
                    .iter()
                    .any(|id| !world.ship_ids.contains(id) || !seen_ships.insert(*id))
            {
                return Ok(false);
            }
        }
        let now = ctx.clock.unix_seconds();
        let order = super::state::ORDER_REDEPLOY;
        let cost = super::state::order_cost(
            ctx.gamedata,
            "world_fleet_redeploy_cost",
            [100, 86_400],
            now,
            world.order_times.get(&order).copied().unwrap_or(0),
        );
        if !world.spend_action_power(cost) {
            return Ok(false);
        }
        world.order_times.insert(order, now);
        world.submarine_support = false;
        world.world_fleets.clear();
        world.fleet_positions.clear();
        world.fleet_commanders.clear();
        world.salvage.clear();
        world.active_fleet = 1;
        for (index, fleet) in request.elite_fleet_list.iter().enumerate() {
            if fleet.commanders.len() > 2 {
                return Err(());
            }
            let id = u32::try_from(index + 1).map_err(|_| ())?;
            world.world_fleets.insert(id, fleet.ship_id_list.clone());
            world.fleet_positions.insert(id, (world.row, world.column));
            world.fleet_commanders.insert(
                id,
                fleet
                    .commanders
                    .iter()
                    .filter(|cat| cat.id != 0)
                    .map(|cat| (cat.pos, cat.id))
                    .collect(),
            );
        }
        response.group_list = world.info().group_list;
        Ok(true)
    })?;
    if matches!(outcome, Ok(true)) {
        response.result = 0;
    } else {
        response.group_list.clear();
    }
    Some(response)
}

fn fill_daily_offer(
    world: &mut crate::world::state::WorldProgress,
    now: u32,
    seed: u64,
    gamedata: Option<&crate::player::gamedata::GameData>,
) -> u32 {
    if world.daily_task_refresh <= now {
        let mut candidates = DAILY_TASK_POOL
            .iter()
            .copied()
            .filter(|id| !world.daily_task_ids.contains(id))
            .filter(|id| {
                gamedata
                    .and_then(|data| data.world_task(*id))
                    .and_then(|row| number(row, "server_type"))
                    .is_some_and(|kind| matches!(kind, 1 | 3))
            })
            .filter(|id| {
                !world
                    .tasks
                    .iter()
                    .any(|task| task.id == *id && task.submit_time == 0)
            })
            .collect::<Vec<_>>();
        let mut random = seed;
        for index in (1..candidates.len()).rev() {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            candidates.swap(index, (random as usize) % (index + 1));
        }
        world.daily_task_ids.extend(
            candidates
                .into_iter()
                .take(daily_task_count(now).min(DAILY_TASK_LIMIT - world.daily_task_ids.len())),
        );
        world.daily_task_refresh = next_server_midnight(now);
    }
    world.daily_task_refresh
}

pub fn daily_tasks(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs33413,
) -> Option<proto::Sc33414> {
    let now = ctx.clock.unix_seconds();
    let mut response = proto::Sc33414 {
        result: 1,
        task_list: Vec::new(),
        next_refresh_time: next_server_midnight(now),
    };
    if request.r#type != 0 {
        return Some(response);
    }
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let Some(world) = document.world.as_mut().filter(|world| world.valid()) else {
            return Ok::<_, ()>(false);
        };
        response.next_refresh_time = fill_daily_offer(
            world,
            now,
            u64::from(now / DAILY_RESET_SECONDS) ^ u64::from(commander.0),
            ctx.gamedata,
        );
        response.task_list = world.daily_task_ids.clone();
        Ok(true)
    })?;
    if matches!(result, Ok(true)) {
        response.result = 0;
    }
    Some(response)
}

pub fn trigger_daily_tasks(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs33415,
) -> Option<proto::Sc33416> {
    let mut response = proto::Sc33416 {
        result: 1,
        task_list: Vec::new(),
    };
    let state = ctx.player_state?;
    let now = ctx.clock.unix_seconds();
    let result = state.write(Some(commander.0), |document| {
        let Some(world) = document.world.as_mut().filter(|world| world.valid()) else {
            return Ok::<_, ()>(false);
        };
        fill_daily_offer(
            world,
            now,
            u64::from(now / DAILY_RESET_SECONDS) ^ u64::from(commander.0),
            ctx.gamedata,
        );
        let mut result_code = 1;
        for id in request.task_list {
            if !world.daily_task_ids.contains(&id) {
                continue;
            }
            if world
                .tasks
                .iter()
                .any(|task| task.id == id && task.submit_time == 0)
            {
                result_code = 20;
                continue;
            }
            if world
                .tasks
                .iter()
                .filter(|task| task.submit_time == 0)
                .count()
                >= ACTIVE_TASK_LIMIT
            {
                result_code = 6;
                break;
            }
            let Some(config) = ctx.gamedata.and_then(|data| data.world_task(id)) else {
                continue;
            };
            if world.tasks.len() >= super::tasks::WORLD_TASK_LIMIT {
                let Some(index) = world.tasks.iter().position(|task| task.submit_time != 0) else {
                    result_code = 6;
                    break;
                };
                world.tasks.remove(index);
            }
            if number(config, "complete_condition") == Some(8)
                && let Some(effect) = config["complete_parameter"][0].as_u64()
            {
                world.world_task_events.remove(&(effect as u32));
            }
            let progress = super::tasks::task_progress(world, config);
            let task = crate::world::tasks::WorldTask {
                id,
                progress,
                accept_time: now,
                submit_time: 0,
                event_map_id: world.map_id,
            };
            world.daily_task_ids.retain(|daily_id| *daily_id != id);
            response.task_list.push(task_info(&task));
            world.tasks.push(task);
            world.world_task_acceptances.insert(id);
        }
        if let Some(data) = ctx.gamedata {
            super::tasks::refresh_progress(world, data);
        }
        if response.task_list.is_empty() {
            response.result = result_code;
            Ok(false)
        } else {
            response.result = 0;
            Ok(true)
        }
    })?;
    if !matches!(result, Ok(true)) && response.result == 1 {
        response.task_list.clear();
    }
    Some(response)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repair_cost_uses_fleet_level_and_hp_brackets() {
        let mut world = crate::world::state::WorldProgress {
            ship_ids: vec![1, 2],
            ..Default::default()
        };
        world.world_fleets.insert(1, vec![1, 2]);
        world.ship_hp.insert(1, 4000);
        world.ship_hp.insert(2, 8000);
        let levels = BTreeMap::from([(1, 100), (2, 120)]);
        assert_eq!(
            repair_cost(
                &world,
                &[1, 2],
                &levels,
                &REPAIR_RATES,
                &REPAIR_PRICES,
                (&REPAIR_RATES, 600.0)
            ),
            300
        );
        world.ship_hp.insert(1, 10000);
        assert_eq!(
            repair_cost(
                &world,
                &[1],
                &levels,
                &REPAIR_RATES,
                &REPAIR_PRICES,
                (&REPAIR_RATES, 600.0)
            ),
            0
        );
    }

    #[test]
    fn daily_reset_uses_server_midnight() {
        let at_utc_midnight = 1_800_000_000;
        let refresh = next_server_midnight(at_utc_midnight);
        assert!(refresh > at_utc_midnight);
        assert_eq!(
            (refresh + DAILY_RESET_OFFSET_SECONDS) % DAILY_RESET_SECONDS,
            0
        );
        assert!(refresh - at_utc_midnight <= DAILY_RESET_SECONDS);
    }

    #[test]
    fn daily_offer_count_follows_server_weekday_setting() {
        let sunday = 3 * DAILY_RESET_SECONDS - DAILY_RESET_OFFSET_SECONDS;
        let saturday = 2 * DAILY_RESET_SECONDS - DAILY_RESET_OFFSET_SECONDS;
        let monday = 4 * DAILY_RESET_SECONDS - DAILY_RESET_OFFSET_SECONDS;
        assert_eq!(daily_task_count(sunday), 6);
        assert_eq!(daily_task_count(saturday), 6);
        assert_eq!(daily_task_count(monday), 5);
    }
}
