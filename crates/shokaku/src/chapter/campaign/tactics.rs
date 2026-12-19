use crate::{network::router::Ctx, player::document::PlayerDocument};
#[cfg(test)]
use prost::Message;
use serde_json::Value;

use super::{
    fleet_supply::repair_group,
    operations::{OpRequest, OpResponse, TacticAction},
    session::{
        AMBUSH, BOSS, ChapterGroup, ChapterPos, CurrentChapter, ELITE, ENEMY, FULL_HP, NONE,
        StrategyCount, json_number, misc_arg, num, pos, set_attachment,
    },
};
#[cfg(test)]
use super::{operations::OP_STRATEGY, session::ChapterCell};

pub(super) fn use_strategy(
    ctx: &Ctx<'_>,
    doc: &PlayerDocument,
    chapter: &mut CurrentChapter,
    request: &OpRequest,
    response: &mut OpResponse,
) -> Result<(), ()> {
    let id = request.arg1.ok_or(())?;
    let data = ctx.gamedata.ok_or(())?;
    let strategy = data.world_config("strategy_data_template", id).ok_or(())?;
    let kind = num(strategy, "type", 0);
    if matches!((kind, id), (2, 18) | (7, 1000 | 1001)) {
        let roster = crate::login::roster::Roster::new(ctx.snapshot.ok_or(())?, ctx.grant, doc);
        let template = data.chapter_templates.get(&chapter.id).ok_or(())?;
        response.ai_act_list.push(
            apply_targeted_strategy(chapter, template, request, |group, id| {
                group
                    .ship_list
                    .iter()
                    .filter(|ship| ship.hp_rant > 0)
                    .filter_map(|ship| data.ship_statistics(roster.ship(ship.id)?.template_id))
                    .flat_map(|ship| &ship.strategy_list)
                    .filter(|entry| entry[0] == id)
                    .fold(0u32, |sum, entry| sum.saturating_add(entry[1]))
            })
            .ok_or(())?,
        );
    } else {
        let index = chapter
            .main_group_list
            .iter()
            .position(|g| g.id == request.group_id)
            .ok_or(())?;
        match (kind, id) {
            (1, _) => {
                let group = &mut chapter.main_group_list[index];
                group.strategy_ids.retain(|id| {
                    data.world_config("strategy_data_template", *id)
                        .is_none_or(|row| num(row, "type", 0) != 1)
                });
                group.strategy_ids.push(id);
            }
            (11, _) => {
                // A special formation is kept on the client and chosen in battle from the
                // group's formation entry, so the server only checks that a ship it needs
                // is still afloat in this fleet.
                let roster =
                    crate::login::roster::Roster::new(ctx.snapshot.ok_or(())?, ctx.grant, doc);
                let groups = chapter.main_group_list[index]
                    .ship_list
                    .iter()
                    .filter(|ship| ship.hp_rant > 0)
                    .filter_map(|ship| data.ship_template(roster.ship(ship.id)?.template_id))
                    .map(|template| template.group_type);
                if !special_form_ready(strategy, groups) {
                    return Err(());
                }
            }
            (2, 4) => {
                let percent = strategy
                    .get("arg")
                    .and_then(|arg| arg.get("2").or_else(|| arg.get(1)))
                    .and_then(Value::as_u64)
                    .unwrap_or(10) as u32;
                repair_group(
                    &mut chapter.main_group_list[index],
                    FULL_HP * percent.min(100) / 100,
                    &mut response.ship_update,
                );
                if response.ship_update.is_empty() {
                    return Err(());
                }
                consume_strategy(&mut chapter.main_group_list[index], id);
            }
            (2, 9) => {
                let other = chapter
                    .main_group_list
                    .iter()
                    .position(|g| Some(g.id) == request.arg2)
                    .ok_or(())?;
                let a = chapter.main_group_list[index].pos.clone();
                let b = chapter.main_group_list[other].pos.clone();
                if a.row.abs_diff(b.row) + a.column.abs_diff(b.column) != 1 {
                    return Err(());
                }
                chapter.main_group_list[index].pos = b;
                chapter.main_group_list[other].pos = a;
                consume_strategy(&mut chapter.main_group_list[index], id);
            }
            _ => return Err(()),
        }
    }
    Ok(())
}

