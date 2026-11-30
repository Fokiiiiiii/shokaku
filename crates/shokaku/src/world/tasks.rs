use crate::{packet::Packet, proto};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const WORLD_TASK_LIMIT: usize = 20;
const WORLD_TASK_MAX_ACTIVE: usize = 7;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldTask {
    pub id: u32,
    pub progress: u32,
    pub accept_time: u32,
    pub submit_time: u32,
    pub event_map_id: u32,
}

pub struct WorldEvent;
impl Packet for WorldEvent {
    const REQUEST: u16 = 33110;
    const RESPONSE: u16 = 33111;
    type Request = proto::Cs33110;
    type Response = proto::Sc33111;
}

pub struct WorldKill;
impl Packet for WorldKill {
    const REQUEST: u16 = 33112;
    const RESPONSE: u16 = 33113;
    type Request = proto::Cs33112;
    type Response = proto::Sc33113;
}

pub struct WorldTriggerTask;
impl Packet for WorldTriggerTask {
    const REQUEST: u16 = 33205;
    const RESPONSE: u16 = 33206;
    type Request = proto::Cs33205;
    type Response = proto::Sc33206;
}

pub struct WorldSubmitTask;
impl Packet for WorldSubmitTask {
    const REQUEST: u16 = 33207;
    const RESPONSE: u16 = 33208;
    type Request = proto::Cs33207;
    type Response = proto::Sc33208;
}

fn number(row: &Value, key: &str) -> Option<u32> {
    row.get(key)?
        .as_u64()
        .and_then(|value| u32::try_from(value).ok())
}

fn sequence(value: &Value) -> Option<Vec<&Value>> {
    match value {
        Value::Array(values) => Some(values.iter().collect()),
        Value::Object(values) => {
            let mut indexed = values
                .iter()
                .map(|(key, value)| Some((key.parse::<u32>().ok()?, value)))
                .collect::<Option<Vec<_>>>()?;
            indexed.sort_by_key(|(index, _)| *index);
            Some(indexed.into_iter().map(|(_, value)| value).collect())
        }
        _ => None,
    }
}

fn config_drops(row: &Value) -> Option<Vec<proto::Dropinfo>> {
    sequence(row.get("show")?).map(|rows| {
        rows.into_iter()
            .filter_map(|entry| {
                let entry = sequence(entry)?;
                Some(proto::Dropinfo {
                    r#type: u32::try_from(entry.first()?.as_u64()?).ok()?,
                    id: u32::try_from(entry.get(1)?.as_u64()?).ok()?,
                    number: u32::try_from(entry.get(2)?.as_u64()?).ok()?,
                })
            })
            .collect()
    })
}

pub(crate) fn task_progress(world: &super::state::WorldProgress, row: &Value) -> u32 {
    let parameters: Vec<_> = sequence(&row["complete_parameter"])
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.as_u64().and_then(|id| u32::try_from(id).ok()))
        .collect();
    let first = parameters.first().copied().unwrap_or_default();
    let required = number(row, "complete_parameter_num").unwrap_or(1);
    let achieved = match number(row, "complete_condition") {
        Some(2) => world.world_items.get(&first).copied().unwrap_or(0),
        Some(4) => parameters
            .iter()
            .filter(|id| {
                world.world_task_acceptances.contains(*id)
                    || world
                        .tasks
                        .iter()
                        .any(|task| task.id == **id && task.accept_time != 0)
            })
            .count() as u32,
        Some(6) => u32::from(world.enter_map_id == first),
        Some(7) => u32::from(world.world_fleets.len() as u32 >= first),
        Some(8) => u32::from(world.world_task_events.contains(&first)),
        Some(12) => parameters
            .into_iter()
            .filter(|id| world.sectors.get(id).is_some_and(|sector| sector.secured))
            .count() as u32,
        _ => 0,
    };
    achieved.min(required)
}

