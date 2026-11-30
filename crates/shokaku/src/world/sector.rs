use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{player::gamedata::GameData, proto};

use super::{intro, state::WorldProgress};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sector {
    pub template: u32,
    pub enemies: BTreeMap<u32, (u32, u32)>,
    pub events: BTreeMap<u32, (u32, u32)>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub event_steps: BTreeMap<u32, usize>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub boxes: BTreeMap<u32, (u32, u32)>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub box_claimed: bool,
    pub secured: bool,
    #[serde(default)]
    pub award: u32,
    #[serde(default)]
    pub award_claimed: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Salvage {
    pub map: u32,
    pub round: u32,
    pub node: u32,
}

pub(crate) fn prepare(world: &mut WorldProgress, data: &GameData) {
    if world.map_id == 0 || world.has_scripted_battle() {
        return;
    }
    let random = data.world_config("world_chapter_random", world.map_id);
    let treasure = random.is_some_and(|row| row["entrance_ui"].as_u64() == Some(3));
    if world.map_template < 1_000_000 && !treasure {
        return;
    }
    let template = world.template();
    let port = random.is_some_and(|row| row["entrance_ui"].as_u64() == Some(1));
    let box_id = random
        .and_then(|row| row["hazard_level"].as_u64())
        .unwrap_or(1)
        .clamp(1, 6) as u32;
    if world
        .sectors
        .get(&world.map_id)
        .is_some_and(|sector| sector.template == template)
    {
        if !port {
            place_box(world, data, box_id);
        }
        place_task_events(world, data);
        return;
    }
    let grid = world.grid(Some(data));
    let mut cells: Vec<_> = grid
        .iter()
        .filter_map(|(&cell, &passable)| passable.then_some(cell))
        .filter(|cell| {
            *cell != (world.row, world.column)
                && !world.fleet_positions.values().any(|pos| pos == cell)
        })
        .collect();
    cells.sort_by_key(|&(r, c)| (r.abs_diff(world.row) + c.abs_diff(world.column), r, c));
    let mut cells = cells.into_iter().skip(2);
    let mut sector = Sector {
        template,
        ..Sector::default()
    };
    if !port && !treasure {
        let tier = data
            .world_config("world_chapter_template", template)
            .and_then(|row| row["difficulty"].as_u64())
            .unwrap_or(1)
            .saturating_sub(1) as usize;
        for (id, cell) in [210011, 210012, 210013, 210014]
            .into_iter()
            .cycle()
            .skip(tier % 4)
            .take(2)
            .zip(&mut cells)
        {
            sector.enemies.insert(id, cell);
        }
        for (id, cell) in [1, 106].into_iter().zip(&mut cells) {
            sector.events.insert(id, cell);
        }
    }
    world.sectors.insert(world.map_id, sector);
    if !port {
        place_box(world, data, box_id);
    }
    place_task_events(world, data);
}

fn place_box(world: &mut WorldProgress, data: &GameData, id: u32) {
    let Some(sector) = world.sectors.get(&world.map_id) else {
        return;
    };
    if sector.box_claimed
        || !sector.boxes.is_empty()
        || data.world_config("box_data_template", id).is_none()
    {
        return;
    }
    let position = world
        .grid(Some(data))
        .into_iter()
        .filter_map(|(cell, passable)| passable.then_some(cell))
        .filter(|cell| {
            *cell != (world.row, world.column)
                && !world.fleet_positions.values().any(|pos| pos == cell)
                && !sector
                    .enemies
                    .values()
                    .chain(sector.events.values())
                    .any(|pos| pos == cell)
        })
        .min_by_key(|&(row, col)| {
            (
                row.abs_diff(world.row) + col.abs_diff(world.column),
                row,
                col,
            )
        });
    if let (Some(cell), Some(sector)) = (position, world.sectors.get_mut(&world.map_id)) {
        sector.boxes.insert(id, cell);
    }
}

fn box_drop_pool(data: &GameData, id: u32, difficulty: u64) -> Option<u32> {
    let mut effect = data.world_config("box_data_template", id)?["effect_id"].as_u64()? as u32;
    for _ in 0..16 {
        let row = data.world_config("world_effect_data", effect)?;
        let params = row["effect_paramater"].as_array()?;
        match row["effect_type"].as_u64()? {
            7 => return Some(params.first()?.as_u64()? as u32),
            35 => {
                effect = params
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .find_map(|pair| {
                        let condition = pair[0].as_array()?;
                        let range = condition.get(1)?.as_u64()?..=condition.get(2)?.as_u64()?;
                        (condition.first()?.as_str()? == "difficulty"
                            && range.contains(&difficulty))
                        .then_some(pair[1].as_u64()? as u32)
                    })
                    .or_else(|| params.last()?.as_u64().map(|id| id as u32))?;
            }
            _ => return None,
        }
    }
    None
}

fn place_task_events(world: &mut WorldProgress, data: &GameData) {
    let mut events = Vec::new();
    let matches_map = |value: &serde_json::Value, id: u32| {
        value.as_array().is_none_or(|rows| {
            rows.iter().all(|entry| entry.as_u64() == Some(0))
                || rows
                    .iter()
                    .any(|entry| entry.as_u64() == Some(u64::from(id)))
        })
    };
    for task in world.tasks.iter().filter(|task| task.submit_time == 0) {
        let Some(row) = data.world_task(task.id) else {
            continue;
        };
        if row["complete_condition"].as_u64() != Some(8)
            || !matches_map(&row["following_random"], world.map_id)
            || !matches_map(&row["task_target_map"], world.template())
        {
            continue;
        }
        let Some(effect) = row["complete_parameter"][0].as_u64() else {
            continue;
        };
        if world.world_task_events.contains(&(effect as u32)) {
            continue;
        }
        let explicit = row["task_event"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|id| id.as_u64().map(|id| id as u32));
        let matching_effect = |row: &serde_json::Value| {
            row["effect"]
                .as_array()
                .is_some_and(|entries| entries.iter().any(|id| id.as_u64() == Some(effect)))
        };
        let mut explicit = explicit;
        let id = explicit
            .find(|&id| {
                data.world_config("world_event_data", id)
                    .is_some_and(matching_effect)
            })
            .or_else(|| {
                data.world_configs("world_event_data")
                    .find_map(|(id, row)| matching_effect(row).then_some(id))
            });
        events.extend(id);
    }
    if events.is_empty() {
        return;
    }
    let cells = world.grid(Some(data));
    let Some(sector) = world.sectors.get_mut(&world.map_id) else {
        return;
    };
    for id in events {
        if sector.events.contains_key(&id) {
            continue;
        }
        if let Some(&cell) = cells
            .keys()
            .filter(|cell| {
                **cell != (world.row, world.column)
                    && !sector
                        .enemies
                        .values()
                        .chain(sector.events.values())
                        .chain(sector.boxes.values())
                        .any(|at| at == *cell)
                    && !world.fleet_positions.values().any(|at| at == *cell)
            })
            .min_by_key(|(row, col)| row.abs_diff(world.row) + col.abs_diff(world.column))
        {
            sector.events.insert(id, cell);
        }
    }
}

pub(crate) fn attachments(
    world: &WorldProgress,
    data: Option<&GameData>,
    cells: &mut BTreeMap<(u32, u32), Vec<proto::Worlditeminfo>>,
) {
    let Some(sector) = world.sectors.get(&world.map_id) else {
        return;
    };
    for (&id, &cell) in &sector.enemies {
        cells.entry(cell).or_default().push(proto::Worlditeminfo {
            item_type: 6,
            item_id: Some(id),
            item_flag: Some(0),
            item_data: Some(1),
            ..Default::default()
        });
    }
    for (&id, &cell) in &sector.boxes {
        cells.entry(cell).or_default().push(proto::Worlditeminfo {
            item_type: 2,
            item_id: Some(id),
            item_flag: Some(0),
            item_data: Some(0),
            ..Default::default()
        });
    }
    for (&id, &cell) in &sector.events {
        let Some(row) = data.and_then(|data| data.world_config("world_event_data", id)) else {
            continue;
        };
        let effects = row["effect"]
            .as_array()
            .into_iter()
            .flatten()
            .skip(sector.event_steps.get(&id).copied().unwrap_or_default())
            .filter_map(|id| id.as_u64().map(|id| id as u32))
            .collect();
        cells.entry(cell).or_default().push(proto::Worlditeminfo {
            item_type: 22,
            item_id: Some(id),
            item_flag: Some(0),
            item_data: Some(0),
            effect_list: effects,
            ..Default::default()
        });
    }
}

pub(crate) fn battle(
    world: &WorldProgress,
    enemy: u32,
    ships: &[u32],
    submarines: &std::collections::BTreeSet<u32>,
) -> Option<(u32, u32)> {
    let cell = *world.sectors.get(&world.map_id)?.enemies.get(&enemy)?;
    let fleet = world.active_fleet.max(1);
    let members = world.world_fleets.get(&fleet).unwrap_or(&world.ship_ids);
    (ships.iter().any(|id| members.contains(id))
        && world.fleet_position(fleet) == cell
        && ships
            .iter()
            .all(|id| members.contains(id) || submarines.contains(id)))
    .then_some(cell)
}

pub(crate) fn finish(
    world: &mut WorldProgress,
    request: &proto::Cs40003,
    submarines: &std::collections::BTreeSet<u32>,
) -> Option<proto::Sc40004> {
    let ships: Vec<_> = request.statistics.iter().map(|stat| stat.ship_id).collect();
    battle(world, request.data, &ships, submarines)?;
    for stat in &request.statistics {
        if stat.hp_rest == 0 {
            world.broken_ships.insert(stat.ship_id);
            world.ship_hp.insert(stat.ship_id, 1000);
        } else {
            world.ship_hp.insert(stat.ship_id, stat.hp_rest.min(10_000));
        }
    }
    let mut reply = proto::Sc40004 {
        mvp: request
            .statistics
            .iter()
            .max_by_key(|stat| stat.damage_cause)
            .map_or(0, |stat| stat.ship_id),
        ..Default::default()
    };
    if request.score.unwrap_or_default() > 1 {
        world
            .sectors
            .get_mut(&world.map_id)?
            .enemies
            .remove(&request.data);
        let count = world.world_items.entry(100).or_default();
        *count = count.saturating_add(20);
        reply.drop_info.push(proto::Dropinfo {
            r#type: 12,
            id: 100,
            number: 20,
        });
    }
    Some(reply)
}

pub(crate) fn salvage_info(world: &WorldProgress, group_id: u32) -> proto::Groupcmdcollection {
    let mut cmd_collection = proto::Cmdcollection::default();
    if let Some(salvage) = world.salvage.get(&group_id) {
        cmd_collection.random_id = salvage.map;
        cmd_collection.progress =
            u32::from(world.map_id != salvage.map || world.round > salvage.round);
        cmd_collection.progress_list.push(salvage.node);
    }
    proto::Groupcmdcollection {
        group_id,
        cmd_collection,
    }
}

pub(crate) fn operation(
    world: &mut WorldProgress,
    request: &proto::Cs33103,
    response: &mut proto::Sc33104,
    data: &GameData,
) -> Option<()> {
    let group = if request.group_id == 0 {
        world.active_fleet.max(1)
    } else {
        request.group_id
    };
    if !world.fleet_exists(group) {
        return None;
    }
    match request.act {
        2 => {
            let cell = world.fleet_position(group);
            let sector = world.sectors.get_mut(&world.map_id)?;
            let id = sector
                .boxes
                .iter()
                .find_map(|(&id, &pos)| (pos == cell).then_some(id))?;
            let difficulty = data
                .world_config("world_chapter_template", sector.template)
                .and_then(|row| row["difficulty"].as_u64())
                .unwrap_or(1);
            let mut rewards = box_drop_pool(data, id, difficulty)
                .map(|pool| data.virtual_drop_pool(pool))
                .unwrap_or_default();
            rewards.retain(|item| item.r#type == 12 && item.number > 0);
            if rewards.is_empty() {
                rewards.push(proto::Dropinfo {
                    r#type: 12,
                    id: 100,
                    number: 20,
                });
            }
            sector.boxes.remove(&id);
            sector.box_claimed = true;
            for drop in &rewards {
                let count = world.world_items.entry(drop.id).or_default();
                *count = count.saturating_add(drop.number);
            }
            response.drop_list = rewards;
            let pos = proto::Chaptercellpos {
                row: cell.0,
                column: cell.1,
            };
            response.pos_list.push(
                world
                    .map_with_data(Some(data))
                    .pos_list
                    .into_iter()
                    .find(|entry| entry.pos == pos)
                    .unwrap_or_else(|| proto::Worldposinfo {
                        pos,
                        item_list: Vec::new(),
                    }),
            );
        }
        10 => {
            let pos = request.pos_list.first()?;
            let cell = (pos.row, pos.column);
            if world.fleet_position(group) != cell {
                return None;
            }
            let sector = world.sectors.get_mut(&world.map_id)?;
            let id = sector
                .events
                .iter()
                .find_map(|(&id, &at)| (at == cell).then_some(id))?;
            let row = data.world_config("world_event_data", id)?;
            let effects = row["effect"].as_array()?;
            let step = sector.event_steps.get(&id).copied().unwrap_or_default();
            let effect = effects.get(step)?.as_u64()? as u32;
            if request.act_arg_1.is_some_and(|id| id != effect) {
                return None;
            }
            let kind = data.world_config("world_effect_data", effect)?["effect_type"].as_u64()?;
            match (id, kind) {
                (106, 49) => {
                    if world.salvage.contains_key(&group)
                        || world.fleet_commanders.get(&group).is_none_or(Vec::is_empty)
                    {
                        return None;
                    }
                    world.salvage.insert(
                        group,
                        Salvage {
                            map: world.map_id,
                            round: world.round,
                            node: 101,
                        },
                    );
                    response
                        .cmd_collection_list
                        .push(salvage_info(world, group));
                }
                (1, 11) => {
                    let count = world.world_items.entry(100).or_default();
                    *count = count.saturating_add(20);
                    response.drop_list.push(proto::Dropinfo {
                        r#type: 12,
                        id: 100,
                        number: 20,
                    });
                }
                _ => {}
            }
            let sector = world.sectors.get_mut(&world.map_id)?;
            if step + 1 < effects.len() {
                sector.event_steps.insert(id, step + 1);
            } else {
                sector.event_steps.remove(&id);
                sector.events.remove(&id);
            }
            world.world_task_events.insert(effect);
            response.event_id = effect;
            response.pos_list.push(
                world
                    .map_with_data(Some(data))
                    .pos_list
                    .into_iter()
                    .find(|entry| entry.pos == *pos)
                    .unwrap_or_else(|| proto::Worldposinfo {
                        pos: pos.clone(),
                        item_list: Vec::new(),
                    }),
            );
        }
        25 => {
            if request.act_arg_1 != Some(world.map_id) {
                return None;
            }
            let row = data.world_config("world_chapter_random", world.map_id)?;
            let template_id = world.template();
            let sector = world.sectors.get_mut(&world.map_id)?;
            if sector.secured
                || !sector.enemies.is_empty()
                || row["complete_effect"].as_u64().unwrap_or(0) == 0
            {
                return None;
            }
            sector.secured = true;
            let template = data.world_config("world_chapter_template", template_id)?;
            let difficulty = template["difficulty"].as_u64().unwrap_or(0);
            if let Some((award, reward)) = data
                .world_configs("world_event_complete")
                .find(|(_, row)| row["chapter_num"].as_u64() == Some(difficulty))
            {
                sector.award = award;
                if let Some([id, count, ..]) =
                    reward["event_reward_slgbuff"].as_array().map(Vec::as_slice)
                    && let (Some(id), Some(count)) = (id.as_u64(), count.as_u64())
                {
                    let stack = world.world_buffs.entry(id as u32).or_default();
                    *stack = stack.saturating_add(count as u32);
                    sector.award_claimed = true;
                }
            }
        }
        26 => {
            if world.has_scripted_battle() || world.map_id == 1 {
                return None;
            }
            let row = data.world_config("world_chapter_template_reset", world.template());
            let map = row
                .and_then(|row| row["transport"].as_u64())
                .filter(|&id| id != 0)
                .unwrap_or(1) as u32;
            let entrance = row
                .and_then(|row| row["transport_colormask"].as_u64())
                .filter(|&id| id != 0)
                .unwrap_or(1) as u32;
            let template = data.world_config("world_chapter_random", map)?["template_id"][0][0]
                .as_u64()? as u32;
            let port = data.world_config("world_chapter_template", template)?;
            if let Some(row) = row {
                for (key, reset) in [
                    ("reset_item", &mut world.world_items),
                    ("reset_buff", &mut world.world_buffs),
                ] {
                    for id in row[key]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|id| id.as_u64())
                    {
                        reset.remove(&(id as u32));
                    }
                }
                for id in row["reset_map"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|id| id.as_u64())
                {
                    world.sectors.remove(&(id as u32));
                }
                for id in row["reset_trigger"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|id| id.as_u64())
                {
                    world.world_task_events.remove(&(id as u32));
                }
            }
            let cell = port["port_id"][1]
                .as_str()
                .and_then(|value| {
                    let (row, col) = value.split_once(' ')?;
                    Some((row.parse().ok()?, col.parse().ok()?))
                })
                .map_or((5, 3), |(row, col): (u32, u32)| {
                    (row, col.saturating_add(1))
                });
            intro::transfer(world, map, entrance, template, cell, response);
            prepare(world, data);
        }
        28 => {
            let salvage = world.salvage.get(&group)?;
            if world.map_id == salvage.map && world.round <= salvage.round {
                return None;
            }
            world.salvage.remove(&group);
            let count = world.world_items.entry(100).or_default();
            *count = count.saturating_add(20);
            response.drop_list.push(proto::Dropinfo {
                r#type: 12,
                id: 100,
                number: 20,
            });
            response
                .cmd_collection_list
                .push(salvage_info(world, group));
        }
        _ => return None,
    }
    Some(())
}