fn special_form_ready(strategy: &Value, mut groups: impl Iterator<Item = u32>) -> bool {
    let needed: Vec<u32> = strategy
        .get("arg")
        .and_then(Value::as_array)
        .map(|arg| {
            arg.iter()
                .filter_map(Value::as_u64)
                .map(|id| id as u32)
                .collect()
        })
        .unwrap_or_default();
    !needed.is_empty() && groups.any(|group| needed.contains(&group))
}

fn consume_strategy(group: &mut ChapterGroup, id: u32) {
    if let Some(row) = group.used_strategies.iter_mut().find(|row| row.id == id) {
        row.count = row.count.saturating_add(1);
    } else {
        group.used_strategies.push(StrategyCount { id, count: 1 });
    }
}

fn apply_targeted_strategy(
    chapter: &mut CurrentChapter,
    template: &Value,
    request: &OpRequest,
    available: impl Fn(&ChapterGroup, u32) -> u32,
) -> Option<TacticAction> {
    let id = request.arg1?;
    let support = matches!(id, 1000 | 1001);
    let groups = if support {
        &mut chapter.support_group_list
    } else {
        &mut chapter.main_group_list
    };
    let group = groups.iter_mut().find(|g| g.id == request.group_id)?;
    let spent = group
        .used_strategies
        .iter()
        .find(|row| row.id == id)
        .map_or(0, |row| row.count);
    if spent >= available(group, id) {
        return None;
    }
    let walkable = |point: &ChapterPos| target_is_walkable(template, point);
    let target = pos(request.arg2?, request.arg3?);
    if !walkable(&target) {
        return None;
    }
    let mut action = TacticAction {
        ai_pos: group.pos.clone(),
        target_pos: Some(target.clone()),
        act_type: Some(3),
        ..Default::default()
    };
    match id {
        18 | 1000 => {
            for cell in &mut chapter.cell_list {
                let in_area = cell.pos == target
                    || (id == 1000
                        && cell.pos.column == target.column
                        && cell.pos.row.checked_add(1) == Some(target.row));
                if in_area
                    && cell.item_flag == Some(0)
                    && matches!(cell.item_type, Some(ELITE | ENEMY))
                {
                    let previous = cell.item_data.unwrap_or(0);
                    cell.item_data = Some(previous.saturating_add(2000).min(9000).max(previous));
                    action.map_update.push(cell.clone());
                }
            }
        }
        1001 => {
            let destination = pos(request.arg4?, request.arg5?);
            if !walkable(&destination)
                || target
                    .row
                    .abs_diff(destination.row)
                    .saturating_add(target.column.abs_diff(destination.column))
                    != 1
                || chapter
                    .main_group_list
                    .iter()
                    .chain(&chapter.submarine_group_list)
                    .any(|g| g.pos == destination)
            {
                return None;
            }
            let source_index = chapter.cell_list.iter().position(|cell| {
                cell.pos == target
                    && cell.item_flag == Some(0)
                    && matches!(cell.item_type, Some(ELITE | ENEMY))
            })?;
            let destination_index = chapter
                .cell_list
                .iter()
                .position(|cell| cell.pos == destination && cell.item_type == Some(NONE))?;
            let mut moved = chapter.cell_list[source_index].clone();
            set_attachment(&mut chapter.cell_list[source_index], NONE, 0);
            moved.pos = destination.clone();
            chapter.cell_list[destination_index] = moved.clone();
            action.act_type = Some(4);
            action.target_pos = Some(destination);
            action.map_update.push(moved);
        }
        _ => return None,
    }
    let groups = if support {
        &mut chapter.support_group_list
    } else {
        &mut chapter.main_group_list
    };
    consume_strategy(groups.iter_mut().find(|g| g.id == request.group_id)?, id);
    Some(action)
}

fn target_is_walkable(template: &Value, point: &ChapterPos) -> bool {
    template
        .get("grids")
        .and_then(Value::as_array)
        .is_some_and(|grids| {
            grids.iter().any(|grid| {
                grid.get(0).and_then(Value::as_u64) == Some(u64::from(point.row))
                    && grid.get(1).and_then(Value::as_u64) == Some(u64::from(point.column))
                    && grid.get(2).and_then(Value::as_bool) != Some(false)
            })
        })
}

pub(super) fn support_strike(
    ctx: &Ctx<'_>,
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
    let score = request.arg1.filter(|score| *score <= 4).ok_or(())?;
    let group_id = if request.group_id == 0 {
        chapter
            .last_group
            .or_else(|| chapter.main_group_list.first().map(|g| g.id))
            .ok_or(())?
    } else {
        request.group_id
    };
    settle_sub_strike(chapter, template, group_id, score, response).ok_or(())?;
    Ok(())
}

