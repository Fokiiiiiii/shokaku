use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory, InventoryError},
    network::router::{Commander, Ctx, Reply},
    player::{document::PlayerDocument, gamedata::GameData, store::StoreError},
    proto,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct NormalShopState {
    pub purchases: BTreeMap<u32, (i64, u32)>,
    pub groups: BTreeMap<u32, (i64, u32)>,
    pub capacities: BTreeMap<u32, u32>,
    pub facilities: BTreeMap<u32, (u32, u32)>,
    pub rental_skins: BTreeMap<u32, u32>,
}

const INVALID: u32 = 1;
const INSUFFICIENT: u32 = 2;
const LIMIT: u32 = 3;
const CLOSED: u32 = 4400;
const UNSUPPORTED: u32 = 500;
const OIL_COUNT: u32 = 13;
const DORM_UPGRADE: u32 = 50011;

pub(super) fn amount(value: &Value) -> u32 {
    value.as_u64().and_then(|n| n.try_into().ok()).unwrap_or(0)
}

pub(super) fn entry(value: &Value, index: usize) -> &Value {
    value
        .get(index)
        .or_else(|| value.get((index + 1).to_string()))
        .unwrap_or(&Value::Null)
}

pub(super) fn window(value: &Value, region: &str, now: u32) -> bool {
    value.as_str() == Some("always")
        || matches!(
            (
                crate::activity::permanent::timer_timestamp(entry(value, 0), region),
                crate::activity::permanent::timer_timestamp(entry(value, 1), region),
            ),
            (Some(start), Some(end)) if (start..=end).contains(&now)
        )
}

pub fn period(group_type: u32, region: &str, now: u32) -> i64 {
    match group_type {
        1 => super::charge::server_day(region, now),
        2 => crate::minigame::game_room_coin::week(now, region) as i64,
        3 => i64::from(crate::minigame::game_room_settlement::month(now, region)),
        _ => 0,
    }
}

pub fn count(counts: &BTreeMap<u32, (i64, u32)>, id: u32, period: i64) -> u32 {
    counts
        .get(&id)
        .filter(|(saved, _)| *saved == period)
        .map_or(0, |(_, count)| *count)
}

pub fn purchase(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: proto::Cs16001,
) -> Option<Reply<proto::Sc16002>> {
    if req.id == 0 || req.number == 0 {
        return None;
    }
    let response = |result, drop_list| Reply::from(proto::Sc16002 { result, drop_list });
    let Some(data) = ctx.gamedata else {
        return Some(response(INVALID, Vec::new()));
    };
    let Some(goods) = data.shop_template(req.id) else {
        return Some(response(INVALID, Vec::new()));
    };
    let snapshot = ctx.snapshot?;
    let player = proto::Sc11003::decode(snapshot.payload(11003)?).ok()?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let old = doc.support_shop.as_ref().map(|shop| {
            shop.ships
                .keys()
                .copied()
                .collect::<std::collections::BTreeSet<_>>()
        });
        let drops = transact(ctx, doc, &player, &inventory, goods, &req)?;
        let ships = doc
            .support_shop
            .iter()
            .flat_map(|shop| &shop.ships)
            .filter(|(id, _)| old.as_ref().is_none_or(|old| !old.contains(id)))
            .map(|(_, bytes)| proto::Shipinfo::decode(bytes.as_slice()).map_err(|_| INVALID))
            .collect::<Result<Vec<_>, _>>()?;
        Ok((drops, ships))
    })?;
    Some(match result {
        Ok((drops, ships)) => {
            let mut reply = response(0, drops);
            for batch in ships.chunks(20) {
                reply = reply.with_push(
                    12042,
                    &proto::Sc12042 {
                        ship_list: batch.to_vec(),
                    },
                );
            }
            reply
        }
        Err(StoreError::Rejected(result)) => response(result, Vec::new()),
        Err(StoreError::Persist(_)) => response(INVALID, Vec::new()),
    })
}

