use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::Ctx,
    player::{document::PlayerDocument, gamedata::GameData},
};
use serde_json::Value;
use shokaku_core::proto;
use std::collections::BTreeMap;

use super::{
    operations::{OpRequest, OpResponse},
    session::{ChapterGroup, ChapterShip, CurrentChapter, FULL_HP, json_number, num, values},
};

pub(crate) fn repair_count(doc: &PlayerDocument, now: u32, baseline: Option<&[u8]>) -> u32 {
    let day = crate::meowfficer::economy::day(now, &doc.region);
    match doc.chapter_repairs {
        Some((saved, count)) if saved == day => count,
        Some(_) => 0,
        None => baseline
            .and_then(crate::wire::WireMessage::parse)
            .and_then(|packet| u32::try_from(packet.last_varint(1)?).ok())
            .unwrap_or(0),
    }
}

pub(super) fn repair_fleets(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    chapter: &mut CurrentChapter,
    response: &mut OpResponse,
) -> Result<(), ()> {
    let now = ctx.clock.unix_seconds();
    let repairs = repair_count(doc, now, ctx.snapshot.and_then(|s| s.payload(13000)));
    if repairs >= 3 {
        return Err(());
    }
    if repairs >= 1 {
        let snapshot = ctx.snapshot.ok_or(())?;
        let inventory = Inventory::from_login(
            snapshot.payload(11003).ok_or(())?,
            snapshot.payload(15001).ok_or(())?,
        )
        .ok_or(())?;
        doc.inventory = Some(
            inventory
                .spend(
                    &doc.inventory.clone().unwrap_or_default(),
                    &[Cost {
                        kind: DropKind::Resource,
                        id: 4,
                        count: 100,
                    }],
                )
                .map_err(|_| ())?,
        );
    }
    for group in &mut chapter.main_group_list {
        repair_group(group, FULL_HP, &mut response.ship_update);
    }
    if response.ship_update.is_empty() {
        return Err(());
    }
    doc.chapter_repairs = Some((
        crate::meowfficer::economy::day(now, &doc.region),
        repairs + 1,
    ));
    Ok(())
}

pub(super) fn repair_group(group: &mut ChapterGroup, amount: u32, updates: &mut Vec<ChapterShip>) {
    for ship in &mut group.ship_list {
        if ship.hp_rant < FULL_HP && (ship.hp_rant != 0 || amount == FULL_HP) {
            ship.hp_rant = ship.hp_rant.saturating_add(amount).min(FULL_HP);
            updates.push(ship.clone());
        }
    }
}

pub(super) fn resupply_fleet(
    ctx: &Ctx<'_>,
    doc: &PlayerDocument,
    chapter: &mut CurrentChapter,
    request: &OpRequest,
) -> Result<(), ()> {
    let data = ctx.gamedata.ok_or(())?;
    let template = data.chapter_templates.get(&chapter.id).ok_or(())?;
    let group = chapter
        .main_group_list
        .iter()
        .find(|group| group.id == request.group_id)
        .ok_or(())?;
    let roster = crate::login::roster::Roster::new(ctx.snapshot.ok_or(())?, ctx.grant, doc)
        .with_ship_index();
    let max = fleet_ammo(group, template, data, &roster, false);
    supply_group(chapter, request.group_id, max).ok_or(())?;
    Ok(())
}

pub(super) fn supply_group(chapter: &mut CurrentChapter, group_id: u32, max: u32) -> Option<()> {
    let group = chapter
        .main_group_list
        .iter_mut()
        .find(|g| g.id == group_id)?;
    let cell = chapter
        .cell_list
        .iter_mut()
        .find(|cell| cell.pos == group.pos && matches!(cell.item_type, Some(3 | 26)))?;
    let stock = cell.item_id?;
    let amount = stock.min(max.saturating_sub(group.bullet));
    if amount == 0 {
        return None;
    }
    cell.item_id = Some(stock - amount);
    group.bullet += amount;
    Some(())
}

pub(super) fn fleet_ammo(
    group: &ChapterGroup,
    template: &Value,
    data: &GameData,
    roster: &crate::login::roster::Roster<'_>,
    submarine: bool,
) -> u32 {
    let category = |ship: &proto::Shipinfo| match data
        .ship_statistics(ship.template_id)
        .and_then(|stats| stats.kind)
    {
        Some(1 | 2 | 3 | 9 | 11 | 18 | 19 | 20 | 23) => 1,
        Some(4 | 5 | 6 | 7 | 10 | 12 | 13 | 21 | 24) => 2,
        Some(8 | 17 | 22) => 3,
        _ => 0,
    };
    let ships: Vec<_> = group
        .ship_list
        .iter()
        .filter_map(|member| roster.effective_ship(member.id))
        .collect();
    let bonuses = ships.iter().map(|ship| {
        let kind = category(ship);
        let team_size = ships.iter().filter(|other| category(other) == kind).count() as u32;
        ship_ammo(data, ship, team_size)
    });
    if submarine {
        bonuses.fold(num(template, "ammo_submarine", 5), u32::saturating_add)
    } else {
        num(template, "ammo_total", 5).saturating_add(bonuses.max().unwrap_or(0))
    }
}

fn ship_ammo(data: &GameData, ship: &proto::Shipinfo, team_size: u32) -> u32 {
    let mut ammo = data
        .ship_statistics(ship.template_id)
        .map_or(0, |row| row.ammo);
    let mut skills: BTreeMap<_, _> = ship
        .skill_id_list
        .iter()
        .map(|skill| (skill.skill_id, skill.skill_lv))
        .collect();
    for equip in ship.equip_info_list.iter().filter(|equip| equip.id != 0) {
        if let Some(row) = data.world_config("equip_data_statistics", equip.id) {
            ammo =
                ammo.saturating_add(row.get("equip_parameters").map_or(0, |p| num(p, "ammo", 0)));
            if let Some(skill) = row.get("skill_id").and_then(|rows| rows.get(0))
                && let Some((id, level)) = json_number(skill.get(0)).zip(json_number(skill.get(1)))
            {
                skills.insert(id, level);
            }
        }
    }
    for (id, level) in skills {
        if let Some(row) = id
            .checked_mul(100)
            .and_then(|id| id.checked_add(level))
            .and_then(|key| data.world_config("skill_benefit_template", key))
        {
            let limits = values(row, "limit");
            let active = match num(row, "type", 0) {
                2 => limits.first().is_none_or(|limit| *limit == team_size),
                3 => ship
                    .equip_info_list
                    .iter()
                    .any(|equip| limits.contains(&equip.id)),
                _ => false,
            };
            if active {
                ammo = ammo.saturating_add(values(row, "effect").first().copied().unwrap_or(0));
            }
        }
    }
    ammo
}
