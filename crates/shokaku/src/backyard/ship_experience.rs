use super::dorm_snapshot::{read_dorm, save_dorm};
use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::PlayerDocument,
    proto,
};
use prost::Message;
use serde_json::Value;

const SETTLEMENT_INTERVAL_SECONDS: u32 = 15 * 60;
const FOOD_PER_SHIP_TICK: u32 = 1;
const SHIP_EXP_PER_TICK: u32 = 30;
pub struct ShipExp;
impl Packet for ShipExp {
    const REQUEST: u16 = 19026;
    const RESPONSE: u16 = 19027;
    type Request = proto::Cs19026;
    type Response = proto::Sc19027;
}
fn settlement(dorm: &proto::Sc19001, now: u32) -> (u32, u32, u32) {
    let ship_count = dorm.ship_list.iter().filter(|ship| ship.floor == 1).count() as u32;
    let elapsed = now.saturating_sub(dorm.load_time);
    let ticks = elapsed / SETTLEMENT_INTERVAL_SECONDS;
    let per_tick_food = ship_count.saturating_mul(FOOD_PER_SHIP_TICK);
    let fed_ticks = ticks.min(dorm.food.checked_div(per_tick_food).unwrap_or_default());
    (
        fed_ticks.saturating_mul(SHIP_EXP_PER_TICK),
        fed_ticks.saturating_mul(per_tick_food),
        now.saturating_add(SETTLEMENT_INTERVAL_SECONDS - elapsed % SETTLEMENT_INTERVAL_SECONDS),
    )
}

pub(super) fn settlement_interval(ctx: &Ctx<'_>, level: u32) -> u32 {
    ctx.gamedata
        .and_then(|data| data.backyard_config("dorm_data_template", level))
        .and_then(configured_interval)
        .unwrap_or(SETTLEMENT_INTERVAL_SECONDS)
}

fn configured_interval(level: &Value) -> Option<u32> {
    u32::try_from(level.get("time")?.as_u64()?)
        .ok()
        .filter(|period| *period != 0)
}

pub(super) fn settlement_for(
    ctx: &Ctx<'_>,
    dorm: &proto::Sc19001,
    now: u32,
) -> (u32, u32, u32, u32) {
    if let Some(configured) = ctx
        .gamedata
        .and_then(|data| configured_settlement_reward(data, dorm, now, snapshot_level(ctx)))
    {
        return configured;
    }
    let (exp, food, next_timestamp) = settlement(dorm, now);
    (
        exp,
        food,
        next_timestamp.saturating_sub(SETTLEMENT_INTERVAL_SECONDS),
        next_timestamp,
    )
}

fn snapshot_level(ctx: &Ctx<'_>) -> u32 {
    ctx.snapshot
        .and_then(|snapshot| snapshot.payload(11003))
        .and_then(|payload| proto::Sc11003::decode(payload).ok())
        .map(|profile| profile.level)
        .unwrap_or(1)
}

fn configured_settlement_reward(
    gamedata: &crate::player::gamedata::GameData,
    dorm: &proto::Sc19001,
    now: u32,
    commander_level: u32,
) -> Option<(u32, u32, u32, u32)> {
    let level = gamedata.backyard_config("dorm_data_template", dorm.lv)?;
    let period = configured_interval(level)?;
    let start = if dorm.load_time == 0 {
        now
    } else {
        dorm.load_time
    };
    let elapsed = now.saturating_sub(start);
    let ticks = u64::from(elapsed / period);
    let load_time = start.saturating_add((elapsed / period) * period);
    let next_timestamp = load_time.saturating_add(period);
    let training_ships = dorm.ship_list.iter().filter(|ship| ship.floor == 1).count();
    if training_ships == 0 || ticks == 0 {
        return Some((0, 0, load_time, next_timestamp));
    }
    let ratio = |name: &str| {
        gamedata.gameset_number(&format!("dorm_{name}_ratio_by_{}", training_ships.min(6)))
    };
    let (
        Some(exp_ratio),
        Some(food_ratio),
        Some(exp_base),
        Some(comfort_degree),
        Some(limit_base),
        Some(limit_by_level),
        Some(level_exp),
        Some(level_consume),
    ) = (
        ratio("exp"),
        ratio("food"),
        gamedata.gameset_number("dorm_exp_base"),
        gamedata.gameset_number("dorm_exp_ratio_comfort_degree"),
        gamedata.gameset_number("dorm_exp_once_limit_base"),
        gamedata.gameset_number("dorm_exp_once_limit_by_level"),
        level
            .get("exp")
            .and_then(Value::as_u64)
            .and_then(|value| u32::try_from(value).ok()),
        level
            .get("consume")
            .and_then(Value::as_u64)
            .and_then(|value| u32::try_from(value).ok()),
    )
    else {
        return None;
    };
    let food_per_tick = u64::from(food_ratio) * u64::from(level_consume) / 100;
    let fed_ticks = u64::from(dorm.food)
        .checked_div(food_per_tick)
        .map(|available_ticks| ticks.min(available_ticks))
        .unwrap_or(ticks);
    let comfort = dorm_comfort(gamedata, dorm, level);
    let scaled_level_exp = f64::from(level_exp) * f64::from(comfort)
        / f64::from(comfort.saturating_add(comfort_degree).max(1));
    let exp_per_tick = f64::from(exp_ratio) / 100.0
        * (f64::from(exp_base) + scaled_level_exp)
        * (1.0 + 0.05 * f64::from(commander_level));
    let cap = limit_base.saturating_add(limit_by_level.saturating_mul(commander_level));
    let exp = (exp_per_tick * fed_ticks as f64)
        .floor()
        .max(0.0)
        .min(f64::from(cap)) as u32;
    let food = fed_ticks
        .saturating_mul(food_per_tick)
        .min(u64::from(dorm.food)) as u32;
    Some((exp, food, load_time, next_timestamp))
}