fn transact(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    player: &proto::Sc11003,
    inventory: &Inventory,
    goods: &Value,
    req: &proto::Cs16001,
) -> Result<Vec<proto::Dropinfo>, u32> {
    let now = ctx.clock.unix_seconds();
    let data = ctx.gamedata.ok_or(INVALID)?;
    let kind = amount(&goods["type"]);
    let food_without_window = goods.get("time").is_none()
        && kind == 2
        && data
            .item(amount(entry(&goods["effect_args"], 0)))
            .is_some_and(|item| item.usage.as_deref() == Some("usage_food"));
    if !food_without_window && !window(&goods["time"], &doc.region, now) {
        return Err(CLOSED);
    }
    let mut shop = doc.normal_shop.clone().unwrap_or_default();
    let effect = goods["effect_args"].as_str().unwrap_or("");
    let genre = goods["genre"].as_str().unwrap_or("");
    let level = doc
        .gm
        .as_ref()
        .and_then(|gm| gm.commander_level)
        .unwrap_or(player.level);
    let day = period(1, &doc.region, now);
    let group = amount(&goods["group"]);
    let group_limit = amount(&goods["group_limit"]);
    let group_period = period(amount(&goods["group_type"]), &doc.region, now);
    let group_count = count(&shop.groups, group, group_period)
        .checked_add(
            amount(&goods["group_buy_count"])
                .checked_mul(req.number)
                .ok_or(LIMIT)?,
        )
        .ok_or(LIMIT)?;
    if group != 0 && group_limit != 0 && group_count > group_limit {
        return Err(LIMIT);
    }
    let (key, key_period) = match genre {
        "buy_oil" => (OIL_COUNT, day),
        "backyard_upgrade" => (DORM_UPGRADE, 0),
        "shop_street_upgrade" => (10, day),
        "arena_shop" => (req.id, super::arena::current_purchase_period(ctx, doc)),
        "shopping_street" => (
            req.id,
            day * 32 + i64::from(count(&shop.purchases, 10, day)),
        ),
        _ => (req.id, group_period),
    };
    let mut bought = count(&shop.purchases, key, key_period);
    let mut dorm = if effect.starts_with("dorm_") {
        Some(crate::backyard::dorm_state::read_snapshot(ctx, doc).ok_or(INVALID)?)
    } else {
        None
    };
    let existing = match effect {
        "dorm_food_max" => dorm.as_ref().ok_or(INVALID)?.food_max_increase_count,
        "dorm_exp_pos" => dorm.as_ref().ok_or(INVALID)?.exp_pos,
        "dorm_floor" => dorm.as_ref().ok_or(INVALID)?.floor_num,
        "ship_bag_size" => player.ship_bag_max.saturating_add(capacity(&shop, 10)),
        "equip_bag_size" => player.equip_bag_max.saturating_add(capacity(&shop, 11)),
        "spweapon_bag_size" => {
            let bytes = ctx.snapshot.and_then(|s| s.payload(14001)).ok_or(INVALID)?;
            proto::Sc14001::decode(bytes)
                .map_err(|_| INVALID)?
                .spweapon_bag_size
                .saturating_add(capacity(&shop, 0))
        }
        "skill_room_pos" => {
            let bytes = ctx.snapshot.and_then(|s| s.payload(22001)).ok_or(INVALID)?;
            proto::Sc22001::decode(bytes)
                .map_err(|_| INVALID)?
                .skill_class_num
                .saturating_add(capacity(&shop, 9))
        }
        _ => bought,
    };
    if genre == "buy_oil" && !shop.purchases.contains_key(&key) {
        bought = player.buy_oil_count;
    }
    let limits = &goods["limit_args"];
    let check = |rule: &Value| {
        let a = amount(entry(rule, 1));
        let b = amount(entry(rule, 2));
        match entry(rule, 0).as_str() {
            Some("level") => level >= a,
            Some("dailycount" | "time") => bought.saturating_add(req.number) <= a,
            Some("count" | "number") => {
                let current = if genre == "buy_oil" { bought } else { existing };
                let step = if matches!(
                    effect,
                    "ship_bag_size" | "equip_bag_size" | "spweapon_bag_size"
                ) {
                    amount(&goods["num"])
                } else {
                    1
                };
                current >= a && current.saturating_add((req.number - 1).saturating_mul(step)) <= b
            }
            _ => true,
        }
    };
    if if entry(limits, 0).is_string() {
        !check(limits)
    } else {
        super::shop_config::sequence(limits)
            .into_iter()
            .any(|rule| !check(rule))
    } {
        return Err(LIMIT);
    }
    if matches!(genre, "arena_shop" | "shopping_street") && bought.saturating_add(req.number) > 1 {
        return Err(LIMIT);
    }
    if genre == "arena_shop"
        && !super::arena::stock_for_player(ctx, doc, Commander(doc.account_id)).is_some_and(
            |stock| {
                stock
                    .arena_shop_list
                    .iter()
                    .any(|row| row.shop_id == Some(req.id))
            },
        )
    {
        return Err(LIMIT);
    }
    let mut unit_price = goods["resource_num"].as_i64().ok_or(UNSUPPORTED)?;
    if unit_price == -1 {
        unit_price = i64::from(facility_upgrade(ctx, &mut shop, effect, req.number, level)?);
    }
    let mut total = u64::try_from(unit_price).map_err(|_| UNSUPPORTED)? * u64::from(req.number);
    if genre == "shopping_street" {
        let street = super::street::stock(ctx, doc, doc.account_id).ok_or(LIMIT)?;
        let stock = street
            .goods_list
            .iter()
            .find(|g| g.goods_id == req.id)
            .ok_or(LIMIT)?;
        total = (total * u64::from(stock.discount)).div_ceil(100);
    }
    let discount_time = &goods["discount_time"];
    if genre != "shopping_street"
        && (discount_time.as_array().is_some_and(Vec::is_empty)
            || window(discount_time, &doc.region, now))
    {
        total = (total * u64::from(100 - amount(&goods["discount"]).min(100))).div_ceil(100);
    }
    let mut ledger = doc.inventory.clone().unwrap_or_default();
    if total != 0 {
        ledger = inventory
            .spend(
                &ledger,
                &[Cost {
                    kind: DropKind::Resource,
                    id: amount(&goods["resource_type"]),
                    count: total,
                }],
            )
            .map_err(|error| match error {
                InventoryError::Insufficient { .. } => INSUFFICIENT,
                _ => INVALID,
            })?;
    }
    let n = if goods["num"].as_i64() == Some(-1) && genre == "buy_oil" {
        500 + 3 * level
    } else {
        amount(&goods["num"])
    };
    let quantity = n
        .checked_mul(req.number)
        .filter(|&n| n != 0)
        .ok_or(INVALID)?;
    let mut response = Vec::new();
    if kind == 0 {
        match effect {
            "dorm_food_max" => {
                let dorm = dorm.as_mut().ok_or(INVALID)?;
                dorm.food_max_increase =
                    dorm.food_max_increase.checked_add(quantity).ok_or(LIMIT)?;
                dorm.food_max_increase_count = dorm
                    .food_max_increase_count
                    .checked_add(req.number)
                    .ok_or(LIMIT)?;
            }
            "dorm_exp_pos" => {
                let dorm = dorm.as_mut().ok_or(INVALID)?;
                dorm.exp_pos = dorm
                    .exp_pos
                    .checked_add(quantity)
                    .filter(|&n| n <= 6)
                    .ok_or(LIMIT)?;
            }
            "dorm_floor" => {
                let dorm = dorm.as_mut().ok_or(INVALID)?;
                dorm.floor_num = dorm
                    .floor_num
                    .checked_add(quantity)
                    .filter(|&n| n <= 2)
                    .ok_or(LIMIT)?;
            }
            "ship_bag_size" => add_capacity(&mut shop, 10, quantity)?,
            "equip_bag_size" => add_capacity(&mut shop, 11, quantity)?,
            "commander_bag_size" => add_capacity(&mut shop, 30, quantity)?,
            "skill_room_pos" => add_capacity(&mut shop, 9, quantity)?,
            "spweapon_bag_size" => add_capacity(&mut shop, 0, quantity)?,
            "tradingport_level" | "oilfield_level" | "class_room_level" | "shop_street_level" => {}
            "shop_street_flash" if req.number == 1 => {
                let flash = 10;
                let next = count(&shop.purchases, flash, day)
                    .checked_add(1)
                    .ok_or(LIMIT)?;
                shop.purchases.insert(flash, (day, next));
            }
            _ => return Err(UNSUPPORTED),
        }
        if let Some(dorm) = dorm {
            crate::backyard::dorm_state::save_snapshot(doc, &dorm);
        }
    } else {
        let id = amount(entry(&goods["effect_args"], 0));
        if id == 0 {
            return Err(UNSUPPORTED);
        }
        if kind == 6 && genre == "skin_shop_timelimit" {
            let baseline = ctx
                .snapshot
                .and_then(|s| s.payload(12201))
                .and_then(|payload| proto::Sc12201::decode(payload).ok())
                .and_then(|skins| skins.skin_list.into_iter().find(|skin| skin.id == id));
            if baseline.as_ref().is_some_and(|skin| skin.time == 0)
                || doc
                    .gm
                    .as_ref()
                    .is_some_and(|state| state.skins.contains(&id))
                || ctx.grant.is_some_and(|grant| {
                    grant
                        .skins
                        .iter()
                        .any(|&(skin, time)| skin == id && time == 0)
                })
            {
                return Err(LIMIT);
            }
            let seconds = amount(&goods["time_second"])
                .checked_mul(req.number)
                .filter(|n| *n > 0)
                .ok_or(UNSUPPORTED)?;
            let base = shop
                .rental_skins
                .get(&id)
                .copied()
                .or_else(|| baseline.map(|skin| skin.time))
                .unwrap_or(0)
                .max(now);
            shop.rental_skins
                .insert(id, base.checked_add(seconds).ok_or(LIMIT)?);
        } else {
            let expand_pack = matches!(
                genre,
                "gift_package" | "gift_package_act" | "new_server_shop"
            );
            response = reward_list(
                data,
                match kind {
                    6 => 7,
                    20 if genre == "world_collection_task" => 12,
                    _ => kind,
                },
                id,
                quantity,
                expand_pack,
            )?;
            if kind == 32 {
                grant_apartment_invitation(
                    ctx,
                    doc,
                    &proto::Dropinfo {
                        r#type: 32,
                        id: req.id,
                        number: quantity,
                    },
                )?;
            } else {
                ledger = grant_rewards(ctx, doc, inventory, &ledger, &response)?;
            }
            if genre == "skin_shop" || kind == 32 {
                response.clear();
                shop.rental_skins.remove(&id);
            }
        }
    }
    if effect != "shop_street_flash" {
        shop.purchases.insert(
            key,
            (key_period, bought.checked_add(req.number).ok_or(LIMIT)?),
        );
    }
    if group != 0 {
        shop.groups.insert(group, (group_period, group_count));
    }
    doc.normal_shop = Some(shop);
    doc.inventory = Some(ledger);
    Ok(response)
}

