use crate::{packet::Packet, proto};
use prost::Message;
use serde_json::Value;

pub struct WorldItemUse;
impl Packet for WorldItemUse {
    const REQUEST: u16 = 33301;
    const RESPONSE: u16 = 33302;
    type Request = proto::Cs33301;
    type Response = proto::Sc33302;
}

pub struct WorldPortRequest;
impl Packet for WorldPortRequest {
    const REQUEST: u16 = 33401;
    const RESPONSE: u16 = 33402;
    type Request = proto::Cs33401;
    type Response = proto::Sc33402;
}

pub struct WorldPortShopping;
impl Packet for WorldPortShopping {
    const REQUEST: u16 = 33403;
    const RESPONSE: u16 = 33404;
    type Request = proto::Cs33403;
    type Response = proto::Sc33404;
}

pub struct WorldPortBatchShopping;
impl Packet for WorldPortBatchShopping {
    const REQUEST: u16 = 33411;
    const RESPONSE: u16 = 33412;
    type Request = proto::Cs33411;
    type Response = proto::Sc33412;
}

pub struct WorldFleetChange;
impl Packet for WorldFleetChange {
    const REQUEST: u16 = 33405;
    const RESPONSE: u16 = 33406;
    type Request = proto::Cs33405;
    type Response = ();
}

fn number(row: &Value, key: &str) -> Option<u32> {
    row.get(key)?
        .as_u64()
        .and_then(|value| u32::try_from(value).ok())
}

fn json_array(row: &Value, key: &str) -> Vec<u32> {
    row.get(key)
        .and_then(|value| crate::player::gamedata::list_entries(value).ok())
        .into_iter()
        .flatten()
        .filter_map(|value| u32::try_from(value.as_u64()?).ok())
        .collect()
}

fn world_drop(row: &Value, count: u32) -> Option<proto::Dropinfo> {
    Some(proto::Dropinfo {
        r#type: number(row, "item_type")?,
        id: number(row, "item_id")?,
        number: number(row, "item_num")?.checked_mul(count)?,
    })
}

fn grant_drop(
    ctx: &crate::network::router::Ctx<'_>,
    ledger_slot: &mut Option<crate::inventory::ledger::Ledger>,
    world: &mut crate::world::state::WorldProgress,
    drop: &proto::Dropinfo,
) -> Option<()> {
    match drop.r#type {
        12 => {
            let amount = world.world_items.get(&drop.id).copied().unwrap_or(0);
            world
                .world_items
                .insert(drop.id, amount.checked_add(drop.number)?);
        }
        1 | 2 => {
            let snapshot = ctx.snapshot?;
            let inventory = crate::inventory::ledger::Inventory::starting(snapshot)?;
            let ledger = ledger_slot.clone().unwrap_or_default();
            *ledger_slot = Some(
                inventory
                    .grant(
                        &ledger,
                        &[crate::inventory::ledger::Drop {
                            kind: crate::inventory::ledger::DropKind::from_lua(drop.r#type),
                            id: drop.id,
                            count: u64::from(drop.number),
                        }],
                    )
                    .ok()?,
            );
        }
        _ => return None,
    }
    Some(())
}