fn settle_sub_strike(
    chapter: &mut CurrentChapter,
    template: &Value,
    group_id: u32,
    score: u32,
    response: &mut OpResponse,
) -> Option<()> {
    let buffs = misc_arg(template, "submarine_support_buff")?.as_array()?;
    if misc_arg(template, "submarine_support")
        .and_then(Value::as_u64)
        .unwrap_or(0)
        == 0
        || (chapter.support_group_list.is_empty() && score != 1)
        || chapter.sub_strike_score.is_some()
    {
        return None;
    }
    let group = chapter
        .main_group_list
        .iter_mut()
        .find(|group| group.id == group_id)?;
    if !chapter.support_group_list.is_empty() {
        group.bullet = group.bullet.saturating_sub(1);
    }
    chapter.sub_strike_score = Some(score);
    if let Some(buff) = buffs
        .iter()
        .find(|row| json_number(row.get(0)) == Some(score))
        .and_then(|row| json_number(row.get(1)))
    {
        chapter.buff_list.push(buff);
        response.buff_list.push(buff);
    }
    if score == 4
        && let Some(cell) = chapter.cell_list.iter_mut().find(|cell| {
            cell.pos == group.pos
                && cell.item_flag == Some(0)
                && matches!(cell.item_type, Some(ENEMY | ELITE | BOSS | AMBUSH))
        })
    {
        cell.item_flag = Some(1);
        response.map_update.push(cell.clone());
    }
    Some(())
}

#[cfg(test)]
#[test]
fn targeted_tactics_use_the_correct_group_and_persist_the_map_and_uses() {
    let fleet = |id| ChapterGroup {
        id,
        ..Default::default()
    };
    let cell = |row, column, kind| ChapterCell {
        pos: pos(row, column),
        item_type: Some(kind),
        item_flag: Some(0),
        ..Default::default()
    };
    let mut chapter = CurrentChapter {
        main_group_list: vec![fleet(1)],
        support_group_list: vec![fleet(2)],
        cell_list: vec![cell(1, 0, ENEMY), cell(0, 0, ELITE), cell(1, 1, NONE)],
        ..Default::default()
    };
    let template = serde_json::json!({"grids": [[1,0,true], [0,0,true], [1,1,true]]});
    let available = |_: &ChapterGroup, _: u32| 1;
    let mut request = OpRequest {
        act: OP_STRATEGY,
        group_id: 1,
        arg1: Some(18),
        arg2: Some(1),
        arg3: Some(0),
        ..Default::default()
    };
    let action = apply_targeted_strategy(&mut chapter, &template, &request, available).unwrap();
    assert_eq!(action.act_type, Some(3));
    assert_eq!(action.map_update.len(), 1);
    assert_eq!(action.map_update[0].item_data, Some(2000));
    let mut chapter = CurrentChapter::decode(chapter.encode_to_vec().as_slice()).unwrap();
    assert!(apply_targeted_strategy(&mut chapter, &template, &request, available).is_none());
    request.arg1 = Some(1000);
    assert!(apply_targeted_strategy(&mut chapter, &template, &request, available).is_none());
    request.group_id = 2;
    let action = apply_targeted_strategy(&mut chapter, &template, &request, available).unwrap();
    assert_eq!(action.map_update.len(), 2);
    assert_eq!(chapter.cell_list[0].item_data, Some(4000));
    request.arg1 = Some(1001);
    request.arg4 = Some(1);
    request.arg5 = Some(1);
    let action = apply_targeted_strategy(&mut chapter, &template, &request, available).unwrap();
    assert_eq!(action.act_type, Some(4));
    assert_eq!(chapter.cell_list[0].item_type, Some(NONE));
    assert_eq!(chapter.cell_list[2].item_data, Some(4000));
}

#[cfg(test)]
#[test]
fn special_formation_needs_a_listed_ship_group_afloat() {
    let strategy = serde_json::json!({"id": 80110, "type": 11, "arg": [80110]});
    assert!(special_form_ready(&strategy, [10117, 80110].into_iter()));
    assert!(!special_form_ready(&strategy, [10117].into_iter()));
    assert!(!special_form_ready(&strategy, std::iter::empty()));
    let empty = serde_json::json!({"id": 1, "type": 11, "arg": []});
    assert!(!special_form_ready(&empty, [80110].into_iter()));
}
