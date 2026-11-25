use crate::{packet::Packet, proto};
use serde_json::Value;

const WORLD_PORT_ID: u32 = 1;
const PORT_REFRESH_SECONDS: u32 = 86_400;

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
        .and_then(Value::as_object)
        .map(|values| {
            let mut values = values
                .iter()
                .filter_map(|(key, value)| {
                    Some((
                        key.parse::<usize>().ok()?,
                        value.as_u64().and_then(|n| u32::try_from(n).ok())?,
                    ))
                })
                .collect::<Vec<_>>();
            values.sort_by_key(|(index, _)| *index);
            values.into_iter().map(|(_, value)| value).collect()
        })
        .unwrap_or_default()
}

fn world_drop(row: &Value, count: u32) -> Option<proto::Dropinfo> {
    Some(proto::Dropinfo {
        r#type: number(row, "item_type")?,
        id: number(row, "item_id")?,
        number: number(row, "item_num")?.checked_mul(count)?,
    })
}

fn grant_drop(
    ctx: &crate::router::Ctx<'_>,
    ledger_slot: &mut Option<crate::inventory::Ledger>,
    world: &mut crate::world_state::WorldProgress,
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
            let resources = snapshot.frame(11003)?;
            let items = snapshot.frame(15001)?;
            let inventory =
                crate::inventory::Inventory::from_login(&resources.payload, &items.payload)?;
            let ledger = ledger_slot.clone().unwrap_or_default();
            *ledger_slot = Some(
                inventory
                    .grant(
                        &ledger,
                        &[crate::inventory::Drop {
                            kind: crate::inventory::DropKind::from_lua(drop.r#type),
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

fn selected_drop(config: &Value, selected: &[u32]) -> Option<proto::Dropinfo> {
    if selected.len() != 3 {
        return None;
    }
    let choices = config.get("usage_arg")?.as_object()?;
    choices.values().find_map(|choice| {
        let choice = choice.as_object()?;
        let values = (1..=3)
            .map(|index| {
                choice
                    .get(&index.to_string())?
                    .as_u64()
                    .and_then(|value| u32::try_from(value).ok())
            })
            .collect::<Option<Vec<_>>>()?;
        (values == selected).then(|| proto::Dropinfo {
            r#type: values[0],
            id: values[1],
            number: values[2],
        })
    })
}

fn port_goods(
    ctx: &crate::router::Ctx<'_>,
    world: &crate::world_state::WorldProgress,
) -> Vec<proto::GoodsInfo> {
    ctx.gamedata
        .into_iter()
        .flat_map(|data| data.world_configs("world_goods_data"))
        .filter(|(id, _)| *id / 10_000 == WORLD_PORT_ID)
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

pub fn port_request(
    ctx: &crate::router::Ctx<'_>,
    commander: crate::router::Commander,
    request: proto::Cs33401,
) -> Option<proto::Sc33402> {
    let now = ctx.clock.unix_seconds();
    let info = ctx.player_state?.read(Some(commander.0), |document| {
        document
            .world
            .as_ref()
            .filter(|world| world.valid() && world.map_id == request.map_id)
            .map(|world| proto::PortInfo {
                port_id: WORLD_PORT_ID,
                task_list: Vec::new(),
                goods_list: port_goods(ctx, world),
                next_refresh_time: now.saturating_add(PORT_REFRESH_SECONDS),
            })
    })?;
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
    ctx: &crate::router::Ctx<'_>,
    commander: crate::router::Commander,
    request: proto::Cs33403,
) -> Option<proto::Sc33404> {
    let mut result = 1;
    let mut drop_list = Vec::new();
    let now = ctx.clock.unix_seconds();
    let applied = ctx
        .player_state?
        .write(Some(commander.0), |document| {
            let mut next = document.clone();
            let applied = (|| -> Option<()> {
                let document = &mut next;
                let world = document.world.as_mut().filter(|world| world.valid())?;
                if request.count == 0 {
                    return None;
                }
                let table = match request.shop_type {
                    1 => "world_goods_data",
                    2 => "world_newshop_data",
                    _ => return None,
                };
                let row = ctx.gamedata?.world_config(table, request.shop_id)?;
                let frequency = number(row, "frequency")?;
                let bought = if request.shop_type == 1 {
                    let stock = world.port_goods.entry(request.shop_id).or_insert(frequency);
                    if *stock < request.count {
                        return None;
                    }
                    *stock -= request.count;
                    0
                } else {
                    let current = world
                        .newshop_buys
                        .get(&request.shop_id)
                        .copied()
                        .unwrap_or(0);
                    if current.saturating_add(request.count) > frequency {
                        return None;
                    }
                    world
                        .newshop_buys
                        .insert(request.shop_id, current + request.count);
                    current
                };
                let _ = (now, bought);
                let price_type = number(row, "price_type")?;
                let price_id = number(row, "price_id")?;
                let price = number(row, "price_num")?.checked_mul(request.count)?;
                if price_type == 12 {
                    let amount = world.world_items.get(&price_id).copied().unwrap_or(0);
                    if amount < price {
                        return None;
                    }
                    world.world_items.insert(price_id, amount - price);
                } else if matches!(price_type, 1 | 2) {
                    let snapshot = ctx.snapshot?;
                    let resources = snapshot.frame(11003)?;
                    let items = snapshot.frame(15001)?;
                    let inventory = crate::inventory::Inventory::from_login(
                        &resources.payload,
                        &items.payload,
                    )?;
                    let mut ledger = document.inventory.clone().unwrap_or_default();
                    ledger = inventory
                        .spend(
                            &ledger,
                            &[crate::inventory::Cost {
                                kind: crate::inventory::DropKind::from_lua(price_type),
                                id: price_id,
                                count: u64::from(price),
                            }],
                        )
                        .ok()?;
                    document.inventory = Some(ledger);
                } else {
                    return None;
                }
                let drop = world_drop(row, request.count)?;
                if drop.r#type == 12 {
                    let amount = world.world_items.get(&drop.id).copied().unwrap_or(0);
                    world
                        .world_items
                        .insert(drop.id, amount.checked_add(drop.number)?);
                } else if matches!(drop.r#type, 1 | 2) {
                    let snapshot = ctx.snapshot?;
                    let resources = snapshot.frame(11003)?;
                    let items = snapshot.frame(15001)?;
                    let inventory = crate::inventory::Inventory::from_login(
                        &resources.payload,
                        &items.payload,
                    )?;
                    let ledger = document.inventory.clone().unwrap_or_default();
                    document.inventory = Some(
                        inventory
                            .grant(
                                &ledger,
                                &[crate::inventory::Drop {
                                    kind: crate::inventory::DropKind::from_lua(drop.r#type),
                                    id: drop.id,
                                    count: u64::from(drop.number),
                                }],
                            )
                            .ok()?,
                    );
                }
                drop_list.push(drop);
                result = 0;
                Some(())
            })()
            .is_some();
            if applied {
                *document = next;
            }
            Ok::<_, ()>(applied)
        })?
        .ok()?;
    result = u32::from(!applied);
    if !applied {
        drop_list.clear();
    }
    Some(proto::Sc33404 { result, drop_list })
}

pub fn use_item(
    ctx: &crate::router::Ctx<'_>,
    commander: crate::router::Commander,
    request: proto::Cs33301,
) -> Option<proto::Sc33302> {
    let mut result = 1;
    let mut drop_list = Vec::new();
    let applied = ctx
        .player_state?
        .write(Some(commander.0), |document| {
            let mut next = document.clone();
            let applied = (|| -> Option<()> {
                let document = &mut next;
                let crate::player::document::PlayerDocument {
                    world: world_slot,
                    inventory,
                    ..
                } = document;
                let world = world_slot.as_mut().filter(|world| world.valid())?;
                let config = ctx
                    .gamedata?
                    .world_config("world_item_data_template", request.id)?;
                let count = world.world_items.get(&request.id).copied().unwrap_or(0);
                if request.count == 0 || count < request.count {
                    return None;
                }
                let usage = config.get("usage")?.as_str()?;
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
                        world.action_power = total.min(crate::world_state::WORLD_MAX_STAMINA);
                        world.action_power_extra =
                            total.saturating_sub(crate::world_state::WORLD_MAX_STAMINA);
                    }
                    "usage_world_healing" | "usage_world_healing_value" => {
                        if usage == "usage_world_healing" {
                            let amount = args.get(1)?.checked_mul(request.count)?;
                            for id in &world.ship_ids {
                                let hp = world.ship_hp.entry(*id).or_insert(10000);
                                *hp = hp.saturating_add(amount).min(10000);
                            }
                        } else {
                            let limit = *args.first()? as usize;
                            let amount = args.get(1)?.checked_mul(request.count)?.checked_mul(5)?;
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
                        if let (Some(r#type), Some(id), Some(number)) = (
                            number(config, "item_transform_item_type"),
                            number(config, "item_transform_item_id"),
                            number(config, "item_transform_item_number"),
                        ) && number > 0
                        {
                            let drop = proto::Dropinfo {
                                r#type,
                                id,
                                number: number.checked_mul(request.count)?,
                            };
                            grant_drop(ctx, inventory, world, &drop)?;
                            drop_list.push(drop);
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
                result = 0;
                Some(())
            })()
            .is_some();
            if applied {
                *document = next;
            }
            Ok::<_, ()>(applied)
        })?
        .ok()?;
    result = u32::from(!applied);
    if !applied {
        return Some(proto::Sc33302 { result, drop_list });
    }
    Some(proto::Sc33302 { result, drop_list })
}

pub fn fleet_change(
    ctx: &crate::router::Ctx<'_>,
    commander: crate::router::Commander,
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
    fn world_shop_drop_uses_configured_type_id_and_count() {
        let row = serde_json::json!({"item_type": 12, "item_id": 252, "item_num": 2});
        let drop = world_drop(&row, 3).unwrap();
        assert_eq!((drop.r#type, drop.id, drop.number), (12, 252, 6));
    }
}
