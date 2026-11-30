use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{
        Cs63202, Cs63204, Cs63206, Cs63208, Sc63203, Sc63205, Sc63207, Sc63209, Shipinfo,
        StrengthInfo,
    },
};
use prost::Message;

const INVALID: u32 = 1;
const DEFAULT_BLUEPRINT_ITEM_ID: u32 = 42_001;
const DEFAULT_BLUEPRINT_ITEM_EXP: u32 = 1;

pub struct FinishBlueprint;
impl Packet for FinishBlueprint {
    const REQUEST: u16 = 63202;
    const RESPONSE: u16 = 63203;
    type Request = Cs63202;
    type Response = Sc63203;
}

pub struct DevelopBlueprint;
impl Packet for DevelopBlueprint {
    const REQUEST: u16 = 63204;
    const RESPONSE: u16 = 63205;
    type Request = Cs63204;
    type Response = Sc63205;
}

pub struct StopBlueprint;
impl Packet for StopBlueprint {
    const REQUEST: u16 = 63206;
    const RESPONSE: u16 = 63207;
    type Request = Cs63206;
    type Response = Sc63207;
}

pub struct BlueprintCompat;
impl Packet for BlueprintCompat {
    const REQUEST: u16 = 63208;
    const RESPONSE: u16 = 63209;
    type Request = Cs63208;
    type Response = Sc63209;
}

pub(super) fn create_ship(
    ctx: &Ctx<'_>,
    doc: &crate::player::document::PlayerDocument,
    group: u32,
) -> Result<Shipinfo, ()> {
    let data = ctx.gamedata.ok_or(())?;
    let snapshot = ctx.snapshot.ok_or(())?;
    let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
    let id = roster
        .owned_ids()
        .iter()
        .chain(snapshot.owned_ship_ids())
        .chain(&doc.retired_ships)
        .chain(&doc.ship_advancement_removed)
        .max()
        .copied()
        .unwrap_or(0)
        .checked_add(1)
        .ok_or(())?;
    let mut config = crate::ship::grant::GrantConfig::default();
    config.ships.mode = crate::ship::grant::ShipMode::Groups;
    config.ships.groups = vec![group];
    config.level = crate::ship::grant::Maximum::Value(1);
    config.intimacy = crate::ship::grant::Maximum::Value(0);
    config.oath = false;
    config.retrofit = crate::ship::grant::Retrofit::None;
    config.strength = crate::ship::grant::Retrofit::None;
    config.id_offset = id.saturating_sub(group);
    config.create_time = ctx.clock.unix_seconds();
    let mut ship = crate::ship::grant::build_base(data, &config, None)
        .map_err(|_| ())?
        .ships
        .into_iter()
        .next()
        .ok_or(())?;
    ship.id = id;
    let template = data.ship_template(ship.template_id).ok_or(())?;
    ship.max_level = template.max_level.unwrap_or(ship.max_level);
    ship.skill_id_list.clear();
    for &id in &template.buff_list {
        add_skill(&mut ship, id);
    }
    ship.strength_list = vec![StrengthInfo { id: 0, exp: 0 }];
    Ok(ship)
}

pub(super) fn owned_blueprint(
    ctx: &Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    id: u32,
) -> Result<(u32, Shipinfo), ()> {
    let state = doc.technology_research.as_mut().ok_or(())?;
    state.migrate_blueprint_ship();
    let (&group, bytes) = state
        .unlocked_blueprint_ships
        .iter()
        .find(|(_, bytes)| Shipinfo::decode(bytes.as_slice()).is_ok_and(|ship| ship.id == id))
        .ok_or(())?;
    let mut ship = Shipinfo::decode(bytes.as_slice()).map_err(|_| ())?;
    let roster = crate::login::roster::Roster::new(ctx.snapshot.ok_or(())?, ctx.grant, doc);
    if let Some(bytes) = roster.ship_bytes(id) {
        let mut current = Shipinfo::decode(bytes.as_slice()).map_err(|_| ())?;
        if let Some(progress) = doc
            .academy
            .as_ref()
            .and_then(|academy| academy.ship_updates.get(&id))
            .and_then(|bytes| Shipinfo::decode(bytes.as_slice()).ok())
        {
            current.level = progress.level;
            current.exp = progress.exp;
            current.skill_id_list = progress.skill_id_list;
        }
        current.strength_list = ship.strength_list;
        ship = current;
    } else {
        return Err(());
    }
    Ok((group, ship))
}