pub fn capacity(shop: &NormalShopState, key: u32) -> u32 {
    shop.capacities.get(&key).copied().unwrap_or(0)
}

fn add_capacity(shop: &mut NormalShopState, key: u32, amount: u32) -> Result<(), u32> {
    let value = shop.capacities.entry(key).or_default();
    *value = value.checked_add(amount).ok_or(LIMIT)?;
    Ok(())
}

fn facility_upgrade(
    ctx: &Ctx<'_>,
    shop: &mut NormalShopState,
    effect: &str,
    count: u32,
    player_level: u32,
) -> Result<u32, u32> {
    let data = ctx.gamedata.ok_or(INVALID)?;
    let bytes = ctx.snapshot.and_then(|s| s.payload(22001)).ok_or(INVALID)?;
    let academy = proto::Sc22001::decode(bytes).map_err(|_| INVALID)?;
    let (key, table, start, start_finish) = match effect {
        "oilfield_level" => (
            1,
            "oilfield_template",
            academy.oil_well_level,
            academy.oil_well_lv_up_time,
        ),
        "tradingport_level" => (
            3,
            "tradingport_template",
            academy.gold_well_level,
            academy.gold_well_lv_up_time,
        ),
        "class_room_level" => (
            5,
            "class_upgrade_template",
            academy.class_lv,
            academy.class_lv_up_time,
        ),
        "shop_street_level" => (0, "", 1, 0),
        _ => return Err(UNSUPPORTED),
    };
    if count != 1 {
        return Err(LIMIT);
    }
    let now = ctx.clock.unix_seconds();
    let (level, finish) = shop
        .facilities
        .get(&key)
        .copied()
        .unwrap_or((start.max(1), start_finish));
    if finish > now {
        return Err(LIMIT);
    }
    let Some(row) = (if key == 0 {
        data.shopping_street(level)
    } else {
        data.world_config(table, level)
    }) else {
        return Err(LIMIT);
    };
    let price = entry(&row[if key == 0 { "lv_up_cost" } else { "use" }], 1)
        .as_u64()
        .and_then(|n| n.try_into().ok())
        .filter(|&n| n != 0)
        .ok_or(LIMIT)?;
    let next = level.checked_add(1).ok_or(LIMIT)?;
    let next_row = (if key == 0 {
        data.shopping_street(next)
    } else {
        data.world_config(table, next)
    })
    .ok_or(LIMIT)?;
    if player_level < amount(&next_row["user_level"]) {
        return Err(LIMIT);
    }
    let duration = amount(&row[if key == 0 { "lv_up_time" } else { "time" }]);
    shop.facilities
        .insert(key, (next, now.saturating_add(duration)));
    Ok(price)
}

