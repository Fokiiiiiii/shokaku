use crate::{network::router::Ctx, player::document::PlayerDocument};
use serde_json::Value;
use std::collections::{BTreeMap, VecDeque};

use super::{
    operations::{OpRequest, OpResponse},
    session::{
        AMBUSH, BOX_CELL, ChapterCell, ChapterGroup, ChapterPos, CurrentChapter, NONE, STORY,
        json_pos, num, pos, set_attachment, values,
    },
};

pub(super) fn move_fleet(
    ctx: &Ctx<'_>,
    doc: &PlayerDocument,
    chapter: &mut CurrentChapter,
    request: &OpRequest,
    response: &mut OpResponse,
) -> Result<(), ()> {
    let target = (request.arg1.unwrap_or(0), request.arg2.unwrap_or(0));
    let data = ctx
        .gamedata
        .ok_or(())?
        .chapter_templates
        .get(&chapter.id)
        .ok_or(())?;
    let Some(group_index) = chapter
        .main_group_list
        .iter()
        .position(|g| g.id == request.group_id)
    else {
        return Err(());
    };
    let start = (
        chapter.main_group_list[group_index].pos.row,
        chapter.main_group_list[group_index].pos.column,
    );
    let steps = path(chapter, start, target, data).ok_or(())?;
    let fleet = &chapter.main_group_list[group_index];
    let scouting = recon(ctx, doc, fleet);
    let ambushes = values(data, "ambush_expedition_list");
    let ambush_enabled = num(data, "is_ambush", 0) == 1
        && chapter.loop_flag != Some(1)
        && !chapter.main_group_list.iter().any(|group| {
            recon(ctx, doc, group).investigation >= f64::from(num(data, "avoid_require", 0))
        });
    for (offset, (r, c)) in steps.into_iter().enumerate() {
        let at = pos(r, c);
        response.move_path.push(at.clone());
        if ambush_enabled && let Some(id) = ambushes.first() {
            let (global, local) = ambush_bonus(data, &at);
            let ratio = f64::from(num(data, "investigation_ratio", 0));
            let scaled = ratio / (ratio + scouting.investigation).max(1.0);
            let step = fleet.step_count.saturating_add(offset as u32);
            let mut probability = 0.05 + scaled / 4.0 * f64::from(step) + global + local;
            if global + local == 0.0 {
                probability -= scouting.ambush_reduction;
            }
            if chance(probability)
                && let Some(cell) = chapter.cell_list.iter_mut().find(|cell| {
                    cell.pos == at && cell.item_type == Some(NONE) && cell.item_data != Some(1)
                })
            {
                set_attachment(cell, AMBUSH, *id);
                cell.item_flag = Some(2);
                response.map_update.push(cell.clone());
                break;
            }
        }
    }
    let steps = response.move_path.len() as u32;
    if let Some(at) = response.move_path.last() {
        let group = &mut chapter.main_group_list[group_index];
        group.pos = at.clone();
        group.step_count = group.step_count.saturating_add(steps);
    }
    chapter.move_step_count = chapter.move_step_count.saturating_add(steps);
    chapter.round = chapter.round.saturating_add(1);
    Ok(())
}

pub(super) fn path(
    chapter: &CurrentChapter,
    start: (u32, u32),
    goal: (u32, u32),
    template: &Value,
) -> Option<Vec<(u32, u32)>> {
    if start == goal {
        return None;
    }
    let grids = template.get("grids")?.as_array()?;
    let mut walkable = BTreeMap::new();
    for grid in grids {
        let fields = grid.as_array()?;
        let position = (
            u32::try_from(fields.first()?.as_u64()?).ok()?,
            u32::try_from(fields.get(1)?.as_u64()?).ok()?,
        );
        let forbidden = match fields.get(2) {
            None | Some(Value::Null | Value::Bool(true)) => 0,
            Some(Value::Number(mask)) => mask.as_u64()? & 15,
            _ => continue,
        };
        walkable.insert(position, forbidden);
    }
    if !walkable.contains_key(&goal) {
        return None;
    }
    let mut queue = VecDeque::from([start]);
    let mut prev = BTreeMap::new();
    while let Some(at) = queue.pop_front() {
        if at == goal {
            break;
        }
        let forbidden = walkable.get(&at).copied().unwrap_or_default();
        for (next, direction) in [
            ((at.0.wrapping_sub(1), at.1), 8),
            ((at.0 + 1, at.1), 4),
            ((at.0, at.1.wrapping_sub(1)), 2),
            ((at.0, at.1 + 1), 1),
        ] {
            if forbidden & direction != 0
                || !walkable.contains_key(&next)
                || prev.contains_key(&next)
                || chapter
                    .main_group_list
                    .iter()
                    .any(|g| (g.pos.row, g.pos.column) == next && next != start)
            {
                continue;
            }
            if chapter
                .cell_list
                .iter()
                .find(|c| (c.pos.row, c.pos.column) == next)
                .is_some_and(|cell| {
                    let active = !matches!(cell.item_flag, Some(1 | 4));
                    active
                        && ((cell.item_type == Some(BOX_CELL) && cell.item_id == Some(20001))
                            || (cell.item_type == Some(STORY) && cell.item_data == Some(2))
                            || (cell.item_type.unwrap_or(0) != NONE && next != goal))
                })
            {
                continue;
            }
            prev.insert(next, at);
            queue.push_back(next);
        }
    }
    if !prev.contains_key(&goal) {
        return None;
    }
    let mut out = vec![goal];
    let mut at = goal;
    while at != start {
        at = *prev.get(&at)?;
        if at != start {
            out.push(at);
        }
    }
    out.reverse();
    Some(out)
}

