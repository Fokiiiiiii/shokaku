use crate::player::gamedata::GameData;
use serde_json::Value;

use super::session::{
    BOSS, BOX_CELL, ChapterCell, CurrentChapter, ELITE, ENEMY, NONE, STORY, json_number, json_pos,
    num, set_attachment, values,
};

pub(super) fn initialize_encounters(
    chapter: &mut CurrentChapter,
    template: &Value,
    data: &GameData,
) {
    spawn_boxes(chapter, template, 0);
    if let Some(events) = data.world_config("map_event_list", chapter.id) {
        let event_list = if chapter.loop_flag == Some(1) {
            "event_list_loop"
        } else {
            "event_list"
        };
        for id in values(events, event_list) {
            let Some(event) = data.world_config("map_event_template", id) else {
                continue;
            };
            let Some(position) = event.get("address").and_then(json_pos) else {
                continue;
            };
            let (flag, kind) = match (num(event, "preinstall", u32::MAX), num(event, "type", 0)) {
                (0, 1) if num(event, "memory", 0) != 0 => (0, 1),
                (3, kind @ (2 | 3)) => (3, kind),
                _ => continue,
            };
            if let Some(cell) = chapter
                .cell_list
                .iter_mut()
                .find(|cell| cell.pos == position && cell.item_type == Some(NONE))
            {
                set_attachment(cell, STORY, id);
                cell.item_flag = Some(flag);
                cell.item_data = Some(kind);
            }
        }
    }
}

fn spawn_boxes(chapter: &mut CurrentChapter, template: &Value, wave: usize) -> Vec<ChapterCell> {
    let count = values(template, "box_refresh")
        .get(wave)
        .copied()
        .unwrap_or(0);
    let mut updates = Vec::new();
    for entry in template
        .get("box_list")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if updates.len() >= count as usize {
            break;
        }
        if let Some(position) = json_pos(entry)
            && let Some(ids) = entry
                .get(2)
                .and_then(Value::as_array)
                .filter(|ids| !ids.is_empty())
            && let Some(id) = json_number(ids.get(wave % ids.len()))
            && let Some(cell) = chapter
                .cell_list
                .iter_mut()
                .find(|cell| cell.pos == position && cell.item_type == Some(NONE))
        {
            set_attachment(cell, BOX_CELL, id);
            updates.push(cell.clone());
        }
    }
    updates
}

pub(super) fn chapter_random_index(chapter_id: u32, kill_count: u32, total: u64) -> usize {
    if total == 0 {
        0
    } else {
        ((u64::from(chapter_id) * 31 + u64::from(kill_count)) % total) as usize
    }
}

fn weighted_enemy_id(template: &Value, chapter_id: u32, kill_count: u32) -> u32 {
    let candidates = template
        .get("expedition_id_weight_list")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|row| {
            let row = row.as_array()?;
            Some((
                u32::try_from(row.first()?.as_u64()?).ok()?,
                row.get(1)?.as_u64()?,
            ))
        })
        .filter(|(_, weight)| *weight > 0)
        .collect::<Vec<_>>();
    let total = candidates.iter().map(|(_, weight)| weight).sum::<u64>();
    if total == 0 {
        return candidates.first().map_or(0, |(id, _)| *id);
    }
    let mut pick = chapter_random_index(chapter_id, kill_count, total) as u64;
    for (id, weight) in candidates {
        if pick < weight {
            return id;
        }
        pick -= weight;
    }
    0
}

fn free_cells(chapter: &CurrentChapter, template: &Value, kind: u32) -> Vec<(u32, u32)> {
    template
        .get("grids")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|grid| {
            let fields = grid.as_array()?;
            if fields.get(3)?.as_u64()? != u64::from(kind) {
                return None;
            }
            Some((
                u32::try_from(fields.first()?.as_u64()?).ok()?,
                u32::try_from(fields.get(1)?.as_u64()?).ok()?,
            ))
        })
        .filter(|(row, column)| {
            !chapter
                .main_group_list
                .iter()
                .any(|group| group.pos.row == *row && group.pos.column == *column)
                && chapter.cell_list.iter().any(|cell| {
                    cell.pos.row == *row
                        && cell.pos.column == *column
                        && cell.item_type == Some(NONE)
                })
        })
        .collect()
}