fn reward_list(
    data: &GameData,
    kind: u32,
    id: u32,
    count: u32,
    package: bool,
) -> Result<Vec<proto::Dropinfo>, u32> {
    if kind == 2
        && let Some(item) = data.item(id)
        && (matches!(
            item.usage.as_deref(),
            Some("usgae_drop_template" | "usage_drop_template")
        ) || (package
            && matches!(
                item.usage.as_deref(),
                Some("usage_drop" | "usage_undefined")
            )))
    {
        return super::shop_config::sequence(item.display_icon.as_ref().ok_or(UNSUPPORTED)?)
            .into_iter()
            .map(|row| {
                let r#type = amount(entry(row, 0));
                let id = amount(entry(row, 1));
                let number = amount(entry(row, 2)).checked_mul(count).ok_or(INVALID)?;
                if r#type == 0 || id == 0 || number == 0 {
                    return Err(UNSUPPORTED);
                }
                Ok(proto::Dropinfo { r#type, id, number })
            })
            .collect::<Result<Vec<_>, _>>()
            .and_then(|drops| {
                if drops.is_empty() {
                    Err(UNSUPPORTED)
                } else {
                    Ok(drops)
                }
            });
    }
    Ok(vec![proto::Dropinfo {
        r#type: kind,
        id,
        number: count,
    }])
}

pub(super) fn grant_rewards(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    inventory: &Inventory,
    ledger: &crate::inventory::ledger::Ledger,
    rewards: &[proto::Dropinfo],
) -> Result<crate::inventory::ledger::Ledger, u32> {
    let mut drops = Vec::new();
    let data = ctx.gamedata.ok_or(INVALID)?;
    for award in rewards {
        let id = award.id;
        let count = award.number;
        match award.r#type {
            1 | 2 => drops.push(Drop {
                kind: DropKind::from_lua(award.r#type),
                id,
                count: u64::from(count),
            }),
            3 => {
                crate::ship::dockyard::adjust_equipment(doc, id, i64::from(count))
                    .ok_or(INVALID)?;
            }
            4 => {
                let roster =
                    crate::login::roster::Roster::new(ctx.snapshot.ok_or(INVALID)?, ctx.grant, doc);
                let mut next = roster
                    .owned_ids()
                    .iter()
                    .copied()
                    .max()
                    .unwrap_or(0)
                    .max(data.ship_template(id).ok_or(UNSUPPORTED)?.group_type);
                let support = doc.support_shop.get_or_insert_with(Default::default);
                for _ in 0..count.min(100) {
                    next = next.checked_add(1).ok_or(INVALID)?;
                    let ship =
                        super::protocols::build_ship(data, id, next, ctx.clock.unix_seconds())
                            .ok_or(UNSUPPORTED)?;
                    support.ships.insert(ship.id, ship.encode_to_vec());
                }
                if count > 100 {
                    return Err(LIMIT);
                }
            }
            5 => {
                let mut dorm =
                    crate::backyard::dorm_state::read_snapshot(ctx, doc).ok_or(INVALID)?;
                if let Some(row) = dorm.furniture_id_list.iter_mut().find(|row| row.id == id) {
                    row.count = row.count.checked_add(count).ok_or(INVALID)?;
                } else {
                    dorm.furniture_id_list.push(proto::Furnitureinfo {
                        id,
                        count,
                        get_time: Some(ctx.clock.unix_seconds()),
                    });
                }
                crate::backyard::dorm_state::save_snapshot(doc, &dorm);
            }
            7 => {
                let baseline = ctx
                    .snapshot
                    .and_then(|s| s.payload(12201))
                    .and_then(|payload| proto::Sc12201::decode(payload).ok());
                if count != 1
                    || baseline.is_some_and(|skins| {
                        skins
                            .skin_list
                            .iter()
                            .any(|skin| skin.id == id && skin.time == 0)
                    })
                {
                    return Err(LIMIT);
                }
                let owned = doc.gm.get_or_insert_with(Default::default);
                if !owned.skins.insert(id) {
                    return Err(LIMIT);
                }
            }
            9 => {
                let delta = doc.equipment_skin_deltas.entry(id).or_default();
                *delta = delta.checked_add(i64::from(count)).ok_or(INVALID)?;
            }
            25 => {
                let delta = doc.equipment_skin_deltas.entry(id).or_default();
                *delta = delta.checked_add(i64::from(count)).ok_or(INVALID)?;
            }
            8 => {
                let activity = data
                    .world_config("item_virtual_data_statistics", id)
                    .ok_or(UNSUPPORTED)?;
                let activity_id = amount(&activity["link_id"]);
                let active = ctx
                    .snapshot
                    .and_then(|s| s.payload(11200))
                    .and_then(|bytes| proto::Sc11200::decode(bytes).ok())
                    .is_some_and(|state| {
                        state.activity_list.iter().any(|entry| {
                            entry.id == activity_id && entry.stop_time > ctx.clock.unix_seconds()
                        })
                    });
                if !active {
                    return Err(CLOSED);
                }
                if amount(&activity["virtual_type"]) != 101 {
                    return Err(UNSUPPORTED);
                }
                let points = doc.shop_activity_points.entry(activity_id).or_default();
                *points = points.checked_add(count).ok_or(INVALID)?;
            }
            12 => {
                let world = doc
                    .world
                    .as_mut()
                    .filter(|world| world.map_id != 0)
                    .ok_or(LIMIT)?;
                let balance = world.world_items.entry(id).or_default();
                *balance = balance.checked_add(count).ok_or(INVALID)?;
            }
            26..=28 => grant_apartment(ctx, doc, award)?,
            29 => {
                if count != 1
                    || !doc
                        .dorm3d
                        .get_or_insert_with(Default::default)
                        .livingarea_covers
                        .insert(id)
                {
                    return Err(LIMIT);
                }
            }
            32 => grant_apartment_invitation(ctx, doc, award)?,
            _ => return Err(UNSUPPORTED),
        }
    }
    inventory.grant(ledger, &drops).map_err(|_| INVALID)
}

pub(super) fn owned_equipment_skin(ctx: &Ctx<'_>, doc: &PlayerDocument, id: u32) -> u64 {
    let base = ctx
        .snapshot
        .and_then(|snapshot| snapshot.payload(14101))
        .and_then(|payload| proto::Sc14101::decode(payload).ok())
        .and_then(|skins| {
            skins
                .equip_skin_list
                .into_iter()
                .find(|skin| skin.id == id)
                .map(|skin| i64::from(skin.count))
        })
        .unwrap_or(0);
    equipment_skin_count(
        base,
        doc.equipment_skin_deltas.get(&id).copied().unwrap_or(0),
    )
}

pub(super) fn quota_owned_count(
    ctx: &Ctx<'_>,
    doc: &PlayerDocument,
    inventory: &Inventory,
    kind: u32,
    id: u32,
) -> Option<u64> {
    match kind {
        3 => {
            let data = ctx.gamedata?;
            let equip_ids = data
                .equipment_templates
                .iter()
                .filter_map(|(&equip_id, row)| (amount(&row["group"]) == id).then_some(equip_id))
                .collect::<std::collections::BTreeSet<_>>();
            if equip_ids.is_empty() {
                return None;
            }
            let baseline = ctx
                .snapshot?
                .payload(14001)
                .and_then(|payload| proto::Sc14001::decode(payload).ok())?;
            let mut count = 0u64;
            for equip_id in equip_ids {
                let override_count = doc
                    .equipment
                    .as_ref()
                    .and_then(|state| state.counts.get(&equip_id).copied());
                let base = override_count.unwrap_or_else(|| {
                    baseline
                        .equip_list
                        .iter()
                        .find(|row| row.id == equip_id)
                        .map_or(0, |row| row.count)
                });
                let delta = doc
                    .equipment_inventory_deltas
                    .get(&equip_id)
                    .copied()
                    .unwrap_or(0);
                let owned = if override_count.is_some() {
                    u64::from(base)
                } else {
                    equipment_skin_count(i64::from(base), delta)
                };
                count = count.saturating_add(owned);
                count = count.saturating_add(
                    doc.ship_equipment
                        .values()
                        .flat_map(|slots| slots.values())
                        .filter(|&&equipped| equipped == equip_id)
                        .count() as u64,
                );
            }
            Some(count)
        }
        4 => {
            let data = ctx.gamedata?;
            let group = data
                .ship_template(id)
                .map_or(id, |template| template.group_type);
            let roster = crate::login::roster::Roster::new(ctx.snapshot?, ctx.grant, doc);
            Some(
                roster
                    .ships()
                    .filter(|ship| {
                        data.ship_template(ship.template_id)
                            .is_some_and(|template| template.group_type == group)
                    })
                    .count() as u64,
            )
        }
        5 => {
            let dorm = crate::backyard::dorm_state::read_snapshot(ctx, doc)?;
            Some(
                dorm.furniture_id_list
                    .iter()
                    .find(|furniture| furniture.id == id)
                    .map_or(0, |furniture| u64::from(furniture.count)),
            )
        }
        7 => {
            let baseline = ctx
                .snapshot?
                .payload(12201)
                .and_then(|payload| proto::Sc12201::decode(payload).ok())?;
            let now = ctx.clock.unix_seconds();
            Some(u64::from(
                doc.gm
                    .as_ref()
                    .is_some_and(|state| state.skins.contains(&id))
                    || baseline
                        .skin_list
                        .iter()
                        .any(|skin| skin.id == id && (skin.time == 0 || skin.time > now)),
            ))
        }
        25 => Some(owned_equipment_skin(ctx, doc, id)),
        1 | 2 => Some(
            inventory
                .effective(&doc.inventory.clone().unwrap_or_default())
                .balance(DropKind::from_lua(kind), id),
        ),
        _ => None,
    }
}

fn equipment_skin_count(base: i64, delta: i64) -> u64 {
    base.saturating_add(delta).max(0) as u64
}

fn grant_apartment(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    award: &proto::Dropinfo,
) -> Result<(), u32> {
    let baseline = ctx
        .snapshot
        .and_then(|snapshot| snapshot.payload(28000))
        .and_then(|payload| proto::Sc28000::decode(payload).ok())
        .unwrap_or_default();
    let state = doc.dorm3d.get_or_insert_with(Default::default);
    if award.r#type == 28 {
        let group = ctx
            .gamedata
            .and_then(|data| data.dorm3d("resource", award.id))
            .map(|row| amount(&row["ship_group"]))
            .filter(|id| *id != 0)
            .ok_or(UNSUPPORTED)?;
        let mut ship = state
            .ships
            .get(&group)
            .and_then(|bytes| proto::ApartmentShip::decode(bytes.as_slice()).ok())
            .or_else(|| {
                baseline
                    .ships
                    .into_iter()
                    .find(|ship| ship.ship_group == group)
            })
            .ok_or(LIMIT)?;
        if award.number != 1 || ship.skins.contains(&award.id) {
            return Err(LIMIT);
        }
        ship.skins.push(award.id);
        state.ships.insert(group, ship.encode_to_vec());
    } else if award.r#type == 27 {
        let row = state.gifts.entry(award.id).or_insert_with(|| {
            baseline
                .gifts
                .iter()
                .find(|row| row.gift_id == award.id)
                .map_or([0, 0], |row| [row.number, row.used_number])
        });
        row[0] = row[0].checked_add(award.number).ok_or(INVALID)?;
    } else {
        let cfg = ctx
            .gamedata
            .and_then(|data| data.dorm3d("furniture_template", award.id))
            .ok_or(UNSUPPORTED)?;
        let room_id = amount(&cfg["room_id"]);
        let mut room = state
            .rooms
            .get(&room_id)
            .and_then(|bytes| proto::ApartmentRoom::decode(bytes.as_slice()).ok())
            .or_else(|| baseline.rooms.into_iter().find(|room| room.id == room_id))
            .ok_or(LIMIT)?;
        if award.number != 1
            || room
                .furnitures
                .iter()
                .any(|entry| entry.furniture_id == award.id)
        {
            return Err(LIMIT);
        }
        room.furnitures.push(proto::ApartmentFurniture {
            furniture_id: award.id,
            slot_id: 0,
        });
        state.rooms.insert(room_id, room.encode_to_vec());
    }
    Ok(())
}