pub(super) fn save_blueprint(
    doc: &mut crate::player::document::PlayerDocument,
    group: u32,
    ship: &Shipinfo,
) -> Result<(), ()> {
    let bytes = ship.encode_to_vec();
    doc.technology_research
        .as_mut()
        .ok_or(())?
        .unlocked_blueprint_ships
        .insert(group, bytes.clone());
    if let Some(saved) = doc.ship_advancement.get_mut(&ship.id) {
        *saved = bytes.clone();
    }
    if let Some(saved) = doc.ship_development.get_mut(&ship.id) {
        *saved = bytes.clone();
    }
    if let Some(saved) = doc
        .academy
        .as_mut()
        .and_then(|academy| academy.ship_updates.get_mut(&ship.id))
    {
        *saved = bytes;
    }
    Ok(())
}

pub(super) fn advance_blueprint(
    data: &crate::player::gamedata::GameData,
    ship: &mut Shipinfo,
    added_exp: u32,
) -> Result<(), ()> {
    let normal = data.blueprint_max_level(ship.template_id).ok_or(())?;
    let max = normal.saturating_add(data.blueprint_max_fate_level(ship.template_id).ok_or(())?);
    let (mut level, mut exp) = ship
        .strength_list
        .first()
        .map_or((0, 0), |row| (row.id, row.exp));
    if level >= max {
        return Err(());
    }
    exp = exp.saturating_add(added_exp);
    while level < max {
        let Some(row) = data.blueprint_level_config(ship.template_id, level) else {
            break;
        };
        let need = row.need_exp.unwrap_or(0);
        if need == 0 || exp < need {
            break;
        }
        if ship.level < row.need_lv.unwrap_or(0) {
            return Err(());
        }
        exp -= need;
        level += 1;
        if row.effect_breakout != 0 {
            let previous = data.ship_template(ship.template_id).ok_or(())?;
            let target = row.effect_breakout;
            let next = data.ship_template(target).ok_or(())?;
            if next.group_type != previous.group_type {
                return Err(());
            }
            ship.template_id = target;
            ship.max_level = ship.max_level.max(next.max_level.unwrap_or(0));
            ship.skill_id_list.retain(|s| {
                !previous.buff_list.contains(&s.skill_id) || next.buff_list.contains(&s.skill_id)
            });
            for &id in &next.buff_list {
                add_skill(ship, id);
            }
        }
        for id in crate::player::gamedata::value_entries_from(row.effect_skill.clone())
            .unwrap_or_default()
            .iter()
            .filter_map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()))
        {
            add_skill(ship, id);
        }
        let pair = crate::player::gamedata::value_entries_from(row.change_skill.clone())
            .unwrap_or_default();
        if let (Some(old), Some(new)) = (
            pair.first().and_then(|v| v.as_u64()),
            pair.get(1).and_then(|v| v.as_u64()),
        ) && let Some(skill) = ship
            .skill_id_list
            .iter_mut()
            .find(|s| u64::from(s.skill_id) == old)
        {
            skill.skill_id = u32::try_from(new).map_err(|_| ())?;
        }
    }
    if level == max {
        exp = 0;
    }
    ship.strength_list = vec![StrengthInfo { id: level, exp }];
    Ok(())
}

fn add_skill(ship: &mut Shipinfo, id: u32) {
    if !ship.skill_id_list.iter().any(|s| s.skill_id == id) {
        ship.skill_id_list.push(crate::proto::Shipskill {
            skill_id: id,
            skill_lv: 1,
            skill_exp: 0,
        });
    }
}

