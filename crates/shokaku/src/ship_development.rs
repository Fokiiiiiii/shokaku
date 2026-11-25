use crate::{
    gamedata::TransformTemplate,
    inventory::{Cost, Drop, DropKind, Inventory},
    packet::Packet,
    player::store::StoreError,
    proto::{self, Shipinfo},
    router::{Commander, Ctx},
};
use prost::Message;
use serde_json::Value;
use std::collections::BTreeSet;

const QUICK_FINISH_ITEM: u32 = 15_003;
const MAX_MOD_MATERIALS: usize = 12;
const MAX_DEVELOPED_SHIPS: usize = 1_024;
const ATTR_IDS: [u32; 5] = [2, 3, 4, 5, 6];

pub struct QuickFinish;
impl Packet for QuickFinish {
    const REQUEST: u16 = 12_008;
    const RESPONSE: u16 = 12_009;
    type Request = proto::Cs12008;
    type Response = proto::Sc12009;
}

pub struct Remould;
impl Packet for Remould {
    const REQUEST: u16 = 12_011;
    const RESPONSE: u16 = 12_012;
    type Request = proto::Cs12011;
    type Response = proto::Sc12012;
}

pub struct ModShip;
impl Packet for ModShip {
    const REQUEST: u16 = 12_017;
    const RESPONSE: u16 = 12_018;
    type Request = proto::Cs12017;
    type Response = proto::Sc12018;
}

pub struct ShipMaintenance;
impl Packet for ShipMaintenance {
    const REQUEST: u16 = 12_020;
    const RESPONSE: u16 = 12_021;
    type Request = proto::Cs12020;
    type Response = proto::Sc12021;
}

pub fn quick_finish(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs12008,
) -> Option<proto::Sc12009> {
    let snapshot = ctx.snapshot?;
    let base = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let outcome = ctx.player_state?.write(Some(commander.0), |doc| {
        let baseline = snapshot
            .frames()
            .find(|frame| frame.packet_id == 12024)
            .and_then(|frame| proto::Sc12024::decode(frame.payload.as_slice()).ok())
            .map_or_else(Vec::new, |state| state.worklist_list);
        let baseline_count = baseline.len();
        let mut selected = BTreeSet::new();
        let mut positions = Vec::new();
        for pos in request.pos_list {
            if pos == 0 || !selected.insert(pos) {
                continue;
            }
            let index = usize::try_from(pos - 1).map_err(|_| ())?;
            if index < baseline_count {
                let build = baseline.get(index).ok_or(())?;
                let finish_time = doc
                    .ship_build_updates
                    .get(&pos)
                    .copied()
                    .unwrap_or(build.finish_time);
                if finish_time <= ctx.clock.unix_seconds() {
                    continue;
                }
                doc.ship_build_updates.insert(pos, ctx.clock.unix_seconds());
            } else {
                let local = index - baseline_count;
                let build = doc.ship_builds.get_mut(local).ok_or(())?;
                if build.finish_time <= ctx.clock.unix_seconds() {
                    continue;
                }
                build.finish_time = ctx.clock.unix_seconds();
            }
            positions.push(pos);
        }
        if positions.is_empty() {
            return Err(());
        }
        let ledger = base
            .spend(
                &doc.inventory.clone().unwrap_or_default(),
                &positions
                    .iter()
                    .map(|_| Cost {
                        kind: DropKind::Item,
                        id: QUICK_FINISH_ITEM,
                        count: 1,
                    })
                    .collect::<Vec<_>>(),
            )
            .map_err(|_| ())?;
        doc.inventory = Some(ledger);
        let now = ctx.clock.unix_seconds();
        let mut placed_finish = now;
        for index in 0..baseline_count + doc.ship_builds.len() {
            let position = u32::try_from(index + 1).map_err(|_| ())?;
            let (finish, duration) = if index < baseline_count {
                let build = baseline.get(index).ok_or(())?;
                (
                    doc.ship_build_updates
                        .get(&position)
                        .copied()
                        .unwrap_or(build.finish_time),
                    build.time,
                )
            } else {
                let build = doc.ship_builds.get(index - baseline_count).ok_or(())?;
                (build.finish_time, crate::ship_packets::BUILDING_TIME)
            };
            let started_at = finish.saturating_sub(duration);
            if started_at > now {
                let next_finish = placed_finish.saturating_add(duration);
                if index < baseline_count {
                    doc.ship_build_updates.insert(position, next_finish);
                } else if let Some(build) = doc.ship_builds.get_mut(index - baseline_count) {
                    build.finish_time = next_finish;
                }
                placed_finish = next_finish;
            } else {
                placed_finish = placed_finish.max(finish);
            }
        }
        Ok::<_, ()>(positions)
    });
    let result = outcome?;
    match result {
        Ok(pos_list) => Some(proto::Sc12009 {
            result: 0,
            pos_list,
        }),
        Err(StoreError::Rejected(_)) => Some(proto::Sc12009 {
            result: 1,
            pos_list: Vec::new(),
        }),
        Err(StoreError::Persist(_)) => None,
    }
}