fn grant_apartment_invitation(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    award: &proto::Dropinfo,
) -> Result<(), u32> {
    let data = ctx.gamedata.ok_or(INVALID)?;
    let (room_id, group) = data
        .dorm3d_rows("rooms")
        .ok_or(UNSUPPORTED)?
        .iter()
        .find_map(|(&room_id, row)| {
            super::shop_config::sequence(&row["invite_cost"])
                .into_iter()
                .find(|pair| amount(entry(pair, 1)) == award.id)
                .map(|pair| (room_id, amount(entry(pair, 0))))
        })
        .ok_or(UNSUPPORTED)?;
    let baseline = ctx
        .snapshot
        .and_then(|s| s.payload(28000))
        .and_then(|bytes| proto::Sc28000::decode(bytes).ok())
        .unwrap_or_default();
    let state = doc.dorm3d.get_or_insert_with(Default::default);
    if !state.ships.contains_key(&group)
        && !baseline.ships.iter().any(|ship| ship.ship_group == group)
    {
        return Err(LIMIT);
    }
    let mut room = state
        .rooms
        .get(&room_id)
        .and_then(|bytes| proto::ApartmentRoom::decode(bytes.as_slice()).ok())
        .or_else(|| baseline.rooms.into_iter().find(|room| room.id == room_id))
        .ok_or(LIMIT)?;
    if award.number != 1 || room.ships.contains(&group) {
        return Err(LIMIT);
    }
    room.ships.push(group);
    state.rooms.insert(room_id, room.encode_to_vec());
    Ok(())
}