pub(crate) fn refresh_progress(
    world: &mut super::state::WorldProgress,
    data: &crate::player::gamedata::GameData,
) -> Vec<proto::TaskInfo> {
    let progress: Vec<_> = world
        .tasks
        .iter()
        .enumerate()
        .filter(|(_, task)| task.submit_time == 0)
        .filter_map(|(index, task)| {
            let row = data.world_task(task.id)?;
            let progress = task_progress(world, row);
            (task.progress != progress).then_some((
                index,
                progress,
                number(row, "complete_condition"),
            ))
        })
        .collect();
    let mut updates = Vec::new();
    for (index, progress, condition) in progress {
        let task = &mut world.tasks[index];
        task.progress = progress;
        if !matches!(condition, Some(2 | 12)) {
            updates.push(proto::TaskInfo {
                id: task.id,
                progress,
                accept_time: task.accept_time,
                submite_time: task.submit_time,
                event_map_id: task.event_map_id,
            });
        }
    }
    updates
}

fn failure_submit() -> proto::Sc33208 {
    proto::Sc33208 {
        result: 1,
        drops: Vec::new(),
        exp: 0,
        intimacy: 0,
    }
}

pub fn event(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs33110,
) -> Option<proto::Sc33111> {
    let data = ctx.gamedata?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let world = doc.world.as_mut().ok_or(())?;
        if data
            .world_config("world_effect_data", request.data)
            .is_some()
        {
            world.world_task_events.insert(request.data);
        }
        refresh_progress(world, data);
        Ok::<_, ()>(())
    })?;
    Some(proto::Sc33111 {
        result: u32::from(result.is_err()),
    })
}