pub fn remould(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs12011,
) -> Option<proto::Sc12012> {
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let base = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let outcome = ctx.player_state?.write(Some(commander.0), |doc| {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        let mut ship = development_ship(doc, &roster, request.ship_id).ok_or(())?;
        if doc.ship_locks.get(&request.ship_id) == Some(&true) {
            return Err(());
        }
        let template = data.ship_template(ship.template_id).ok_or(())?;
        let group = template.group_type;
        let allowed = data
            .ship_trans(group)
            .ok_or(())?
            .transform_list
            .iter()
            .flatten()
            .any(|(_, id)| *id == request.remould_id);
        let config = data
            .transform_template(request.remould_id)
            .filter(|_| allowed)
            .ok_or(())?;
        let mut levels: std::collections::BTreeMap<u32, u32> = ship
            .transform_list
            .iter()
            .map(|v| (v.id, v.level))
            .collect();
        if request.material_id.len() != config.use_ship.unwrap_or(0) as usize {
            return Err(());
        }
        if config.level_limit.is_some_and(|limit| ship.level < limit)
            || config
                .star_limit
                .is_some_and(|limit| template.star.unwrap_or(0) < limit)
            || levels.get(&request.remould_id).copied().unwrap_or(0)
                >= config.max_level.unwrap_or(0)
        {
            return Err(());
        }
        for condition in &config.condition_id {
            let max = data
                .transform_template(*condition)
                .and_then(|entry| entry.max_level)
                .ok_or(())?;
            if levels.get(condition).copied().unwrap_or(0) < max {
                return Err(());
            }
        }
        let costs = transform_costs(config)?;
        let ledger = base
            .spend(&doc.inventory.clone().unwrap_or_default(), &costs)
            .map_err(|_| ())?;
        let materials = validate_materials(
            doc,
            snapshot,
            &roster,
            request.ship_id,
            &request.material_id,
        )?;
        if !valid_upgrade_materials(data, doc, &roster, &ship, &materials)? {
            return Err(());
        }
        let mut refunds = material_equipment_refunds(doc, &roster, &materials)?;
        if !refunds.is_empty() {
            let mut next = ledger.clone();
            next = base.grant(&next, &refunds).map_err(|_| ())?;
            refunds.clear();
            doc.inventory = Some(next);
        } else {
            doc.inventory = Some(ledger);
        }
        consume_materials(doc, &materials);
        let next_level = levels.get(&request.remould_id).copied().unwrap_or(0) + 1;
        for edited in &config.edit_trans {
            levels.remove(edited);
        }
        levels.insert(request.remould_id, next_level);
        ship.transform_list = levels
            .into_iter()
            .map(|(id, level)| proto::TransformInfo { id, level })
            .collect();
        if let Some(target) = transform_target(config, ship.template_id) {
            let prior_template = data.ship_template(ship.template_id).ok_or(())?;
            let target_template = data.ship_template(target).ok_or(())?;
            let old_skills = ship.skill_id_list.clone();
            let skill_count = prior_template
                .buff_list
                .len()
                .max(target_template.buff_list.len());
            ship.skill_id_list = (0..skill_count)
                .filter_map(|index| {
                    let old = prior_template.buff_list.get(index).copied().unwrap_or(0);
                    let new = target_template.buff_list.get(index).copied().unwrap_or(0);
                    if new == 0 {
                        return None;
                    }
                    let prior = old_skills.iter().find(|skill| skill.skill_id == old);
                    Some(proto::Shipskill {
                        skill_id: new,
                        skill_lv: prior
                            .filter(|_| old == new)
                            .map_or(1, |skill| skill.skill_lv),
                        skill_exp: prior
                            .filter(|_| old == new)
                            .map_or(0, |skill| skill.skill_exp),
                    })
                })
                .collect();
            ship.template_id = target;
        }
        if let Some(skin) = config.skin_id.filter(|id| *id != 0) {
            ship.skin_id = skin;
        }
        save_development(doc, request.ship_id, &ship)?;
        Ok::<_, ()>(())
    });
    Some(proto::Sc12012 {
        result: match outcome? {
            Ok(()) => 0,
            Err(StoreError::Rejected(_)) => 1,
            Err(StoreError::Persist(_)) => return None,
        },
    })
}

