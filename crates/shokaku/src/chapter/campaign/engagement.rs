use crate::{
    network::router::{Commander, Ctx},
    packet::{Packet, Required},
    player::document::PlayerDocument,
};
use prost::Message;
use serde::Deserialize;
use serde_json::Value;
use shokaku_core::proto;
use std::collections::BTreeSet;

use super::{
    encounters::advance_wave,
    fleet_selection::operation_cost_percent,
    operations::{OP_PRE_CLEAR, OP_SKIP_BATTLE, OpRequest, OpResponse},
    session::{
        AMBUSH, BOSS, ChapterCell, ChapterGroup, CurrentChapter, ELITE, ENEMY, FULL_HP, num,
        store_chapter,
    },
};

#[derive(Clone, PartialEq, Message)]
pub struct BattleRequest {
    #[prost(uint32, required, tag = "1")]
    pub(super) arg: u32,
}
impl Required for BattleRequest {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, Message)]
pub struct BattleResponse {
    #[prost(message, repeated, tag = "1")]
    pub(super) map_update: Vec<ChapterCell>,
}

pub struct BattleResult;
impl Packet for BattleResult {
    const REQUEST: u16 = 13106;
    const RESPONSE: u16 = 13105;
    type Request = BattleRequest;
    type Response = BattleResponse;
}

pub(super) fn skip_encounter(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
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
        .iter_mut()
        .find(|g| g.id == request.group_id)
        .ok_or(())?;
    let cell = chapter
        .cell_list
        .iter_mut()
        .find(|cell| {
            cell.pos == group.pos
                && [ENEMY, ELITE, BOSS].contains(&cell.item_type.unwrap_or_default())
                && cell.item_flag == Some(0)
        })
        .ok_or(())?;
    if request.act == OP_PRE_CLEAR
        && ctx
            .gamedata
            .ok_or(())?
            .expedition(cell.item_id.ok_or(())?)
            .and_then(|enemy| enemy.dungeon_id)
            != Some(0)
    {
        return Err(());
    }
    group.kill_count = group.kill_count.saturating_add(1);
    chapter.kill_count = chapter.kill_count.saturating_add(1);
    chapter.continuous_kill_count = chapter.continuous_kill_count.saturating_add(1);
    cell.item_flag = Some(1);
    response.map_update.push(cell.clone());
    let updates = advance_wave(chapter, Some(template));
    if request.act == OP_SKIP_BATTLE {
        doc.chapter_battle_update = BattleResponse {
            map_update: updates,
        }
        .encode_to_vec();
    } else {
        response.map_update.extend(updates);
    }
    Ok(())
}

fn battle_group<'a>(
    chapter: &'a CurrentChapter,
    enemy_id: u32,
    ships: &[u32],
) -> Option<&'a ChapterGroup> {
    if ships.is_empty() || ships.iter().collect::<BTreeSet<_>>().len() != ships.len() {
        return None;
    }
    chapter.main_group_list.iter().find(|group| {
        ships
            .iter()
            .any(|id| group.ship_list.iter().any(|ship| ship.id == *id))
            && ships.iter().all(|id| {
                std::iter::once(*group)
                    .chain(&chapter.submarine_group_list)
                    .chain(&chapter.support_group_list)
                    .any(|fleet| fleet.ship_list.iter().any(|ship| ship.id == *id))
            })
            && chapter.cell_list.iter().any(|cell| {
                cell.pos == group.pos
                    && cell.item_id == Some(enemy_id)
                    && [ENEMY, ELITE, BOSS, AMBUSH].contains(&cell.item_type.unwrap_or(0))
                    && cell.item_flag == Some(0)
            })
    })
}

pub(crate) fn battle_fleet(doc: &PlayerDocument, enemy_id: u32, ships: &[u32]) -> bool {
    doc.chapter_session
        .as_ref()
        .and_then(|bytes| CurrentChapter::decode(bytes.as_slice()).ok())
        .is_some_and(|chapter| battle_group(&chapter, enemy_id, ships).is_some())
}

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, Deserialize)]
pub(crate) struct ScenarioBattle {
    chapter_id: u32,
    chapter_start: u32,
    fleet_id: u32,
    enemy_id: u32,
    row: u32,
    column: u32,
}