pub(crate) fn next_world_month(now: u32, region: &str) -> u32 {
    let offset = match region {
        "JP" | "KR" => 9 * 3600,
        "CN" | "TW" => 8 * 3600,
        "EN" => -7 * 3600,
        _ => 0,
    };
    let month = |time: u32| {
        let local = (i64::from(time) + offset).clamp(0, i64::from(u32::MAX)) as u32;
        crate::minigame::game_room_settlement::month(local, "EN")
    };
    let current = month(now);
    let mut low = now;
    let mut high = now.saturating_add(32 * 86400);
    while low < high {
        let mid = low + (high - low) / 2;
        if month(mid) == current {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    low
}

fn reset_drops(
    world: &crate::world::state::WorldProgress,
    data: &crate::player::gamedata::GameData,
) -> Vec<proto::Dropinfo> {
    let mut totals = std::collections::BTreeMap::<(u32, u32), u32>::new();
    for (id, count) in &world.world_items {
        let Some(config) = data.world_config("world_item_data_template", *id) else {
            continue;
        };
        let divisor = number(config, "item_transform_num").unwrap_or(0);
        let kind = number(config, "item_transform_item_type").unwrap_or(0);
        let target = number(config, "item_transform_item_id").unwrap_or(0);
        let amount = number(config, "item_transform_item_number").unwrap_or(0);
        if divisor > 0 && kind != 0 && target != 0 {
            *totals.entry((kind, target)).or_default() += count / divisor * amount;
        }
    }
    totals
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|((kind, id), number)| proto::Dropinfo {
            r#type: kind,
            id,
            number,
        })
        .collect()
}

const STRONGHOLD_INITIAL_COUNT: u32 = 2;
const STRONGHOLD_OPEN_STAGE: u32 = 100;
const STRONGHOLD_VISIBLE_LIMIT: u32 = 3;
const STRONGHOLD_WEEKLY_DAY: u32 = 2;
const STRONGHOLD_WEEKLY_COUNT: u32 = 2;

pub(crate) fn update_strongholds(
    world: &mut crate::world::state::WorldProgress,
    data: &crate::player::gamedata::GameData,
    commander: u32,
    now: u32,
    region: &str,
) {
    let setting = |key: &str, fallback: u32| {
        data.gameset(key)
            .and_then(|v| u32::try_from(v.key_value).ok())
            .unwrap_or(fallback)
    };
    if world.progress < setting("world_sairen_openstage", STRONGHOLD_OPEN_STAGE) {
        return;
    }
    let weekly = data
        .gameset("world_sairen_weekly")
        .and_then(|v| v.description.as_ref())
        .and_then(sequence);
    let day = weekly
        .as_ref()
        .and_then(|v| v.first())
        .and_then(|v| v.as_u64())
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(STRONGHOLD_WEEKLY_DAY)
        .clamp(1, 7);
    let count = weekly
        .as_ref()
        .and_then(|v| v.get(1))
        .and_then(|v| v.as_u64())
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(STRONGHOLD_WEEKLY_COUNT);
    let limit = setting("world_sairen_max2", STRONGHOLD_VISIBLE_LIMIT).min(64) as usize;
    if world.stronghold_since == 0 {
        world.stronghold_since = now.max(1);
    }
    let offset = match region {
        "JP" | "KR" => 9 * 3600,
        "CN" | "TW" => 8 * 3600,
        "EN" => -7 * 3600,
        _ => 0,
    };
    let week = |time: u32| {
        (i64::from(time) + offset + 3 * 86400 - i64::from(day - 1) * 86400).div_euclid(604800)
    };
    let weeks = week(now).saturating_sub(week(world.stronghold_since)) as u32;
    let due = STRONGHOLD_INITIAL_COUNT.saturating_add(weeks.saturating_mul(count));
    world.stronghold_pending = world
        .stronghold_pending
        .saturating_add(due.saturating_sub(world.stronghold_spawned));
    world.stronghold_spawned = due.max(world.stronghold_spawned);
    while world.stronghold_pending > 0 && world.sairen_chapters.len() < limit {
        let mut candidates: Vec<u32> = data
            .world_configs("world_chapter_colormask")
            .filter(|(id, row)| {
                number(row, "world") == Some(1)
                    && row
                        .get("sairen_chapter")
                        .and_then(sequence)
                        .is_some_and(|v| !v.is_empty())
                    && !world.sairen_chapters.contains(id)
            })
            .map(|(id, _)| id)
            .collect();
        candidates.sort_unstable();
        if candidates.is_empty() {
            break;
        }
        let index = (commander.wrapping_add(
            world
                .stronghold_spawned
                .saturating_sub(world.stronghold_pending),
        ) as usize)
            % candidates.len();
        world.sairen_chapters.push(candidates[index]);
        world.stronghold_pending -= 1;
    }
}

pub fn kill(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs33112,
) -> Option<proto::Sc33113> {
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let world = document
            .world
            .as_mut()
            .filter(|world| world.map_id != 0)
            .ok_or(())?;
        let mut response = proto::Sc33113 {
            result: 0,
            drop_list: Vec::new(),
            time: 0,
            sairen_chapter: Vec::new(),
        };
        match request.r#type {
            0 => document.world = None,
            1 => {
                if world.expired_time == 0 {
                    world.expired_time = next_world_month(now, &document.region);
                }
                if now < world.expired_time {
                    response.time = world.expired_time;
                } else {
                    let data = ctx.gamedata.ok_or(())?;
                    let stage = data
                        .gameset("world_resetting_stage")
                        .and_then(|entry| u32::try_from(entry.key_value).ok())
                        .unwrap_or(100);
                    if world.progress < stage {
                        world.expired_time = next_world_month(now, &document.region);
                        response.time = world.expired_time;
                    } else {
                        response.drop_list = reset_drops(world, data);
                        let snapshot = ctx.snapshot.ok_or(())?;
                        let inventory = crate::inventory::ledger::Inventory::from_login(
                            &snapshot.frame(11003).ok_or(())?.payload,
                            &snapshot.frame(15001).ok_or(())?.payload,
                        )
                        .ok_or(())?;
                        let ledger = document.inventory.clone().unwrap_or_default();
                        let held = inventory
                            .effective(&ledger)
                            .balance(crate::inventory::ledger::DropKind::Resource, 3002);
                        let cap = data
                            .gameset("world_resource_max")
                            .and_then(|entry| u64::try_from(entry.key_value).ok())
                            .unwrap_or(1_000_000);
                        for drop in &mut response.drop_list {
                            if drop.r#type == 1 && drop.id == 3002 {
                                drop.number =
                                    u64::from(drop.number).min(cap.saturating_sub(held)) as u32;
                            }
                        }
                        response.drop_list.retain(|drop| drop.number > 0);
                        let drops: Vec<_> = response
                            .drop_list
                            .iter()
                            .filter(|drop| matches!(drop.r#type, 1 | 2))
                            .map(|drop| crate::inventory::ledger::Drop {
                                kind: crate::inventory::ledger::DropKind::from_lua(drop.r#type),
                                id: drop.id,
                                count: u64::from(drop.number),
                            })
                            .collect();
                        if !drops.is_empty() {
                            document.inventory =
                                Some(inventory.grant(&ledger, &drops).map_err(|_| ())?);
                        }
                        world.activate_count = world.activation_count();
                        world.submarine_support = false;
                        world.map_id = 0;
                        world.enter_map_id = 0;
                        world.map_template = 0;
                        world.action_power = crate::world::state::WORLD_MAX_STAMINA;
                        world.action_power_extra = 0;
                        world.last_recover_timestamp = now;
                        world.expired_time = 0;
                        world.world_items.clear();
                        world.tasks.retain(|task| {
                            data.world_task(task.id)
                                .and_then(|row| number(row, "server_type"))
                                .is_some_and(|kind| kind == 2 || kind == 4)
                        });
                        world.port_goods.clear();
                        world.port_refresh.clear();
                        world.newshop_buys.clear();
                        world.sectors.clear();
                        world.salvage.clear();
                        world.world_task_events.clear();
                        world.world_buffs.clear();
                        world.daily_task_ids.clear();
                        world.discovered_cells.clear();
                        world.order_times.clear();
                        world.ship_hp.clear();
                        world.broken_ships.clear();
                        world.sairen_chapters.clear();
                        world.stronghold_since = 0;
                        world.stronghold_spawned = 0;
                        world.stronghold_pending = 0;
                        world.map_revealed = false;
                        world.map_vision = false;
                        world.round = 0;
                    }
                }
            }
            2 => {
                let data = ctx.gamedata.ok_or(())?;
                update_strongholds(world, data, commander.0, now, &document.region);
                response.sairen_chapter = world.sairen_chapters.clone();
            }
            _ => return Err(()),
        }
        Ok::<_, ()>(response)
    })?;
    match result {
        Ok(response) => Some(response),
        Err(crate::player::store::StoreError::Rejected(())) => Some(proto::Sc33113 {
            result: 1,
            drop_list: Vec::new(),
            time: 0,
            sairen_chapter: Vec::new(),
        }),
        Err(crate::player::store::StoreError::Persist(_)) => None,
    }
}