pub fn mod_ship(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs12017,
) -> Option<proto::Sc12018> {
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let base = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let outcome = ctx.player_state?.write(Some(commander.0), |doc| {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        let mut ship = development_ship(doc, &roster, request.ship_id).ok_or(())?;
        if request.material_id_list.is_empty()
            || request.material_id_list.len() > MAX_MOD_MATERIALS
            || doc.ship_locks.get(&request.ship_id) == Some(&true)
            || data.is_blueprint(data.ship_template(ship.template_id).ok_or(())?.group_type)
            || data.is_meta(ship.template_id)
        {
            return Err(());
        }
        let template = data.ship_template(ship.template_id).ok_or(())?;
        let strength = data
            .strengthen(template.strengthen_id.ok_or(())?)
            .ok_or(())?;
        if strength.attr_exp.len() < ATTR_IDS.len()
            || strength.durability.len() < ATTR_IDS.len()
            || strength.level_exp.len() < ATTR_IDS.len()
        {
            return Err(());
        }
        let materials = validate_materials(
            doc,
            snapshot,
            &roster,
            request.ship_id,
            &request.material_id_list,
        )?;
        if !valid_upgrade_materials(data, doc, &roster, &ship, &materials)? {
            return Err(());
        }
        let mut gains = [0u64; 5];
        for id in &materials {
            let material = development_ship(doc, &roster, *id).ok_or(())?;
            let material_template = data.ship_template(material.template_id).ok_or(())?;
            let config = data
                .strengthen(material_template.strengthen_id.ok_or(())?)
                .ok_or(())?;
            for (index, gain) in gains.iter_mut().enumerate() {
                if ATTR_IDS[index] == 4 {
                    continue;
                }
                *gain = gain.saturating_add(u64::from(*config.attr_exp.get(index).ok_or(())?));
                if material_template.group_type == template.group_type {
                    *gain = gain.saturating_add(u64::from(*config.attr_exp.get(index).ok_or(())?));
                }
            }
        }
        for (index, attr_id) in ATTR_IDS.iter().enumerate() {
            let scaled_limit = ((3.0 + 7.0 * f64::from(ship.level.min(100)) / 100.0)
                * f64::from(strength.durability[index])
                * 0.1)
                .floor() as u64;
            let max = scaled_limit
                .saturating_mul(u64::from(strength.level_exp[index]))
                .min(u64::from(u32::MAX)) as u32;
            if max == 0 {
                continue;
            }
            let previous = ship
                .strength_list
                .iter()
                .find(|v| v.id == *attr_id)
                .map_or(0, |v| v.exp);
            let next = u64::from(previous)
                .saturating_add(gains[index])
                .min(u64::from(max)) as u32;
            if let Some(entry) = ship.strength_list.iter_mut().find(|v| v.id == *attr_id) {
                entry.exp = next;
            } else {
                ship.strength_list.push(proto::StrengthInfo {
                    id: *attr_id,
                    exp: next,
                });
            }
        }
        let mut ledger = doc.inventory.clone().unwrap_or_default();
        let refunds = material_equipment_refunds(doc, &roster, &materials)?;
        if !refunds.is_empty() {
            ledger = base.grant(&ledger, &refunds).map_err(|_| ())?;
        }
        doc.inventory = Some(ledger);
        consume_materials(doc, &materials);
        save_development(doc, request.ship_id, &ship)?;
        Ok::<_, ()>(())
    });
    Some(proto::Sc12018 {
        result: match outcome? {
            Ok(()) => 0,
            Err(StoreError::Rejected(_)) => 1,
            Err(StoreError::Persist(_)) => return None,
        },
    })
}

pub fn ship_maintenance(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs12020,
) -> Option<proto::Sc12021> {
    let snapshot = ctx.snapshot?;
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        if roster.owned_ids().contains(&request.ship_id) {
            Ok(())
        } else {
            Err(())
        }
    });
    Some(proto::Sc12021 {
        result: match result? {
            Ok(()) => 0,
            Err(StoreError::Rejected(_)) => 1,
            Err(StoreError::Persist(_)) => return None,
        },
    })
}

fn development_ship(
    doc: &crate::player::document::PlayerDocument,
    roster: &crate::login::roster::Roster<'_>,
    id: u32,
) -> Option<Shipinfo> {
    if let Some(bytes) = doc.ship_development.get(&id) {
        return Shipinfo::decode(bytes.as_slice()).ok();
    }
    Shipinfo::decode(roster.ship_bytes(id)?.as_slice()).ok()
}

fn save_development(
    doc: &mut crate::player::document::PlayerDocument,
    id: u32,
    ship: &Shipinfo,
) -> Result<(), ()> {
    if doc.ship_development.len() >= MAX_DEVELOPED_SHIPS && !doc.ship_development.contains_key(&id)
    {
        return Err(());
    }
    doc.ship_development.insert(id, ship.encode_to_vec());
    Ok(())
}