pub(crate) fn project(
    payload: &[u8],
    packet_id: u16,
    shop: &NormalShopState,
    region: &str,
    now: u32,
) -> Option<Vec<u8>> {
    if packet_id == 12201 && !shop.rental_skins.is_empty() {
        let mut message = proto::Sc12201::decode(payload).ok()?;
        for (&id, &time) in &shop.rental_skins {
            if time <= now {
                continue;
            }
            if let Some(row) = message.skin_list.iter_mut().find(|row| row.id == id) {
                if row.time != 0 {
                    row.time = row.time.max(time);
                }
            } else {
                message.skin_list.push(proto::Idtimeinfo { id, time });
            }
        }
        return Some(message.encode_to_vec());
    }
    let changes: &[(u32, u32)] = match packet_id {
        11003 => &[(10, 10), (11, 11), (30, 30)],
        14001 => &[(4, 0)],
        22001 => &[(9, 9)],
        _ => return Some(payload.to_vec()),
    };
    let mut message = crate::wire::WireMessage::parse(payload)?;
    for &(tag, key) in changes {
        let increase = capacity(shop, key);
        if increase != 0 {
            let original = message.last_varint(tag).unwrap_or(0);
            message.set_varint(tag, original.saturating_add(u64::from(increase)));
        }
    }
    if packet_id == 11003 && shop.purchases.contains_key(&OIL_COUNT) {
        let bought = count(&shop.purchases, OIL_COUNT, period(1, region, now));
        message.set_varint(18, u64::from(bought));
    }
    if packet_id == 22001 {
        for (&tag, &(level, finish)) in &shop.facilities {
            if tag != 0 {
                let pending = finish > now;
                message.set_varint(tag, u64::from(level - u32::from(pending)));
                message.set_varint(tag + 1, if pending { u64::from(finish) } else { 0 });
            }
        }
    }
    Some(message.encode())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        login::{Region, snapshot::Snapshot},
        network::router::FixedClock,
    };

    #[test]
    fn equipment_skin_quota_includes_persisted_grants_and_spends() {
        assert_eq!(equipment_skin_count(0, 1), 1);
        assert_eq!(equipment_skin_count(3, 2), 5);
        assert_eq!(equipment_skin_count(2, -1), 1);
        assert_eq!(equipment_skin_count(0, -1), 0);
        let projected = crate::inventory::ledger::project_equipment_skins(
            &proto::Sc14101::default().encode_to_vec(),
            &BTreeMap::from([(960011, 1)]),
        )
        .unwrap();
        let restored = proto::Sc14101::decode(projected.as_slice()).unwrap();
        assert_eq!(restored.equip_skin_list[0].id, 960011);
        assert_eq!(restored.equip_skin_list[0].count, 1);
    }

    #[test]
    fn jp_shop_catalog_against_state_copy() {
        let (Some(state_path), Some(snapshot_path), Some(data_path)) = (
            std::env::var_os("SHOKAKU_TEST_SHOP_STATE"),
            std::env::var_os("SHOKAKU_TEST_SHOP_SNAPSHOT")
                .or_else(|| std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE")),
            std::env::var_os("SHOKAKU_TEST_GAMEDATA"),
        ) else {
            return;
        };
        let baseline: PlayerDocument =
            serde_json::from_slice(&std::fs::read(state_path).unwrap()).unwrap();
        let snapshot = Snapshot::load(snapshot_path, Region::Jp, baseline.account_id).unwrap();
        let data = GameData::load(std::path::Path::new(&data_path)).unwrap();
        let ctx = Ctx {
            player_state: None,
            grant: None,
            snapshot: Some(&snapshot),
            gamedata: Some(&data),
            clock: &FixedClock(1_795_854_300),
        };
        let resources = snapshot.payload(11003).unwrap();
        let inventory = Inventory::from_login(resources, snapshot.payload(15001).unwrap()).unwrap();
        let player = proto::Sc11003::decode(resources).unwrap();
        let mut doc = baseline.clone();
        let before = inventory.effective(&doc.inventory.clone().unwrap_or_default());
        let drops = transact(
            &ctx,
            &mut doc,
            &player,
            &inventory,
            data.shop_template(50004).unwrap(),
            &proto::Cs16001 {
                id: 50004,
                number: 1,
            },
        )
        .unwrap();
        assert_eq!(
            drops,
            [proto::Dropinfo {
                r#type: 2,
                id: 50001,
                number: 1,
            }]
        );
        let after = inventory.effective(doc.inventory.as_ref().unwrap());
        assert_eq!(
            after.balance(DropKind::Item, 50001),
            before.balance(DropKind::Item, 50001) + 1
        );
        assert_eq!(
            before.balance(DropKind::Resource, 2),
            after.balance(DropKind::Resource, 2) + 10
        );
        let mut totals = BTreeMap::<u32, usize>::new();
        let mut unexpected = Vec::new();
        for (&id, row) in data.shop_templates() {
            let mut doc = baseline.clone();
            let result = transact(
                &ctx,
                &mut doc,
                &player,
                &inventory,
                row,
                &proto::Cs16001 { id, number: 1 },
            )
            .err()
            .unwrap_or_default();
            *totals.entry(result).or_default() += 1;
            if !matches!(result, 0 | INSUFFICIENT | LIMIT | CLOSED) {
                unexpected.push((id, amount(&row["type"]), result));
            }
        }
        unexpected.sort_unstable();
        eprintln!("shop results: {totals:?}");
        assert!(totals.values().sum::<usize>() > 2_000);
        assert!(totals.get(&0).copied().unwrap_or_default() > 0);
        let known = [(17, 0, UNSUPPORTED), (280102, 28, UNSUPPORTED)];
        eprintln!("known catalog gaps and unexpected results (id, type, result): {unexpected:?}");
        assert!(
            unexpected.iter().all(|row| known.contains(row)),
            "{unexpected:?}"
        );
    }
}