fn random_box_drops(
    data: &crate::player::gamedata::GameData,
    config: &Value,
    count: u32,
) -> Option<Vec<proto::Dropinfo>> {
    config.get("usage_arg")?.as_str()?.parse::<u32>().ok()?;
    let icon = config.get("icon")?.as_str()?;
    let pool = data
        .world_configs("item_virtual_data_statistics")
        .filter(|(_, row)| row["icon"].as_str() == Some(icon))
        .filter_map(|(_, row)| row["display_icon"].as_array())
        .find(|rows| !rows.is_empty())?
        .iter()
        .map(|row| {
            Some((
                u32::try_from(row[0].as_u64()?).ok()?,
                u32::try_from(row[1].as_u64()?).ok()?,
                u32::try_from(row[2].as_u64()?).ok()?,
            ))
        })
        .collect::<Option<Vec<_>>>()?;
    let mut drops = std::collections::BTreeMap::<(u32, u32), u32>::new();
    for _ in 0..count {
        let mut random = [0; 4];
        getrandom::fill(&mut random).ok()?;
        let (kind, id, count) = pool[u32::from_le_bytes(random) as usize % pool.len()];
        let total = drops.entry((kind, id)).or_default();
        *total = total.checked_add(count)?;
    }
    Some(
        drops
            .into_iter()
            .map(|((r#type, id), number)| proto::Dropinfo { r#type, id, number })
            .collect(),
    )
}

fn selected_drop(config: &Value, selected: &[u32]) -> Option<proto::Dropinfo> {
    if selected.len() != 3 {
        return None;
    }
    let choices = crate::player::gamedata::list_entries(config.get("usage_arg")?).ok()?;
    choices.into_iter().find_map(|choice| {
        let values = crate::player::gamedata::list_entries(choice)
            .ok()?
            .into_iter()
            .map(|value| u32::try_from(value.as_u64()?).ok())
            .collect::<Option<Vec<_>>>()?;
        (values == selected).then(|| proto::Dropinfo {
            r#type: values[0],
            id: values[1],
            number: values[2],
        })
    })
}

fn port_id(
    data: &crate::player::gamedata::GameData,
    world: &crate::world::state::WorldProgress,
) -> Option<u32> {
    let template = data.world_config("world_chapter_template", world.template());
    let id = match template {
        Some(row) if world.map_template != 0 => {
            let value = row.get("port_id")?;
            let id = value.as_u64().or_else(|| value.get(0)?.as_u64())?;
            u32::try_from(id).ok()?
        }
        _ => number(
            data.world_config("world_chapter_colormask", world.enter_map_id)?,
            "port_map_icon",
        )?,
    };
    data.world_config("world_port_data", id)?;
    Some(id)
}

fn refresh_port(world: &mut super::state::WorldProgress, port: u32, now: u32) -> u32 {
    if let Some(&end) = world.port_refresh.get(&port) {
        if now < end {
            return end;
        }
        world.port_goods.retain(|id, _| *id / 10_000 != port);
    }
    let end = super::port_tasks::next_server_midnight(now);
    world.port_refresh.insert(port, end);
    end
}

fn port_goods(
    ctx: &crate::network::router::Ctx<'_>,
    world: &crate::world::state::WorldProgress,
    port_id: u32,
) -> Vec<proto::GoodsInfo> {
    ctx.gamedata
        .into_iter()
        .flat_map(|data| data.world_configs("world_goods_data"))
        .filter(|(id, _)| *id / 10_000 == port_id)
        .map(|(id, row)| proto::GoodsInfo {
            id,
            count: world
                .port_goods
                .get(&id)
                .copied()
                .unwrap_or_else(|| number(row, "frequency").unwrap_or(0)),
            index: number(row, "priority").unwrap_or(id),
        })
        .collect()
}

fn port_tasks(
    data: &crate::player::gamedata::GameData,
    world: &super::state::WorldProgress,
    port: u32,
) -> Vec<u32> {
    if data
        .world_config("world_port_data", port)
        .and_then(|row| number(row, "port_camp"))
        .unwrap_or(0)
        == 0
    {
        return Vec::new();
    }
    data.world_configs("world_task_data")
        .filter(|(id, row)| {
            number(row, "server_type") == Some(1)
                && world.task_finish_count >= number(row, "need_task_complete").unwrap_or(0)
                && !world.tasks.iter().any(|task| task.id == *id)
                && row["following_map"][0]
                    .as_u64()
                    .and_then(|id| data.world_config("world_chapter_colormask", id as u32))
                    .and_then(|row| number(row, "chapter"))
                    .and_then(|id| data.world_config("world_chapter_random", id))
                    .is_some_and(|row| {
                        row["open_stage"][0].as_u64().unwrap_or(0) <= u64::from(world.progress)
                    })
        })
        .map(|(id, _)| id)
        .collect()
}

pub fn port_request(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs33401,
) -> Option<proto::Sc33402> {
    let now = ctx.clock.unix_seconds();
    let info = ctx
        .player_state?
        .write(Some(commander.0), |document| {
            let data = ctx.gamedata.ok_or(())?;
            let world = document
                .world
                .as_mut()
                .filter(|world| world.valid() && world.map_id == request.map_id)
                .ok_or(())?;
            let port_id = port_id(data, world).ok_or(())?;
            let next_refresh_time = refresh_port(world, port_id, now);
            Ok::<_, ()>(proto::PortInfo {
                port_id,
                task_list: port_tasks(data, world, port_id),
                goods_list: port_goods(ctx, world, port_id),
                next_refresh_time,
            })
        })?
        .ok();
    Some(proto::Sc33402 {
        port: Some(info.unwrap_or(proto::PortInfo {
            port_id: 0,
            task_list: Vec::new(),
            goods_list: Vec::new(),
            next_refresh_time: 0,
        })),
    })
}

pub fn shopping(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs33403,
) -> Option<proto::Sc33404> {
    let outcome = ctx.player_state?.write(Some(commander.0), |doc| {
        buy(ctx, doc, request.shop_type, request.shop_id, request.count).ok_or(())
    })?;
    Some(match outcome {
        Ok(drop) => proto::Sc33404 {
            result: 0,
            drop_list: vec![drop],
        },
        Err(_) => proto::Sc33404 {
            result: 1,
            drop_list: Vec::new(),
        },
    })
}

pub fn batch_shopping(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs33411,
) -> Option<proto::Sc33412> {
    let mut seen = std::collections::BTreeSet::new();
    let unique = !request.goods_list.is_empty()
        && request.goods_list.len() <= 256
        && request
            .goods_list
            .iter()
            .all(|goods| seen.insert(goods.key));
    let outcome = if unique {
        ctx.player_state?.write(Some(commander.0), |doc| {
            request
                .goods_list
                .iter()
                .map(|goods| buy(ctx, doc, request.shop_type, goods.key, goods.value))
                .collect::<Option<Vec<_>>>()
                .ok_or(())
        })?
    } else {
        Err(crate::player::store::StoreError::Rejected(()))
    };
    Some(match outcome {
        Ok(drop_list) => proto::Sc33412 {
            result: 0,
            drop_list,
        },
        Err(_) => proto::Sc33412 {
            result: 1,
            drop_list: Vec::new(),
        },
    })
}

fn buy(
    ctx: &crate::network::router::Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    shop_type: u32,
    shop_id: u32,
    count: u32,
) -> Option<proto::Dropinfo> {
    let world = doc.world.as_mut().filter(|world| world.valid())?;
    let data = ctx.gamedata?;
    let table = match shop_type {
        1 if port_id(data, world)? == shop_id / 10_000 => "world_goods_data",
        2 => "world_newshop_data",
        _ => return None,
    };
    if count == 0 {
        return None;
    }
    let row = data.world_config(table, shop_id)?;
    let frequency = number(row, "frequency")?;
    if shop_type == 1 {
        refresh_port(world, shop_id / 10_000, ctx.clock.unix_seconds());
        let stock = world.port_goods.entry(shop_id).or_insert(frequency);
        *stock = stock.checked_sub(count)?;
    } else {
        let bought = world.newshop_buys.entry(shop_id).or_default();
        *bought = bought.checked_add(count).filter(|&n| n <= frequency)?;
    }
    let price_type = number(row, "price_type")?;
    let price_id = number(row, "price_id")?;
    let price = number(row, "price_num")?.checked_mul(count)?;
    if price_type == 12 {
        let amount = world.world_items.entry(price_id).or_default();
        *amount = amount.checked_sub(price)?;
    } else if matches!(price_type, 1 | 2) {
        let snapshot = ctx.snapshot?;
        let inventory = crate::inventory::ledger::Inventory::starting(snapshot)?;
        let ledger = doc.inventory.get_or_insert_with(Default::default);
        *ledger = inventory
            .spend(
                ledger,
                &[crate::inventory::ledger::Cost {
                    kind: crate::inventory::ledger::DropKind::from_lua(price_type),
                    id: price_id,
                    count: u64::from(price),
                }],
            )
            .ok()?;
    } else {
        return None;
    }
    let drop = world_drop(row, count)?;
    grant_drop(ctx, &mut doc.inventory, world, &drop)?;
    Some(drop)
}

fn gear_value<'a>(row: &'a Value, base: Option<&'a Value>, key: &str) -> Option<&'a Value> {
    row.get(key).or_else(|| base?.get(key))
}

fn max_durability(
    ctx: &crate::network::router::Ctx<'_>,
    doc: &crate::player::document::PlayerDocument,
    id: u32,
) -> Option<u64> {
    let data = ctx.gamedata?;
    let roster = crate::login::roster::Roster::new(ctx.snapshot?, ctx.grant, doc);
    let view = roster.ship(id)?;
    let bytes = roster.ship_bytes(id)?;
    let ship = proto::Shipinfo::decode(
        crate::login::snapshot::normalize_snapshot_ship(&bytes)?.as_slice(),
    )
    .ok()?;
    let level = doc
        .academy
        .as_ref()
        .and_then(|state| state.ship_updates.get(&id))
        .and_then(|bytes| proto::Shipinfo::decode(bytes.as_slice()).ok())
        .map_or(ship.level, |update| update.level);
    let stats = data.ship_statistics(ship.template_id)?;
    let attr = |values| crate::player::gamedata::list_entry(values, 0).and_then(Value::as_u64);
    let extra = data.gameset_number("extra_attr_level_limit").unwrap_or(100);
    let group = data
        .ship_template(ship.template_id)
        .map_or(ship.template_id / 10, |template| template.group_type);
    let development = if data.is_blueprint(group) {
        data.blueprint_durability(
            group,
            ship.strength_list.first().map_or(0, |strength| strength.id),
        )
    } else if data.is_meta(ship.template_id) {
        let repairs = doc
            .meta_ship_repairs
            .get(&id)
            .unwrap_or(&ship.meta_repair_list);
        data.meta_durability(group, repairs)
    } else {
        0
    };
    let base = (attr(&stats.attrs)? + development) * 1000
        + u64::from(level.saturating_sub(1)) * attr(&stats.attrs_growth).unwrap_or(0)
        + u64::from(level.saturating_sub(extra)) * attr(&stats.attrs_growth_extra).unwrap_or(0);
    let bonus = (1..=7)
        .find_map(|id| {
            let row = data.intimacy(id)?;
            (view.intimacy >= row.lower_bound.unwrap_or(0) && view.intimacy <= row.upper_bound)
                .then_some(if view.proposed { id.max(6) } else { id })
        })
        .and_then(|id| data.intimacy(id))
        .map_or(0, |row| u64::from(row.attr_bonus));
    let retrofit = ship
        .transform_list
        .iter()
        .filter_map(|node| {
            let config = data.transform_node(node.id)?;
            Some(
                config
                    .effect
                    .iter()
                    .take(node.level as usize)
                    .filter_map(|entry| entry["durability"].as_u64())
                    .sum::<u64>(),
            )
        })
        .sum::<u64>();
    let mut gear = 0;
    let mut rate = 0.0_f64;
    let mut equipped_limits = std::collections::BTreeSet::new();
    for (&slot, item) in &view.equipment {
        let equip_id = view
            .equipment_upgrades
            .get(&slot)
            .copied()
            .unwrap_or(item.id);
        let Some(row) = data.world_config("equip_data_statistics", equip_id) else {
            continue;
        };
        let base =
            number(row, "base").and_then(|id| data.world_config("equip_data_statistics", id));
        let field = |key: &str| gear_value(row, base, key);
        let limit = field("equip_limit").and_then(Value::as_u64).unwrap_or(0);
        if limit != 0 && !equipped_limits.insert(limit) {
            continue;
        }
        for i in 1..=3 {
            if field(&format!("attribute_{i}")).and_then(Value::as_str) == Some("durability") {
                gear += field(&format!("value_{i}"))
                    .and_then(|value| value.as_u64().or_else(|| value.as_str()?.parse().ok()))
                    .unwrap_or(0);
            }
        }
        if let Some(value) = field("property_rate").and_then(|value| value["durability"].as_f64()) {
            rate = rate.max(value);
        }
    }
    let spweapon = if let Some(state) = &doc.spweapons {
        state
            .owners
            .iter()
            .find(|(_, owner)| **owner == id)
            .and_then(|(weapon, _)| state.weapons.get(weapon))
            .and_then(|bytes| proto::Spweaponinfo::decode(bytes.as_slice()).ok())
    } else {
        ship.spweapon
    };
    if let Some(weapon) = spweapon
        && let Some(row) = data.world_config("spweapon_data_statistics", weapon.template_id)
    {
        let base =
            number(row, "base").and_then(|id| data.world_config("spweapon_data_statistics", id));
        for (i, rolled) in [(1, weapon.attr_1), (2, weapon.attr_2)] {
            if gear_value(row, base, &format!("attribute_{i}")).and_then(Value::as_str)
                == Some("durability")
            {
                gear += gear_value(row, base, &format!("value_{i}"))
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
                    + u64::from(rolled);
            }
        }
    }
    let hull = base * (10_000 + bonus) / 10_000_000 + retrofit;
    let hp = (hull as f64 * (1.0 + rate)).floor() as u64 + gear;
    (hp > 0).then_some(hp)
}

fn healed_hp(current: u32, amount: u32, durability: u64) -> u32 {
    (u64::from(current) + u64::from(amount) * 10_000 / durability).min(10_000) as u32
}

pub fn use_item(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs33301,
) -> Option<proto::Sc33302> {
    let applied = ctx.player_state?.write(Some(commander.0), |document| {
        (|| {
            let mut drop_list = Vec::new();
            let config = ctx
                .gamedata?
                .world_config("world_item_data_template", request.id)?;
            let usage = config.get("usage")?.as_str()?;
            let durability = if usage == "usage_world_healing_value" {
                request
                    .arg
                    .iter()
                    .map(|&id| max_durability(ctx, document, id))
                    .collect::<Option<Vec<_>>>()?
            } else {
                Vec::new()
            };
            let crate::player::document::PlayerDocument {
                world: world_slot,
                inventory,
                ..
            } = document;
            let world = world_slot.as_mut().filter(|world| world.valid())?;
            let count = world.world_items.get(&request.id).copied().unwrap_or(0);
            if request.count == 0 || count < request.count {
                return None;
            }
            let mut args = json_array(config, "usage_arg");
            if request.id == 2_000_009 && args.is_empty() {
                args = vec![1, 1000];
            }
            match usage {
                "usage_world_recoverAP" => {
                    let gain = args.first()?.checked_mul(request.count)?;
                    let total = world
                        .action_power
                        .saturating_add(world.action_power_extra)
                        .saturating_add(gain);
                    world.action_power = total.min(crate::world::state::WORLD_MAX_STAMINA);
                    world.action_power_extra =
                        total.saturating_sub(crate::world::state::WORLD_MAX_STAMINA);
                }
                "usage_world_healing" | "usage_world_healing_value" => {
                    if usage == "usage_world_healing" {
                        let amount = args.get(1)?.checked_mul(request.count)?;
                        let limit = *args.first()? as usize;
                        if request.arg.is_empty() || request.arg.len() > limit {
                            return None;
                        }
                        let mut seen = std::collections::BTreeSet::new();
                        for id in &request.arg {
                            if !world.ship_ids.contains(id) || !seen.insert(*id) {
                                return None;
                            }
                            let hp = world.ship_hp.entry(*id).or_insert(10000);
                            *hp = hp.saturating_add(amount).min(10000);
                        }
                    } else {
                        let limit = *args.first()? as usize;
                        let amount = args.get(1)?.checked_mul(request.count)?;
                        if request.arg.is_empty() || request.arg.len() > limit {
                            return None;
                        }
                        let mut seen = std::collections::BTreeSet::new();
                        for (id, durability) in request.arg.iter().zip(durability) {
                            if !world.ship_ids.contains(id) || !seen.insert(*id) {
                                return None;
                            }
                            let hp = world.ship_hp.entry(*id).or_insert(10000);
                            *hp = healed_hp(*hp, amount, durability);
                        }
                    }
                }
                "usage_world_clean" | "usage_world_map" => world.map_revealed = true,
                "usage_world_flag" => {
                    let flag = *args.first()?;
                    if flag == 0 || flag > 32 {
                        return None;
                    }
                    world
                        .global_flags
                        .resize(world.global_flags.len().max(flag as usize), 0);
                    world.global_flags[flag as usize - 1] = 1;
                }
                "usage_worldSLGbuff" => {
                    let id = *args.first()?;
                    let stack = args.get(1)?.checked_mul(request.count)?;
                    let current = world.world_buffs.get(&id).copied().unwrap_or(0);
                    world.world_buffs.insert(id, current.checked_add(stack)?);
                }
                "usage_drop" => {
                    if request.count > 10_000 {
                        return None;
                    }
                    drop_list = random_box_drops(ctx.gamedata?, config, request.count)?;
                    for drop in &drop_list {
                        grant_drop(ctx, inventory, world, drop)?;
                    }
                }
                "usage_drop_appointed" => {
                    let drop = selected_drop(config, &request.arg)?;
                    let drop = proto::Dropinfo {
                        number: drop.number.checked_mul(request.count)?,
                        ..drop
                    };
                    grant_drop(ctx, inventory, world, &drop)?;
                    drop_list.push(drop);
                }
                _ => return None,
            }
            world.world_items.insert(request.id, count - request.count);
            super::tasks::refresh_progress(world, ctx.gamedata?);
            Some(drop_list)
        })()
        .ok_or(())
    })?;
    Some(match applied {
        Ok(drop_list) => proto::Sc33302 {
            result: 0,
            drop_list,
        },
        Err(_) => proto::Sc33302 {
            result: 1,
            drop_list: Vec::new(),
        },
    })
}

pub fn fleet_change(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Option<proto::Cs33405>,
) {
    let (Some(state), Some(request)) = (ctx.player_state, request) else {
        return;
    };
    let _ = state.write(Some(commander.0), |document| {
        let Some(world) = document.world.as_mut().filter(|world| world.valid()) else {
            return Ok::<_, ()>(());
        };
        for fleet in request.fleet_list {
            if fleet.group_id == 0
                || fleet.ship_id.len() > 6
                || fleet.ship_id.iter().any(|id| !world.ship_ids.contains(id))
            {
                continue;
            }
            let unique = fleet
                .ship_id
                .iter()
                .copied()
                .collect::<std::collections::BTreeSet<_>>();
            if unique.len() != fleet.ship_id.len() {
                continue;
            }
            world.world_fleets.insert(fleet.group_id, fleet.ship_id);
        }
        Ok::<_, ()>(())
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_item_use_arguments_keep_lua_array_order() {
        let row = serde_json::json!({"usage_arg": {"2": 1000, "1": 1}});
        assert_eq!(json_array(&row, "usage_arg"), vec![1, 1000]);
    }

    #[test]
    fn repair_box_scales_to_each_ships_durability_and_caps_health() {
        assert_eq!(healed_hp(2000, 1000, 2000), 7000);
        assert_eq!(healed_hp(2000, 1000, 4000), 4500);
        assert_eq!(healed_hp(2000, 1000, 3000), 5333);
        assert_eq!(healed_hp(9900, 1000, 4000), 10_000);
    }

    #[test]
    fn world_shop_drop_uses_configured_type_id_and_count() {
        let row = serde_json::json!({"item_type": 12, "item_id": 252, "item_num": 2});
        let drop = world_drop(&row, 3).unwrap();
        assert_eq!((drop.r#type, drop.id, drop.number), (12, 252, 6));
    }
}