pub(crate) fn battle_oil(
    doc: &PlayerDocument,
    enemy_id: u32,
    ships: &[u32],
    config: &crate::player::gamedata::GameData,
    ship_cost: impl Fn(u32) -> (u64, u64),
) -> Option<(ScenarioBattle, u64, u64)> {
    let chapter = CurrentChapter::decode(doc.chapter_session.as_ref()?.as_slice()).ok()?;
    let group = battle_group(&chapter, enemy_id, ships)?;
    let battle = ScenarioBattle {
        chapter_id: chapter.id,
        chapter_start: chapter.start_time,
        fleet_id: group.id,
        enemy_id,
        row: group.pos.row,
        column: group.pos.column,
    };
    let template = config.world_config("chapter_template", chapter.id);
    if template.is_some_and(|row| num(row, "model", 0) == 5) {
        return Some((battle, 0, 0));
    }
    let (start, end) = group
        .ship_list
        .iter()
        .filter(|ship| ship.hp_rant > 0)
        .map(|ship| ship_cost(ship.id))
        .fold((0u64, 0u64), |(start, end), (a, b)| (start + a, end + b));
    let limit = if chapter.loop_flag == Some(1) {
        let boss = config
            .expedition(enemy_id)
            .is_some_and(|row| matches!(row.kind, Some(94 | 99)));
        template
            .and_then(|row| row.get("use_oil_limit"))
            .and_then(|limits| {
                limits
                    .get(usize::from(boss))
                    .or_else(|| limits.get(if boss { "2" } else { "1" }))
            })
            .and_then(Value::as_u64)
            .unwrap_or(9999)
    } else {
        9999
    };
    let rate = operation_cost_percent(config, &chapter.operation_buff);
    Some((
        battle,
        start * rate / 100,
        end.min(limit.saturating_sub(start)) * rate / 100,
    ))
}

pub(crate) fn battle_is_boss(doc: &PlayerDocument, enemy_id: u32) -> bool {
    doc.chapter_session
        .as_ref()
        .and_then(|bytes| CurrentChapter::decode(bytes.as_slice()).ok())
        .is_some_and(|chapter| {
            chapter
                .cell_list
                .iter()
                .any(|cell| cell.item_id == Some(enemy_id) && cell.item_type == Some(BOSS))
        })
}

pub(crate) fn battle_flagship(doc: &PlayerDocument, enemy_id: u32) -> Option<u32> {
    let chapter = CurrentChapter::decode(doc.chapter_session.as_ref()?.as_slice()).ok()?;
    chapter
        .main_group_list
        .iter()
        .find(|group| {
            chapter.cell_list.iter().any(|cell| {
                cell.pos == group.pos && cell.item_id == Some(enemy_id) && cell.item_flag == Some(0)
            })
        })?
        .ship_list
        .first()
        .map(|ship| ship.id)
}

pub(crate) fn settle_battle(
    doc: &mut PlayerDocument,
    enemy_id: u32,
    score: u32,
    stats: &[proto::Statisticsinfo],
    template: Option<&Value>,
) -> bool {
    let ids: Vec<u32> = stats.iter().map(|stat| stat.ship_id).collect();
    if ids.is_empty() || score > 4 {
        return false;
    }
    let Some(mut chapter) = doc
        .chapter_session
        .as_ref()
        .and_then(|bytes| CurrentChapter::decode(bytes.as_slice()).ok())
    else {
        return false;
    };
    let Some(group_id) = battle_group(&chapter, enemy_id, &ids).map(|group| group.id) else {
        return false;
    };
    let mut position = None;
    for group in chapter
        .main_group_list
        .iter_mut()
        .filter(|group| group.id == group_id)
        .chain(&mut chapter.submarine_group_list)
        .chain(&mut chapter.support_group_list)
    {
        for ship in &mut group.ship_list {
            if let Some(stat) = stats.iter().find(|stat| stat.ship_id == ship.id) {
                ship.hp_rant = stat.hp_rest.min(FULL_HP);
            }
        }
        if group.id == group_id {
            group.bullet = group.bullet.saturating_sub(1);
            if score > 1 {
                group.kill_count = group.kill_count.saturating_add(1);
                position = Some(group.pos.clone());
            }
        }
    }
    let mut response = BattleResponse::default();
    if let Some(position) = position {
        if let Some(cell) = chapter
            .cell_list
            .iter_mut()
            .find(|cell| cell.pos == position && cell.item_id == Some(enemy_id))
        {
            cell.item_flag = Some(1);
            response.map_update.push(cell.clone());
        }
        chapter.kill_count = chapter.kill_count.saturating_add(1);
        chapter.continuous_kill_count = chapter.continuous_kill_count.saturating_add(1);
        response
            .map_update
            .extend(advance_wave(&mut chapter, template));
    } else {
        chapter.continuous_kill_count = 0;
    }
    doc.chapter_battle_update = response.encode_to_vec();
    store_chapter(doc, &chapter)
}

pub fn battle_result(
    ctx: &Ctx<'_>,
    commander: Commander,
    _request: BattleRequest,
) -> Option<BattleResponse> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        Ok::<_, ()>(
            BattleResponse::decode(std::mem::take(&mut doc.chapter_battle_update).as_slice())
                .unwrap_or_default(),
        )
    })?;
    result.ok()
}