pub fn finish(ctx: &Ctx<'_>, commander: Commander, req: Cs63202) -> Option<Sc63203> {
    let data = ctx.gamedata?;
    let state = ctx.player_state?;
    let group = req.blueprint_id;
    if !data.is_blueprint(group) || data.ship_group(group).is_none() {
        return Some(Sc63203 {
            result: INVALID,
            ship: None,
        });
    }
    let result = state.write(Some(commander.0), |doc| {
        let research = doc.technology_research.as_ref().ok_or(())?;
        if research.blueprint_id != group
            || research.blueprint_started_at == 0
            || research.blueprint_ship.is_some()
            || research.unlocked_blueprint_ships.contains_key(&group)
        {
            return Err(());
        }
        let ship = create_ship(ctx, doc, group)?;
        let research = doc.technology_research.as_mut().ok_or(())?;
        research
            .unlocked_blueprint_ships
            .insert(group, ship.encode_to_vec());
        research.blueprint_id = 0;
        research.blueprint_started_at = 0;
        research.blueprint_paused.remove(&group);
        Ok(ship)
    })?;
    Some(match result {
        Ok(ship) => Sc63203 {
            result: 0,
            ship: Some(ship),
        },
        Err(_) => Sc63203 {
            result: INVALID,
            ship: None,
        },
    })
}

pub fn develop(ctx: &Ctx<'_>, commander: Commander, req: Cs63204) -> Option<Sc63205> {
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let resources = &snapshot.frame(11003)?.payload;
    let items = &snapshot.frame(15001)?.payload;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let (group, mut ship) = owned_blueprint(ctx, doc, req.ship_id)?;
        if req.count == 0 {
            return Err(());
        }
        let (item_id, configured_exp) = data
            .blueprint_item(ship.template_id)
            .unwrap_or((DEFAULT_BLUEPRINT_ITEM_ID, DEFAULT_BLUEPRINT_ITEM_EXP));
        let item_exp = configured_exp.max(1);
        let exp_add = req.count.checked_mul(item_exp).ok_or(())?;
        let inventory = Inventory::from_login(resources, items).ok_or(())?;
        let ledger = doc.inventory.get_or_insert_with(Default::default);
        *ledger = inventory
            .spend(
                ledger,
                &[Cost {
                    kind: DropKind::Item,
                    id: item_id,
                    count: u64::from(req.count),
                }],
            )
            .map_err(|_| ())?;
        advance_blueprint(data, &mut ship, exp_add)?;
        save_blueprint(doc, group, &ship)?;
        Ok(())
    })?;
    Some(Sc63205 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

pub fn stop(ctx: &Ctx<'_>, commander: Commander, req: Cs63206) -> Option<Sc63207> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let research = doc.technology_research.as_mut().ok_or(())?;
        if research.blueprint_id != req.blueprint_id
            || research.blueprint_started_at == 0
            || research.blueprint_ship.is_some()
        {
            return Err(());
        }
        research.blueprint_paused.insert(
            req.blueprint_id,
            ctx.clock
                .unix_seconds()
                .saturating_sub(research.blueprint_started_at),
        );
        research.blueprint_id = 0;
        research.blueprint_started_at = 0;
        Ok(())
    })?;
    Some(Sc63207 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

pub fn compat(ctx: &Ctx<'_>, _commander: Commander, req: Cs63208) -> Option<Sc63209> {
    let valid = ctx.gamedata.is_some_and(|data| {
        data.ship_template(req.blueprint_id)
            .is_some_and(|template| data.is_blueprint(template.group_type))
    });
    Some(Sc63209 {
        result: if valid { 0 } else { INVALID },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_blueprint_ship_survives_projection_and_restart_state() {
        let ship = Shipinfo {
            id: 77,
            template_id: 900302,
            strength_list: vec![StrengthInfo { id: 4, exp: 19 }],
            ..Default::default()
        };
        let saved = crate::fleet::technology_start::TechnologyResearchState {
            blueprint_id: 49905,
            blueprint_ship: Some(ship.encode_to_vec()),
            blueprint_level: 4,
            blueprint_exp: 19,
            ..Default::default()
        };
        assert!(saved.valid());
        let encoded = serde_json::to_vec(&saved).unwrap();
        let restored: crate::fleet::technology_start::TechnologyResearchState =
            serde_json::from_slice(&encoded).unwrap();
        let projection =
            crate::fleet::technology_queue_blueprint::blueprint_projection(&restored).unwrap();
        assert_eq!(projection.ship_id, 77);
        assert_eq!(projection.blue_print_level, 4);
        assert_eq!(projection.exp, 19);
        let ship = Shipinfo::decode(restored.blueprint_ship.unwrap().as_slice()).unwrap();
        assert_eq!(ship.strength_list[0].id, 4);
    }
}