use crate::packet::Packet;

pub struct Purchase;
impl Packet for Purchase {
    const REQUEST: u16 = 16001;
    const RESPONSE: u16 = 16002;
    type Request = proto::Cs16001;
    type Response = proto::Sc16002;
}

#[cfg(test)]
mod regular_shop_purchase_tests {
    use super::*;

    #[test]
    fn regular_shop_expands_food_storage_and_grants_weekly_pack_once() {
        use crate::login::{Region, snapshot::Snapshot};
        use crate::player::{
            commander_lookup::AuthenticatedProfile, gamedata::GameData, state::PlayerState,
        };
        use prost::Message;
        let (Some(snapshot_path), Some(data_path)) = (
            std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE"),
            std::env::var_os("SHOKAKU_TEST_GAMEDATA"),
        ) else {
            return;
        };
        let snapshot = Snapshot::load(snapshot_path, Region::Jp, 190001).unwrap();
        let data = GameData::load(std::path::PathBuf::from(data_path)).unwrap();
        let root = std::env::temp_dir().join(format!("normal-shop-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("state.json");
        let profile = AuthenticatedProfile {
            account_id: 190001,
            commander_id: 190001,
            level: 10,
        };
        let open =
            || PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
        std::fs::write(&path, r#"{"region":"JP","account_id":190001,"commander_id":190001,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
        let state = open();
        let commander = Commander(190001);
        let inventory = Inventory::from_login(
            snapshot.payload(11003).unwrap(),
            snapshot.payload(15001).unwrap(),
        )
        .unwrap();
        let before = proto::Sc19001::decode(snapshot.payload(19001).unwrap()).unwrap();
        let starting_ledger = inventory
            .grant(
                &Default::default(),
                &[Drop {
                    kind: DropKind::Resource,
                    id: 14,
                    count: 1_000,
                }],
            )
            .unwrap();
        assert!(
            state
                .write(Some(commander.0), |doc| {
                    doc.backyard = Some(crate::backyard::dorm_state::BackyardState {
                        snapshot: proto::Sc19001 {
                            lv: 3,
                            floor_num: 1,
                            food_max_increase: 0,
                            food_max_increase_count: 0,
                            ..before.clone()
                        }
                        .encode_to_vec(),
                        ..Default::default()
                    });
                    doc.gm.get_or_insert_with(Default::default).commander_level = Some(10);
                    doc.inventory = Some(starting_ledger.clone());
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );
        let clock = crate::network::router::FixedClock(1_795_824_000);
        let ctx = Ctx {
            player_state: Some(&state),
            grant: None,
            snapshot: Some(&snapshot),
            gamedata: Some(&data),
            clock: &clock,
        };
        let buy = |id| {
            purchase(&ctx, commander, proto::Cs16001 { id, number: 1 })
                .unwrap()
                .response
        };
        assert_eq!(buy(5).result, 0);
        assert_eq!(buy(19).result, 0);
        assert_ne!(buy(19).result, 0);
        let pack = buy(60000);
        assert_eq!(pack.result, 0);
        assert!(
            pack.drop_list
                .iter()
                .any(|drop| drop.r#type == 1 && drop.id == 2 && drop.number == 4000)
        );
        assert_ne!(buy(60000).result, 0);
        drop(state);
        let state = open();
        state
            .read(Some(commander.0), |doc| {
                let saved =
                    proto::Sc19001::decode(doc.backyard.as_ref().unwrap().snapshot.as_slice())
                        .unwrap();
                assert_eq!(saved.floor_num, 2);
                assert_eq!(saved.food_max_increase, 2_000);
                assert_eq!(saved.food_max_increase_count, 1);
                let old = inventory.effective(&starting_ledger);
                let new = inventory.effective(doc.inventory.as_ref().unwrap());
                assert_eq!(
                    old.balance(DropKind::Resource, 14) - new.balance(DropKind::Resource, 14),
                    600
                );
                assert_eq!(
                    new.balance(DropKind::Resource, 2) - old.balance(DropKind::Resource, 2),
                    4_000
                );
            })
            .unwrap();
        drop(state);
        std::fs::remove_dir_all(root).unwrap();
    }
}