pub fn trigger(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs33205,
) -> Option<crate::network::router::Reply<proto::Sc33206>> {
    let Some(config) = ctx.gamedata?.world_task(request.task_id) else {
        return Some(
            proto::Sc33206 {
                result: 1,
                task: None,
            }
            .into(),
        );
    };
    if number(config, "server_type") != Some(1) {
        return Some(
            proto::Sc33206 {
                result: 1,
                task: None,
            }
            .into(),
        );
    }
    let state = ctx.player_state?;
    let now = ctx.clock.unix_seconds();
    let mut task = None;
    let mut result_code = 1;
    let result = state.write(Some(commander.0), |document| {
        let Some(world) = document.world.as_mut().filter(|world| world.valid()) else {
            return Err(());
        };
        let active_count = world
            .tasks
            .iter()
            .filter(|task| task.submit_time == 0)
            .count();
        if world
            .tasks
            .iter()
            .any(|task| task.id == request.task_id && task.submit_time == 0)
        {
            return Err(());
        }
        if active_count >= WORLD_TASK_MAX_ACTIVE {
            result_code = 6;
            return Err(());
        }
        if world.task_finish_count < number(config, "need_task_complete").unwrap_or(0) {
            return Err(());
        }
        if let Some(index) = world
            .tasks
            .iter()
            .position(|task| task.id == request.task_id && task.submit_time != 0)
        {
            world.tasks.remove(index);
        }
        if world.tasks.len() >= WORLD_TASK_LIMIT {
            if let Some(index) = world.tasks.iter().position(|task| task.submit_time != 0) {
                world.tasks.remove(index);
            } else {
                return Err(());
            }
        }
        let progress = task_progress(world, config);
        let accepted = WorldTask {
            id: request.task_id,
            progress,
            accept_time: now,
            submit_time: 0,
            event_map_id: world.map_id,
        };
        task = Some(proto::TaskInfo {
            id: accepted.id,
            progress: accepted.progress,
            accept_time: accepted.accept_time,
            submite_time: accepted.submit_time,
            event_map_id: accepted.event_map_id,
        });
        world.tasks.push(accepted);
        world.world_task_acceptances.insert(request.task_id);
        let mut updates = refresh_progress(world, ctx.gamedata.ok_or(())?);
        if let Some(update) = updates.iter().find(|update| update.id == request.task_id) {
            task = Some(update.clone());
        }
        updates.retain(|update| update.id != request.task_id);
        Ok::<_, ()>(updates)
    })?;
    let reply = crate::network::router::Reply::from(proto::Sc33206 {
        result: if result.is_ok() { 0 } else { result_code },
        task: if result.is_ok() { task } else { None },
    });
    Some(match result {
        Ok(update_list) if !update_list.is_empty() => {
            reply.with_push(33203, &proto::Sc33203 { update_list })
        }
        _ => reply,
    })
}

