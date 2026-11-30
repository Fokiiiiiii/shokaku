use crate::{
    inventory::ledger::{Drop, DropKind, Inventory},
    network::router::Ctx,
    player::{document::PlayerDocument, gamedata::GameData},
};

use shokaku_core::proto;

use super::{
    fleet_supply::fleet_ammo,
    operations::{OpRequest, OpResponse},
    session::{
        BOX_CELL, ChapterCell, CurrentChapter, ENEMY, NONE, STORY, StrategyCount, json_number, num,
        pos, set_attachment,
    },
};

pub(super) fn collect_box(chapter: &mut CurrentChapter, group_id: u32) -> Option<ChapterCell> {
    let group = chapter
        .main_group_list
        .iter()
        .find(|group| group.id == group_id)?;
    let coordinates = (group.pos.row, group.pos.column);
    let cell = chapter
        .cell_list
        .iter_mut()
        .find(|cell| (cell.pos.row, cell.pos.column) == coordinates)
        .filter(|cell| cell.item_type == Some(BOX_CELL) && cell.item_flag == Some(0))?;
    let collected = cell.clone();
    set_attachment(cell, NONE, 0);
    cell.extra_id = Some(0);
    Some(collected)
}

fn box_drops(data: &GameData, id: u32) -> Option<Vec<proto::Dropinfo>> {
    if let Some(pack) = data.world_config("drop_packs", id) {
        return pack
            .get("drops")
            .or_else(|| pack.get("fixed"))?
            .as_array()?
            .iter()
            .map(|drop| {
                Some(proto::Dropinfo {
                    r#type: json_number(drop.get(0))?,
                    id: json_number(drop.get(1))?,
                    number: json_number(drop.get(2))?,
                })
            })
            .collect();
    }
    if id == 10001 {
        return Some(vec![proto::Dropinfo {
            r#type: 1,
            id: 1,
            number: 20,
        }]);
    }
    None
}

pub(super) fn open_box(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    chapter: &mut CurrentChapter,
    group_id: u32,
    response: &mut OpResponse,
) -> Option<()> {
    let data = ctx.gamedata?;
    let box_cell = collect_box(chapter, group_id)?;
    let config = data.world_config("box_data_template", box_cell.item_id?)?;
    let effect = num(config, "effect_id", 0);
    let extra = num(config, "effect_arg", 0);
    let group = chapter
        .main_group_list
        .iter_mut()
        .find(|group| group.id == group_id)?;
    match num(config, "type", 0) {
        1 => {
            response.drop_list = box_drops(data, effect)?;
            if extra != 0 {
                response.extra_drop_list = box_drops(data, extra)?;
            }
            let inventory = Inventory::from_login(
                ctx.snapshot?.payload(11003)?,
                ctx.snapshot?.payload(15001)?,
            )?;
            let ledger = doc.inventory.clone().unwrap_or_default();
            let drops = response
                .drop_list
                .iter()
                .chain(&response.extra_drop_list)
                .map(|drop| Drop {
                    kind: DropKind::from_lua(drop.r#type),
                    id: drop.id,
                    count: u64::from(drop.number),
                })
                .collect::<Vec<_>>();
            doc.inventory = Some(inventory.grant(&ledger, &drops).ok()?);
        }
        2 => {
            if let Some(strategy) = group
                .box_strategies
                .iter_mut()
                .find(|entry| entry.id == effect)
            {
                strategy.count = strategy.count.saturating_add(extra);
            } else {
                group.box_strategies.push(StrategyCount {
                    id: effect,
                    count: extra,
                });
            }
        }
        5 if data.expedition(effect).is_some() => {
            let cell = chapter
                .cell_list
                .iter_mut()
                .find(|cell| cell.pos == box_cell.pos)?;
            set_attachment(cell, ENEMY, effect);
            response.map_update.push(cell.clone());
        }
        6 => {
            let roster =
                crate::login::roster::Roster::new(ctx.snapshot?, ctx.grant, doc).with_ship_index();
            let max = fleet_ammo(
                group,
                data.chapter_templates.get(&chapter.id)?,
                data,
                &roster,
                false,
            );
            group.bullet += effect.min(max.saturating_sub(group.bullet));
        }
        _ => return None,
    }
    Some(())
}

pub(super) fn activate_story(
    chapter: &mut CurrentChapter,
    request: &OpRequest,
    response: &mut OpResponse,
) -> Result<(), ()> {
    let at = chapter
        .main_group_list
        .iter()
        .find(|g| g.id == request.group_id)
        .ok_or(())?
        .pos
        .clone();
    let cell = chapter
        .cell_list
        .iter_mut()
        .find(|cell| cell.pos == at && cell.item_type == Some(STORY) && cell.item_flag == Some(0))
        .ok_or(())?;
    cell.item_flag = Some(1);
    response.map_update.push(cell.clone());
    Ok(())
}

pub(super) fn toggle_barrier(
    ctx: &Ctx<'_>,
    chapter: &mut CurrentChapter,
    request: &OpRequest,
) -> Result<(), ()> {
    let position = pos(request.arg1.ok_or(())?, request.arg2.ok_or(())?);
    let data = ctx.gamedata.ok_or(())?;
    let (id, _) = data
        .world_table("box_data_template")
        .ok_or(())?
        .iter()
        .find(|(_, row)| num(row, "type", u32::MAX) == 0)
        .ok_or(())?;
    let cell = chapter
        .cell_list
        .iter_mut()
        .find(|cell| cell.pos == position)
        .ok_or(())?;
    if cell.item_type == Some(BOX_CELL) && cell.item_id == Some(*id) && cell.item_flag == Some(0) {
        cell.item_flag = Some(1);
        chapter.model_act_count = Some(chapter.model_act_count.unwrap_or(0).saturating_add(1));
    } else {
        if cell.item_type != Some(NONE) && cell.item_flag != Some(1) {
            return Err(());
        }
        set_attachment(cell, BOX_CELL, *id);
        chapter.model_act_count = Some(chapter.model_act_count.unwrap_or(0).saturating_sub(1));
    }
    Ok(())
}
