use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::PlayerDocument,
    proto,
};
use prost::Message;
use serde_json::Value;

const RESULT_OK: u32 = 0;
const RESULT_FAILED: u32 = 1;
const GEM_CURRENCY: u32 = 4;
const DORM_CURRENCY: u32 = 6;
const SETTLEMENT_INTERVAL_SECONDS: u32 = 15 * 60;
const FOOD_PER_SHIP_TICK: u32 = 1;
const SHIP_EXP_PER_TICK: u32 = 30;

pub struct BuyFurniture;
impl Packet for BuyFurniture {
    const REQUEST: u16 = 19006;
    const RESPONSE: u16 = 19007;
    type Request = proto::Cs19006;
    type Response = proto::Sc19007;
}

pub struct ShipExp;
impl Packet for ShipExp {
    const REQUEST: u16 = 19026;
    const RESPONSE: u16 = 19027;
    type Request = proto::Cs19026;
    type Response = proto::Sc19027;
}

pub struct Oss;
impl Packet for Oss {
    const REQUEST: u16 = 19103;
    const RESPONSE: u16 = 19104;
    type Request = proto::Cs19103;
    type Response = proto::Sc19104;
}

pub(crate) fn read_dorm(ctx: &Ctx<'_>, doc: &PlayerDocument) -> Option<proto::Sc19001> {
    if let Some(state) = &doc.backyard {
        if !state.valid() {
            return None;
        }
        proto::Sc19001::decode(state.snapshot.as_slice()).ok()
    } else {
        proto::Sc19001::decode(ctx.snapshot?.payload(19001)?).ok()
    }
}