pub fn submit(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs33207,
) -> Option<proto::Sc33208> {
    let Some(config) = ctx.gamedata?.world_task(request.task_id) else {
        return Some(failure_submit());
    };
    let Some(drops) = config_drops(config) else {
        return Some(failure_submit());
    };
    let state = ctx.player_state?;
    let now = ctx.clock.unix_seconds();
    let mut response = failure_submit();
    let result = state.write(Some(commander.0), |document| {
        let Some(world) = document.world.as_mut().filter(|world| world.valid()) else {
            return Err(());
        };
        let index = world
            .tasks
            .iter()
            .position(|task| task.id == request.task_id && task.submit_time == 0)
            .ok_or(())?;
        let required = number(config, "complete_parameter_num").unwrap_or(1);
        if task_progress(world, config) < required {
            return Err(());
        }
        if number(config, "complete_condition") == Some(2)
            && number(config, "item_retrieve") == Some(1)
        {
            let id = config["complete_parameter"][0].as_u64().ok_or(())? as u32;
            let held = world.world_items.get_mut(&id).ok_or(())?;
            *held = held.checked_sub(required).ok_or(())?;
        }
        let mut ledger = document.inventory.clone().unwrap_or_default();
        let costs: Vec<_> = drops
            .iter()
            .filter(|drop| matches!(drop.r#type, 1 | 2))
            .map(|drop| crate::inventory::ledger::Drop {
                kind: crate::inventory::ledger::DropKind::from_lua(drop.r#type),
                id: drop.id,
                count: u64::from(drop.number),
            })
            .collect();
        let world_item_drops: Vec<_> = drops.iter().filter(|drop| drop.r#type == 12).collect();
        if !costs.is_empty() {
            let snapshot = ctx.snapshot.ok_or(())?;
            let resources = snapshot.frame(11003).ok_or(())?;
            let items = snapshot.frame(15001).ok_or(())?;
            let inventory =
                crate::inventory::ledger::Inventory::from_login(&resources.payload, &items.payload)
                    .ok_or(())?;
            ledger = inventory.grant(&ledger, &costs).map_err(|_| ())?;
            document.inventory = Some(ledger);
        }
        for drop in world_item_drops {
            let current = world.world_items.get(&drop.id).copied().unwrap_or_default();
            world
                .world_items
                .insert(drop.id, current.saturating_add(drop.number));
        }
        world.tasks[index].progress = required;
        world.tasks[index].submit_time = now;
        let ship_ids = if world.world_fleets.is_empty() {
            world.ship_ids.clone()
        } else {
            world.world_fleets.values().flatten().copied().collect()
        };
        world.task_finish_count = world.task_finish_count.saturating_add(1);
        world.progress = world
            .progress
            .max(number(config, "complete_stage").unwrap_or(0));
        refresh_progress(world, ctx.gamedata.ok_or(())?);
        response = proto::Sc33208 {
            result: 0,
            drops: drops.clone(),
            exp: number(config, "exp").unwrap_or(0),
            intimacy: number(config, "intimacy").unwrap_or(0),
        };
        if drops.iter().any(|drop| drop.r#type == 5) {
            let mut dorm = crate::backyard::dorm_snapshot::read_dorm(ctx, document).ok_or(())?;
            for drop in drops.iter().filter(|drop| drop.r#type == 5) {
                if let Some(item) = dorm
                    .furniture_id_list
                    .iter_mut()
                    .find(|item| item.id == drop.id)
                {
                    item.count = item.count.checked_add(drop.number).ok_or(())?;
                } else {
                    dorm.furniture_id_list.push(proto::Furnitureinfo {
                        id: drop.id,
                        count: drop.number,
                        get_time: Some(now),
                    });
                }
            }
            crate::backyard::dorm_snapshot::save_dorm(document, &dorm);
        }
        if response.exp != 0 || response.intimacy != 0 {
            use prost::Message;
            let roster =
                crate::login::roster::Roster::new(ctx.snapshot.ok_or(())?, ctx.grant, document);
            let mut updated = Vec::new();
            for id in ship_ids {
                let source = document
                    .academy
                    .as_ref()
                    .and_then(|academy| academy.ship_updates.get(&id))
                    .cloned()
                    .or_else(|| {
                        crate::login::snapshot::normalize_snapshot_ship(&roster.ship_bytes(id)?)
                    })
                    .ok_or(())?;
                let mut ship = proto::Shipinfo::decode(source.as_slice()).map_err(|_| ())?;
                crate::fleet::naval_academy::add_ship_exp(
                    &mut ship,
                    response.exp,
                    ctx.gamedata.ok_or(())?,
                )
                .ok_or(())?;
                let cap = if ship.propose != 0 { 20_000 } else { 10_000 };
                let intimacy = document
                    .academy
                    .as_ref()
                    .and_then(|state| state.world_intimacy.get(&id))
                    .copied()
                    .unwrap_or(ship.intimacy);
                ship.intimacy = intimacy.saturating_add(response.intimacy).min(cap);
                let mut wire = crate::wire::WireMessage::parse(&source).ok_or(())?;
                let encoded = ship.encode_to_vec();
                let current = crate::wire::WireMessage::parse(&encoded).ok_or(())?;
                for tag in [3, 4, 11] {
                    if let Some(value) = current.last_varint(tag) {
                        wire.set_varint(tag, value);
                    }
                }
                updated.push((id, ship.intimacy, wire.encode()));
            }
            let academy = document.academy.get_or_insert_with(Default::default);
            for (id, intimacy, bytes) in updated {
                academy.ship_updates.insert(id, bytes);
                if response.intimacy > 0 {
                    academy.world_intimacy.insert(id, intimacy);
                }
            }
        }
        crate::ship::meta_character::record_training(ctx, document, |rule| {
            u32::from(rule["sub_type"].as_u64() == Some(308))
        });
        Ok::<_, ()>(())
    })?;
    if !matches!(result, Ok(())) {
        return Some(failure_submit());
    }
    Some(response)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_month_boundary_uses_regional_server_midnight() {
        assert_eq!(next_world_month(1_706_713_199, "JP"), 1_706_713_200);
        assert_eq!(next_world_month(1_706_713_199, "EN"), 1_706_770_800);
    }

    #[test]
    fn configured_world_task_drops_match_client_drop_payload() {
        let row = serde_json::json!({"show": {"1": {"1": 12, "2": 100, "3": 100}, "2": {"1": 12, "2": 101, "3": 5}}});
        let drops = config_drops(&row).unwrap();
        assert_eq!(drops.len(), 2);
        assert_eq!(
            (drops[0].r#type, drops[0].id, drops[0].number),
            (12, 100, 100)
        );
        assert_eq!(
            (drops[1].r#type, drops[1].id, drops[1].number),
            (12, 101, 5)
        );
    }
}