pub(super) fn handle_ambush(
    ctx: &Ctx<'_>,
    doc: &PlayerDocument,
    chapter: &mut CurrentChapter,
    request: &OpRequest,
    response: &mut OpResponse,
) -> Result<(), ()> {
    let template = ctx
        .gamedata
        .ok_or(())?
        .chapter_templates
        .get(&chapter.id)
        .ok_or(())?;
    let group = chapter
        .main_group_list
        .iter()
        .find(|g| g.id == request.group_id)
        .ok_or(())?;
    let evade = match request.arg1.unwrap_or(0) {
        0 => false,
        1 => {
            let recon = recon(ctx, doc, group);
            let (_, local) = ambush_bonus(template, &group.pos);
            let ratio = f64::from(num(template, "avoid_ratio", 0));
            let probability = recon.dodge / (recon.dodge + ratio).max(f64::EPSILON)
                + if local == 0.0 { recon.dodge_bonus } else { 0.0 };
            (chapter.id == 101 && local > 0.0) || chance(probability)
        }
        _ => return Err(()),
    };
    let cell = chapter
        .cell_list
        .iter_mut()
        .find(|cell| cell.pos == group.pos)
        .ok_or(())?;
    response
        .map_update
        .push(resolve_ambush(cell, evade).ok_or(())?);
    Ok(())
}

fn ambush_bonus(template: &Value, at: &ChapterPos) -> (f64, f64) {
    template
        .get("ambush_ratio_extra")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .fold((0.0, 0.0), |(global, local), row| {
            if row.as_array().is_some_and(|row| row.len() == 1) {
                (
                    row.get(0).and_then(Value::as_f64).unwrap_or(0.0) / 10_000.0,
                    local,
                )
            } else if json_pos(row).as_ref() == Some(at) {
                (
                    global,
                    row.get(2).and_then(Value::as_f64).unwrap_or(0.0) / 10_000.0,
                )
            } else {
                (global, local)
            }
        })
}

#[derive(Default)]
struct Recon {
    dodge: f64,
    investigation: f64,
    dodge_bonus: f64,
    ambush_reduction: f64,
}

fn recon(ctx: &Ctx<'_>, doc: &PlayerDocument, group: &ChapterGroup) -> Recon {
    let mut result = Recon::default();
    let Some((data, snapshot)) = ctx.gamedata.zip(ctx.snapshot) else {
        return result;
    };
    let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc).with_ship_index();
    for member in group.ship_list.iter().filter(|member| member.hp_rant > 0) {
        let Some(ship) = roster.effective_ship(member.id) else {
            continue;
        };
        let Some(row) = data.ship_statistics(ship.template_id) else {
            continue;
        };
        let attribute = |index: usize| {
            row.attrs.get(index).and_then(Value::as_f64).unwrap_or(0.0)
                + row
                    .attrs_growth
                    .get(index)
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0)
                    * f64::from(ship.level.saturating_sub(1))
                    / 1000.0
        };
        let dodge = attribute(8);
        result.dodge += dodge;
        result.investigation += dodge + attribute(4);
        for equip in ship.equip_info_list {
            if let Some(params) = data
                .world_config("equip_data_statistics", equip.id)
                .and_then(|row| row.get("equip_parameters"))
            {
                result.dodge_bonus = result
                    .dodge_bonus
                    .max(f64::from(num(params, "avoid_extra", 0)) / 10_000.0);
                result.ambush_reduction = result
                    .ambush_reduction
                    .max(f64::from(num(params, "ambush_extra", 0)) / 10_000.0);
            }
        }
    }
    result.dodge = result.dodge.powf(2.0 / 3.0);
    result.investigation = result.investigation.powf(2.0 / 3.0);
    result
}

fn chance(probability: f64) -> bool {
    probability >= 1.0
        || (probability > 0.0
            && getrandom::u32()
                .is_ok_and(|n| f64::from(n) / (f64::from(u32::MAX) + 1.0) < probability))
}

pub(super) fn resolve_ambush(cell: &mut ChapterCell, evade: bool) -> Option<ChapterCell> {
    if cell.item_type != Some(AMBUSH) || cell.item_flag != Some(2) {
        return None;
    }
    cell.item_flag = Some(if evade { 1 } else { 0 });
    let update = cell.clone();
    if evade {
        set_attachment(cell, NONE, 0);
        cell.item_data = Some(1);
    }
    Some(update)
}

pub(super) fn relocate_submarine(
    ctx: &Ctx<'_>,
    chapter: &mut CurrentChapter,
    request: &OpRequest,
    response: &mut OpResponse,
) -> Result<(), ()> {
    let target = pos(request.arg1.ok_or(())?, request.arg2.ok_or(())?);
    let template = ctx
        .gamedata
        .ok_or(())?
        .chapter_templates
        .get(&chapter.id)
        .ok_or(())?;
    if !template
        .get("grids")
        .and_then(Value::as_array)
        .is_some_and(|grids| {
            grids.iter().any(|grid| {
                grid.get(0).and_then(Value::as_u64) == Some(u64::from(target.row))
                    && grid.get(1).and_then(Value::as_u64) == Some(u64::from(target.column))
                    && grid.get(2).and_then(Value::as_bool) != Some(false)
            })
        })
    {
        return Err(());
    }
    let group = chapter
        .submarine_group_list
        .iter_mut()
        .find(|g| g.id == request.group_id)
        .ok_or(())?;
    group.pos = target.clone();
    group.start_pos = target.clone();
    response.move_path.push(target);
    Ok(())
}