pub(crate) fn save_dorm(doc: &mut PlayerDocument, dorm: &proto::Sc19001) {
    doc.backyard = Some(crate::backyard::ops::BackyardState {
        snapshot: dorm.encode_to_vec(),
        ship_intimacy: doc
            .backyard
            .as_ref()
            .map(|state| state.ship_intimacy.clone())
            .unwrap_or_default(),
    });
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

fn region_offset(region: &str) -> i64 {
    match region {
        "JP" | "KR" => 9 * 60 * 60,
        "CN" | "TW" => 8 * 60 * 60,
        "EN" => -7 * 60 * 60,
        _ => 0,
    }
}

fn civil_days(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month = month + if month > 2 { -3 } else { 9 };
    let day_of_year = (153 * month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146097 + day_of_era - 719468
}

fn point_time(value: &Value, offset: i64) -> Option<i64> {
    let date = value.as_array()?;
    let (ymd, hms) = (date.first()?.as_array()?, date.get(1)?.as_array()?);
    let part = |values: &[Value], index: usize| -> Option<i64> {
        i64::try_from(values.get(index)?.as_u64()?).ok()
    };
    let year = part(ymd, 0)?;
    let month = part(ymd, 1)?;
    let day = part(ymd, 2)?;
    let hour = part(hms, 0)?;
    let minute = part(hms, 1)?;
    let second = part(hms, 2)?;
    Some(civil_days(year, month, day) * 86400 + hour * 3600 + minute * 60 + second - offset)
}

fn window_open(value: Option<&Value>, now: u32, offset: i64) -> bool {
    let Some(value) = value else {
        return true;
    };
    if let Some(value) = value.as_str() {
        return value == "always";
    }
    let Some(window) = value.as_array() else {
        return false;
    };
    let window = if window.first().is_some_and(Value::is_string) {
        &window[1..]
    } else {
        window.as_slice()
    };
    if window.len() < 2 {
        return false;
    }
    let (Some(start), Some(end)) = (
        point_time(&window[0], offset),
        point_time(&window[1], offset),
    ) else {
        return false;
    };
    let now = i64::from(now);
    start <= now && now <= end
}

fn price(row: &Value, currency: u32, now: u32, region: &str) -> Option<u64> {
    if row
        .get("not_for_sale")
        .and_then(Value::as_u64)
        .unwrap_or_default()
        != 0
        || !window_open(row.get("time"), now, region_offset(region))
    {
        return None;
    }
    let collaboration = row.get("collaboration_furniture_time");
    if collaboration
        .is_some_and(|value| value != "" && value != row.get("time").unwrap_or(&Value::Null))
    {
        return None;
    }
    let key = match currency {
        GEM_CURRENCY => "gem_price",
        DORM_CURRENCY => "dorm_icon_price",
        _ => return None,
    };
    let base = row.get(key)?.as_u64()?;
    if base == 0 {
        return None;
    }
    let discount = row
        .get("discount")
        .and_then(Value::as_u64)
        .unwrap_or_default();
    let discounted =
        if discount > 0 && window_open(row.get("discount_time"), now, region_offset(region)) {
            base.saturating_mul(100u64.saturating_sub(discount)) / 100
        } else {
            base
        };
    Some(discounted.max(1))
}

pub fn buy_furniture(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19006,
) -> Option<proto::Sc19007> {
    let failed = || proto::Sc19007 {
        result: RESULT_FAILED,
    };
    let (Some(state), Some(snapshot), Some(data)) = (ctx.player_state, ctx.snapshot, ctx.gamedata)
    else {
        return Some(failed());
    };
    let Some(inventory) = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)
    else {
        return Some(failed());
    };
    if request.furniture_id.is_empty() || request.furniture_id.len() > 100 {
        return Some(failed());
    }
    let region = state.read(Some(commander.0), |doc| doc.region.clone())?;
    let now = ctx.clock.unix_seconds();
    let Some(total) = request.furniture_id.iter().try_fold(0u64, |total, id| {
        let row = data.furniture_shop.get(id)?;
        total.checked_add(price(row, request.currency, now, &region)?)
    }) else {
        return Some(failed());
    };
    let result = state.write(Some(commander.0), |doc| {
        let spent = inventory.spend(
            doc.inventory
                .as_ref()
                .unwrap_or(&crate::inventory::ledger::Ledger::default()),
            &[Cost {
                kind: DropKind::Resource,
                id: request.currency,
                count: total,
            }],
        );
        let Ok(ledger) = spent else {
            return Ok::<u32, ()>(RESULT_FAILED);
        };
        let Some(mut dorm) = read_dorm(ctx, doc) else {
            return Ok(RESULT_FAILED);
        };
        for id in &request.furniture_id {
            if let Some(existing) = dorm
                .furniture_id_list
                .iter_mut()
                .find(|item| item.id == *id)
            {
                existing.count = existing.count.saturating_add(1);
            } else {
                dorm.furniture_id_list.push(proto::Furnitureinfo {
                    id: *id,
                    count: 1,
                    get_time: Some(ctx.clock.unix_seconds()),
                });
            }
        }
        doc.inventory = Some(ledger);
        save_dorm(doc, &dorm);
        Ok(RESULT_OK)
    });
    Some(proto::Sc19007 {
        result: result.and_then(|value| value.ok()).unwrap_or(RESULT_FAILED),
    })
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

pub fn oss(
    _ctx: &Ctx<'_>,
    _commander: Commander,
    request: proto::Cs19103,
) -> Option<proto::Sc19104> {
    let access_id = std::env::var("SHOKAKU_OSS_ACCESS_ID").unwrap_or_default();
    let access_secret = std::env::var("SHOKAKU_OSS_ACCESS_SECRET").unwrap_or_default();
    let security_token = std::env::var("SHOKAKU_OSS_SECURITY_TOKEN").unwrap_or_default();
    let expire_time = std::env::var("SHOKAKU_OSS_EXPIRE_TIME")
        .ok()
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or_default();
    let ready = request.typ == 0;
    Some(proto::Sc19104 {
        result: if ready { RESULT_OK } else { RESULT_FAILED },
        access_id,
        access_secret,
        expire_time,
        security_token,
    })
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

    #[test]
    fn furniture_price_uses_requested_currency() {
        let row = serde_json::json!({"gem_price": 30, "dorm_icon_price": 40});
        assert_eq!(price(&row, GEM_CURRENCY, 0, "JP"), Some(30));
        assert_eq!(price(&row, DORM_CURRENCY, 0, "JP"), Some(40));
        assert_eq!(price(&row, 1, 0, "JP"), None);
    }

    #[test]
    fn furniture_price_applies_server_time_discount_window() {
        let row = serde_json::json!({
            "gem_price": 100,
            "discount": 20,
            "discount_time": [[[1970, 1, 1], [9, 0, 0]], [[1970, 1, 1], [10, 0, 0]]],
            "time": "always"
        });
        assert_eq!(price(&row, GEM_CURRENCY, 0, "JP"), Some(80));
        assert_eq!(price(&row, GEM_CURRENCY, 0, "CN"), Some(100));
    }
}