fn validate_materials(
    doc: &crate::player::document::PlayerDocument,
    snapshot: &crate::login::snapshot::Snapshot,
    roster: &crate::login::roster::Roster<'_>,
    target: u32,
    ids: &[u32],
) -> Result<Vec<u32>, ()> {
    let unique: BTreeSet<_> = ids.iter().copied().collect();
    if unique.len() != ids.len()
        || unique.contains(&target)
        || unique
            .iter()
            .any(|id| !roster.owned_ids().contains(id) || doc.ship_locks.get(id) == Some(&true))
    {
        return Err(());
    }
    let fleets = doc
        .fleet_groups
        .as_ref()
        .cloned()
        .or_else(|| snapshot.fleet_groups())
        .unwrap_or_default();
    if unique
        .iter()
        .any(|id| crate::fleet::contains_ship(&fleets, *id) != Some(false))
    {
        return Err(());
    }
    Ok(ids.to_vec())
}

fn valid_upgrade_materials(
    data: &crate::gamedata::GameData,
    doc: &crate::player::document::PlayerDocument,
    roster: &crate::login::roster::Roster<'_>,
    target: &Shipinfo,
    materials: &[u32],
) -> Result<bool, ()> {
    let target_group = data.ship_template(target.template_id).ok_or(())?.group_type;
    let target_rarity = data
        .ship_statistics(target.template_id)
        .and_then(|row| row.rarity)
        .ok_or(())?;
    for id in materials {
        let material = development_ship(doc, roster, *id).ok_or(())?;
        let template = data.ship_template(material.template_id).ok_or(())?;
        if data.is_blueprint(template.group_type)
            || data.is_meta(material.template_id)
            || (template.group_type != target_group
                && !data.test_ship_can_upgrade(material.template_id, target_rarity))
        {
            return Ok(false);
        }
    }
    Ok(true)
}

fn consume_materials(doc: &mut crate::player::document::PlayerDocument, ids: &[u32]) {
    for id in ids {
        doc.retired_ships.insert(*id);
        doc.ship_equipment.remove(id);
        doc.ship_equipment_upgrades.remove(id);
        doc.ship_development.remove(id);
    }
}

fn material_equipment_refunds(
    doc: &crate::player::document::PlayerDocument,
    roster: &crate::login::roster::Roster<'_>,
    ids: &[u32],
) -> Result<Vec<Drop>, ()> {
    let mut drops = Vec::new();
    for id in ids {
        let ship = development_ship(doc, roster, *id).ok_or(())?;
        for (index, equip) in ship.equip_info_list.iter().enumerate() {
            let equip_id = doc
                .ship_equipment
                .get(id)
                .and_then(|slots| slots.get(&(index as u32 + 1)))
                .copied()
                .unwrap_or(equip.id);
            if equip_id != 0 {
                drops.push(Drop {
                    kind: DropKind::Item,
                    id: equip_id,
                    count: 1,
                });
            }
        }
    }
    Ok(drops)
}

fn transform_costs(config: &TransformTemplate) -> Result<Vec<Cost>, ()> {
    let mut costs = Vec::new();
    if let Some(gold) = config.use_gold.filter(|count| *count > 0) {
        costs.push(Cost {
            kind: DropKind::Resource,
            id: 1,
            count: u64::from(gold),
        });
    }
    if let Some(Value::Object(items)) = &config.use_item {
        for (_, pair) in items {
            let id = pair
                .get("1")
                .and_then(Value::as_u64)
                .and_then(|v| u32::try_from(v).ok())
                .ok_or(())?;
            let count = pair.get("2").and_then(Value::as_u64).ok_or(())?;
            costs.push(Cost {
                kind: DropKind::Item,
                id,
                count,
            });
        }
    } else if let Some(Value::Array(items)) = &config.use_item {
        for pair in items {
            let values = pair.as_array().ok_or(())?;
            let id = values
                .first()
                .and_then(Value::as_u64)
                .and_then(|v| u32::try_from(v).ok())
                .ok_or(())?;
            let count = values.get(1).and_then(Value::as_u64).ok_or(())?;
            costs.push(Cost {
                kind: DropKind::Item,
                id,
                count,
            });
        }
    }
    Ok(costs)
}

fn transform_target(config: &TransformTemplate, current: u32) -> Option<u32> {
    let Value::Object(rows) = config.ship_id.as_ref()? else {
        return None;
    };
    rows.values().find_map(|pair| {
        let source = pair.get("1")?.as_u64()?;
        let target = pair.get("2")?.as_u64()?;
        (source == u64::from(current))
            .then(|| u32::try_from(target).ok())
            .flatten()
    })
}

pub fn valid_state(development: &std::collections::BTreeMap<u32, Vec<u8>>) -> bool {
    development.len() <= MAX_DEVELOPED_SHIPS
        && development.iter().all(|(id, bytes)| {
            *id != 0
                && bytes.len() <= 16_384
                && Shipinfo::decode(bytes.as_slice()).is_ok_and(|ship| ship.id == *id)
        })
}