fn dorm_comfort(
    gamedata: &crate::player::gamedata::GameData,
    dorm: &proto::Sc19001,
    level: &Value,
) -> u32 {
    let groups = [1, 2, 3, 4, 5, 6, 7, 2, 2, 6, 2, 2, 2, 2, 2, 2];
    let mut comfort_by_group = std::collections::BTreeMap::<u32, Vec<u32>>::new();
    for owned in &dorm.furniture_id_list {
        let Some(config) = gamedata.backyard_config("furniture_data_template", owned.id) else {
            continue;
        };
        let kind = config.get("type").and_then(Value::as_u64).unwrap_or(2) as usize;
        let group = groups.get(kind.saturating_sub(1)).copied().unwrap_or(2);
        let comfort = config
            .get("comfortable")
            .and_then(Value::as_u64)
            .unwrap_or(0) as u32;
        let values = comfort_by_group.entry(group).or_default();
        values.extend(std::iter::repeat_n(comfort, owned.count.min(512) as usize));
    }
    let mut comfort = level
        .get("comfortable")
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;
    if dorm.floor_num >= 2 {
        comfort = comfort.saturating_add(20);
    }
    if let Some(entries) = level.get("comfortable_count").and_then(Value::as_array) {
        for entry in entries {
            let Some(values) = entry.as_array() else {
                continue;
            };
            let group = values.first().and_then(Value::as_u64).unwrap_or(0) as u32;
            let count = values.get(1).and_then(Value::as_u64).unwrap_or(0) as usize;
            if let Some(values) = comfort_by_group.get_mut(&group) {
                values.sort_unstable_by(|left, right| right.cmp(left));
                comfort = comfort.saturating_add(values.iter().take(count).copied().sum());
            }
        }
    }
    comfort
}

pub(super) fn award_exp(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    ship_id: u32,
    exp: u32,
) -> Result<u32, ()> {
    use crate::fleet::naval_academy::{add_ship_exp, ship_from_document};
    if exp == 0
        || doc.retired_ships.contains(&ship_id)
        || doc.ship_advancement_removed.contains(&ship_id)
    {
        return Ok(0);
    }
    let mut ship = ship_from_document(ctx, doc, ship_id).ok_or(())?;
    if let Some(&max_level) = doc.ship_max_level_updates.get(&ship_id) {
        ship.max_level = max_level;
    }
    if ship.level >= ship.max_level {
        return Ok(0);
    }
    if let Some(data) = ctx.gamedata {
        add_ship_exp(&mut ship, exp, data).ok_or(())?;
        if ship.level == ship.max_level {
            ship.exp = 0;
        }
    } else {
        ship.exp = ship.exp.checked_add(exp).ok_or(())?;
    }
    doc.academy
        .get_or_insert_with(Default::default)
        .ship_updates
        .insert(ship_id, ship.encode_to_vec());
    Ok(exp)
}
pub fn ship_exp(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19026,
) -> Option<proto::Sc19027> {
    if request.r#type != 0 {
        return Some(proto::Sc19027 {
            exp: 0,
            food: 0,
            next_timestamp: ctx
                .clock
                .unix_seconds()
                .saturating_add(SETTLEMENT_INTERVAL_SECONDS),
        });
    }
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let Some(mut dorm) = read_dorm(ctx, doc) else {
            return Ok::<_, ()>(None);
        };
        let (exp, food, load_time, next_timestamp) = settlement_for(ctx, &dorm, now);
        for ship in dorm.ship_list.iter().filter(|ship| ship.floor == 1) {
            award_exp(ctx, doc, ship.id, exp)?;
        }
        dorm.food = dorm.food.saturating_sub(food);
        dorm.load_time = load_time;
        dorm.load_exp = exp;
        dorm.load_food = food;
        dorm.next_timestamp = next_timestamp;
        save_dorm(doc, &dorm);
        Ok(Some(proto::Sc19027 {
            exp,
            food,
            next_timestamp,
        }))
    });
    Some(
        result
            .and_then(|value| value.ok())
            .flatten()
            .unwrap_or(proto::Sc19027 {
                exp: 0,
                food: 0,
                next_timestamp: now.saturating_add(SETTLEMENT_INTERVAL_SECONDS),
            }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settlement_caps_food_and_uses_injected_time() {
        let now = 30 * 60;
        let mut dorm = proto::Sc19001 {
            food: 2,
            load_time: 0,
            ..Default::default()
        };
        dorm.ship_list.push(proto::ShipinfoInDorm {
            floor: 1,
            ..Default::default()
        });
        assert_eq!(
            settlement(&dorm, now),
            (60, 2, now + SETTLEMENT_INTERVAL_SECONDS)
        );
    }
}