pub(super) fn spawn_next_wave(chapter: &mut CurrentChapter, template: &Value) -> Vec<ChapterCell> {
    if chapter.cell_list.iter().any(|cell| {
        [ENEMY, ELITE].contains(&cell.item_type.unwrap_or(NONE)) && cell.item_flag == Some(0)
    }) {
        return Vec::new();
    }
    let enemy_refresh = values(template, "enemy_refresh");
    let elite_refresh = values(template, "elite_refresh");
    let mut cleared = chapter
        .cell_list
        .iter()
        .filter(|cell| {
            [ENEMY, ELITE].contains(&cell.item_type.unwrap_or(NONE)) && cell.item_flag == Some(1)
        })
        .count() as u32;
    let mut wave = 0;
    while wave < enemy_refresh.len() {
        let count =
            enemy_refresh[wave].saturating_add(elite_refresh.get(wave).copied().unwrap_or(0));
        if cleared < count {
            break;
        }
        cleared -= count;
        wave += 1;
    }
    if wave == 0 || wave >= enemy_refresh.len() {
        return Vec::new();
    }
    let mut spawned = Vec::new();
    for (row, column) in free_cells(chapter, template, ENEMY)
        .into_iter()
        .take(enemy_refresh[wave] as usize)
    {
        if let Some(cell) = chapter
            .cell_list
            .iter_mut()
            .find(|cell| cell.pos.row == row && cell.pos.column == column)
        {
            set_attachment(
                cell,
                ENEMY,
                weighted_enemy_id(template, chapter.id, chapter.kill_count),
            );
            spawned.push(cell.clone());
        }
    }
    let elite_ids = values(template, "elite_expedition_list");
    if !elite_ids.is_empty() {
        for (index, (row, column)) in free_cells(chapter, template, ELITE)
            .into_iter()
            .take(elite_refresh.get(wave).copied().unwrap_or(0) as usize)
            .enumerate()
        {
            if let Some(cell) = chapter
                .cell_list
                .iter_mut()
                .find(|cell| cell.pos.row == row && cell.pos.column == column)
            {
                let id = elite_ids[chapter_random_index(
                    chapter.id,
                    chapter.kill_count + index as u32,
                    elite_ids.len() as u64,
                )];
                set_attachment(cell, ELITE, id);
                spawned.push(cell.clone());
            }
        }
    }
    spawned.extend(spawn_boxes(chapter, template, wave));
    spawned
}

pub(super) fn spawn_boss(chapter: &mut CurrentChapter, template: &Value) -> Option<ChapterCell> {
    if chapter.kill_count < num(template, "boss_refresh", u32::MAX)
        || chapter
            .cell_list
            .iter()
            .any(|cell| cell.item_type == Some(BOSS))
    {
        return None;
    }
    let boss_ids = values(template, "boss_expedition_id");
    let (row, column) = free_cells(chapter, template, BOSS).into_iter().next()?;
    let cell = chapter
        .cell_list
        .iter_mut()
        .find(|cell| cell.pos.row == row && cell.pos.column == column)?;
    let id = boss_ids.first().copied()?;
    set_attachment(cell, BOSS, id);
    Some(cell.clone())
}

pub(super) fn advance_wave(
    chapter: &mut CurrentChapter,
    template: Option<&Value>,
) -> Vec<ChapterCell> {
    let Some(template) = template else {
        return Vec::new();
    };
    let mut update = spawn_next_wave(chapter, template);
    if let Some(boss) = spawn_boss(chapter, template) {
        update.push(boss);
    }
    update
}
