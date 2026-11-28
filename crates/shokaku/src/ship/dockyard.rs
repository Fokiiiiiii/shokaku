use crate::inventory::ledger::{Cost, DropKind, Inventory};
use crate::network::router::{Commander, Ctx};
use crate::packet::Packet;
use crate::proto::{
    Cs12027, Cs12029, Cs12036, Cs12038, Sc12028, Sc12030, Sc12037, Sc12039, Shipinfo,
};
use prost::Message;
use serde_json::Value;
use std::collections::BTreeSet;

macro_rules! packet {
    ($name:ident, $request:ty, $response:ty, $id:expr) => {
        pub struct $name;
        impl Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $request;
            type Response = $response;
        }
    };
}

packet!(UpgradeStar, Cs12027, Sc12028, 12027);
packet!(ShipQuery, Cs12029, Sc12030, 12029);
packet!(EquipSkin, Cs12036, Sc12037, 12036);
packet!(UpgradeMaxLevel, Cs12038, Sc12039, 12038);

fn values(value: &Value) -> Option<Vec<&Value>> {
    match value {
        Value::Array(rows) => Some(rows.iter().collect()),
        Value::Object(rows) => (1..=rows.len())
            .map(|index| rows.get(&index.to_string()))
            .collect(),
        _ => None,
    }
}

fn number(value: &Value) -> Option<u32> {
    u32::try_from(value.as_u64()?).ok()
}

fn inventory(
    ctx: &Ctx<'_>,
    doc: &crate::player::document::PlayerDocument,
) -> Option<(Inventory, crate::inventory::ledger::Ledger)> {
    let snapshot = ctx.snapshot?;
    let baseline = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let ledger = doc.inventory.clone().unwrap_or_default();
    Some((baseline, ledger))
}

fn costs(value: &Value) -> Option<Vec<Cost>> {
    let mut result = Vec::new();
    for row in values(value)? {
        let pair = values(row)?;
        if pair.len() < 2 {
            return None;
        }
        result.push(Cost {
            kind: DropKind::Item,
            id: number(pair[0])?,
            count: u64::from(number(pair[1])?),
        });
    }
    Some(result)
}

fn spend(
    baseline: &Inventory,
    ledger: &crate::inventory::ledger::Ledger,
    costs: &[Cost],
) -> Option<crate::inventory::ledger::Ledger> {
    baseline.spend(ledger, costs).ok()
}

fn equip_skin_count(
    ctx: &Ctx<'_>,
    doc: &crate::player::document::PlayerDocument,
    id: u32,
) -> Option<u32> {
    let base = crate::proto::Sc14101::decode(ctx.snapshot?.payload(14101)?).ok()?;
    let count = base
        .equip_skin_list
        .iter()
        .find(|row| row.id == id)
        .map_or(0, |row| row.count);
    u32::try_from(i64::from(count) + doc.equipment_skin_deltas.get(&id).copied().unwrap_or(0)).ok()
}

pub(crate) fn adjust_equip_skin(
    doc: &mut crate::player::document::PlayerDocument,
    id: u32,
    delta: i64,
) -> Option<()> {
    let value = doc.equipment_skin_deltas.entry(id).or_default();
    *value = value.checked_add(delta)?;
    if *value == 0 {
        doc.equipment_skin_deltas.remove(&id);
    }
    Some(())
}

pub(crate) fn adjust_equipment(
    doc: &mut crate::player::document::PlayerDocument,
    id: u32,
    delta: i64,
) -> Option<()> {
    if let Some(count) = doc
        .equipment
        .as_mut()
        .and_then(|state| state.counts.get_mut(&id))
    {
        *count = u32::try_from(i64::from(*count).checked_add(delta)?).ok()?;
        return Some(());
    }
    let value = doc.equipment_inventory_deltas.entry(id).or_default();
    *value = value.checked_add(delta)?;
    if *value == 0 {
        doc.equipment_inventory_deltas.remove(&id);
    }
    Some(())
}

#[cfg(test)]
#[test]
fn returned_equipment_is_added_to_a_saved_override() {
    use crate::proto::{Equipinfo, Sc14001};

    let mut doc = crate::player::document::PlayerDocument::default();
    let id = 100;
    doc.equipment_inventory_deltas.insert(id, 2);
    doc.equipment
        .get_or_insert_with(Default::default)
        .counts
        .insert(id, 10);
    adjust_equipment(&mut doc, id, 1).unwrap();
    let saved = serde_json::to_vec(&doc).unwrap();
    let doc = serde_json::from_slice(&saved).unwrap();
    let snapshot = Sc14001 {
        equip_list: vec![Equipinfo { id, count: 3 }],
        ..Default::default()
    };
    let projected = crate::login::projection::equipment(&snapshot.encode_to_vec(), &doc).unwrap();
    let bag = Sc14001::decode(projected.as_slice()).unwrap();
    assert_eq!(bag.equip_list, vec![Equipinfo { id, count: 11 }]);
}

fn normalized_ship(bytes: &[u8]) -> Option<Shipinfo> {
    let mut wire = crate::wire::WireMessage::parse(bytes)?;
    if wire
        .fields
        .iter()
        .any(|field| field.tag == 7 && field.value.as_bytes().is_some())
    {
        wire.fields.retain(|field| field.tag != 7);
        wire.set_varint(7, 0);
    }
    Shipinfo::decode(wire.encode().as_slice()).ok()
}

fn raw_ship(
    roster: &crate::login::roster::Roster<'_>,
    id: u32,
) -> Option<crate::wire::WireMessage> {
    crate::wire::WireMessage::parse(&roster.ship_bytes(id)?)
}

fn ship_varint(ship: &crate::wire::WireMessage, tag: u32) -> Option<u32> {
    u32::try_from(ship.last_varint(tag)?).ok()
}

fn upgrade_star_inner(
    ctx: &Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    request: &Cs12027,
) -> Option<()> {
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
    let mut ship = raw_ship(&roster, request.ship_id)?;
    if let Some(academy) = &doc.academy {
        crate::fleet::naval_academy::apply_ship_update(&mut ship, academy);
    }
    let current_template = ship_varint(&ship, 2)?;
    let template = data.ship_template(current_template)?;
    let breakout = data.ship_breakout(current_template)?;
    let next = breakout.breakout_id.filter(|id| *id != 0)?;
    let next_template = data.ship_template(next)?;
    if data.is_test_ship(current_template)
        || data.is_meta(current_template)
        || data.is_blueprint(template.group_type)
        || ship_varint(&ship, 3)? < breakout.level.unwrap_or(0)
        || request.material_id_list.len() != breakout.use_char_num.unwrap_or(0) as usize
    {
        return None;
    }
    let unique: BTreeSet<_> = request.material_id_list.iter().copied().collect();
    if unique.len() != request.material_id_list.len() || unique.contains(&request.ship_id) {
        return None;
    }
    let rarity = data.ship_statistics(current_template)?.rarity?;
    let mut returned_slots = Vec::new();
    for id in &request.material_id_list {
        let material = raw_ship(&roster, *id)?;
        let material_template_id = ship_varint(&material, 2)?;
        let material_template = data.ship_template(material_template_id)?;
        if doc
            .ship_locks
            .get(id)
            .copied()
            .unwrap_or(ship_varint(&material, 8)? != 0)
            || data.is_meta(material_template_id)
            || data.is_blueprint(material_template.group_type)
            || (material_template.group_type != template.group_type
                && !(data.is_test_ship(material_template_id)
                    && data
                        .ship_statistics(material_template_id)
                        .and_then(|row| row.rarity)
                        == Some(rarity)))
        {
            return None;
        }
        returned_slots.extend(
            crate::ship::equipment_build_quick::effective_slots(&roster, doc, *id)?.into_values(),
        );
    }
    let (baseline, mut ledger) = inventory(ctx, doc)?;
    let mut to_spend = Vec::new();
    if let Some(gold) = breakout.use_gold.filter(|gold| *gold > 0) {
        to_spend.push(Cost {
            kind: DropKind::Resource,
            id: 1,
            count: u64::from(gold),
        });
    }
    if let Some(items) = &breakout.use_item {
        to_spend.extend(costs(items)?);
    }
    ledger = spend(&baseline, &ledger, &to_spend)?;
    if !request.material_id_list.is_empty() {
        crate::equipment::spweapon::return_ships_to_bag(ctx, doc, &request.material_id_list)?;
    }
    for slot in returned_slots {
        if slot.id != 0 {
            adjust_equipment(doc, slot.id, 1)?;
        }
        if slot.skin_id != 0 {
            adjust_equip_skin(doc, slot.skin_id, 1)?;
        }
    }
    let next_skills: BTreeSet<_> = next_template.buff_list.iter().copied().collect();
    let mut skills = Vec::new();
    for field in ship.fields.iter().filter(|field| field.tag == 10) {
        let skill = crate::wire::WireMessage::parse(field.value.as_bytes()?)?;
        let skill_id = ship_varint(&skill, 1)?;
        if next_skills.contains(&skill_id) {
            skills.push(field.clone());
        }
    }
    for skill_id in &next_skills {
        let exists = skills.iter().any(|field: &crate::wire::WireField| {
            field
                .value
                .as_bytes()
                .and_then(crate::wire::WireMessage::parse)
                .and_then(|skill| ship_varint(&skill, 1))
                == Some(*skill_id)
        });
        if !exists {
            let mut skill = crate::wire::WireMessage::default();
            skill.set_varint(1, u64::from(*skill_id));
            skill.set_varint(2, 1);
            skill.set_varint(3, 0);
            skills.push(crate::wire::WireField {
                tag: 10,
                value: crate::wire::WireValue::LengthDelimited(skill.encode()),
            });
        }
    }
    ship.fields.retain(|field| field.tag != 10);
    ship.fields.extend(skills);
    ship.set_varint(2, u64::from(next));
    let max_level = ship_varint(&ship, 19)?.max(next_template.max_level.unwrap_or(0));
    ship.set_varint(19, u64::from(max_level));
    for id in &request.material_id_list {
        doc.ship_advancement.remove(id);
        doc.ship_development.remove(id);
        doc.ship_equipment.remove(id);
        doc.ship_equipment_upgrades.remove(id);
        if let Some(equipment) = &mut doc.ship_equipment_build {
            equipment.ships.remove(id);
        }
        doc.ship_advancement_removed.insert(*id);
    }
    doc.inventory = Some(ledger);
    let bytes = ship.encode();
    if let Some(saved) = doc.ship_development.get_mut(&request.ship_id) {
        let mut progress = Shipinfo::decode(saved.as_slice()).ok()?;
        let updated = normalized_ship(&bytes)?;
        progress.template_id = updated.template_id;
        progress.skill_id_list = updated.skill_id_list;
        *saved = progress.encode_to_vec();
    }
    doc.ship_advancement.insert(request.ship_id, bytes);
    if let Some(academy) = &mut doc.academy {
        academy.ship_updates.remove(&request.ship_id);
        academy.world_intimacy.remove(&request.ship_id);
    }
    Some(())
}

pub fn upgrade_star(ctx: &Ctx<'_>, commander: Commander, request: Cs12027) -> Option<Sc12028> {
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        upgrade_star_inner(ctx, doc, &request).ok_or(())
    })?;
    Some(Sc12028 {
        result: u32::from(result.is_err()),
    })
}

pub fn ship_query(ctx: &Ctx<'_>, commander: Commander, request: Cs12029) -> Option<Sc12030> {
    let snapshot = ctx.snapshot?;
    let state = ctx.player_state?;
    let ships = state.read(Some(commander.0), |doc| {
        crate::login::roster::Roster::new(snapshot, ctx.grant, doc)
            .ships()
            .filter(|ship| ship.template_id == request.id)
            .take(if request.num == 0 {
                usize::MAX
            } else {
                request.num as usize
            })
            .filter_map(|ship| {
                let bytes = crate::login::roster::Roster::new(snapshot, ctx.grant, doc)
                    .ship_bytes(ship.id)?;
                normalized_ship(bytes.as_slice())
            })
            .collect()
    })?;
    Some(Sc12030 {
        result: 0,
        ship_list: ships,
    })
}

fn equip_types(template: &crate::player::gamedata::ShipTemplate, pos: u32) -> Option<&[u32]> {
    match pos {
        1 => Some(&template.equip_1),
        2 => Some(&template.equip_2),
        3 => Some(&template.equip_3),
        4 => Some(&template.equip_4),
        5 => Some(&template.equip_5),
        _ => None,
    }
}

fn equip_skin_inner(
    ctx: &Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    request: &Cs12036,
) -> Option<()> {
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    if !(1..=5).contains(&request.pos) {
        return None;
    }
    let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
    let mut ship = raw_ship(&roster, request.ship_id)?;
    let saved_slot = doc
        .ship_equipment_build
        .as_ref()
        .and_then(|state| state.ships.get(&request.ship_id))
        .and_then(|slots| slots.get(&request.pos))
        .copied();
    let mut raw_slot = ship
        .fields
        .iter()
        .enumerate()
        .filter(|(_, field)| field.tag == 5)
        .nth((request.pos - 1) as usize)
        .and_then(|(index, field)| {
            Some((
                index,
                crate::wire::WireMessage::parse(field.value.as_bytes()?)?,
            ))
        });
    let old_skin = match saved_slot {
        Some(slot) => slot.skin_id,
        None => ship_varint(&raw_slot.as_ref()?.1, 2).unwrap_or_default(),
    };
    if request.equip_skin_id == 0 && old_skin == 0 {
        return None;
    }
    if request.equip_skin_id != 0 {
        let skin = data.equip_skin_template(request.equip_skin_id)?;
        let template = data.ship_template(ship_varint(&ship, 2)?)?;
        if !equip_types(template, request.pos)?
            .iter()
            .any(|kind| skin.equip_type.contains(kind))
            || equip_skin_count(ctx, doc, request.equip_skin_id)? == 0
        {
            return None;
        }
        adjust_equip_skin(doc, request.equip_skin_id, -1)?;
    }
    if old_skin != 0 {
        adjust_equip_skin(doc, old_skin, 1)?;
    }
    if let Some(slot) = doc
        .ship_equipment_build
        .as_mut()
        .and_then(|state| state.ships.get_mut(&request.ship_id))
        .and_then(|slots| slots.get_mut(&request.pos))
    {
        slot.skin_id = request.equip_skin_id;
    } else {
        let (index, slot) = raw_slot.as_mut()?;
        slot.set_varint(2, u64::from(request.equip_skin_id));
        ship.fields[*index].value = crate::wire::WireValue::LengthDelimited(slot.encode());
        doc.ship_advancement.insert(request.ship_id, ship.encode());
    }
    Some(())
}

pub fn equip_skin(ctx: &Ctx<'_>, commander: Commander, request: Cs12036) -> Option<Sc12037> {
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        equip_skin_inner(ctx, doc, &request).ok_or(())
    })?;
    Some(Sc12037 {
        result: u32::from(result.is_err()),
    })
}

fn max_level_inner(
    ctx: &Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    request: &Cs12038,
) -> Option<()> {
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
    let mut ship = raw_ship(&roster, request.ship_id)?;
    let template = data.ship_template(ship_varint(&ship, 2)?)?;
    let level = ship_varint(&ship, 3)?;
    let max_level = ship_varint(&ship, 19)?;
    if template.can_get_proficency != Some(1) || level != max_level {
        return None;
    }
    let next = data
        .ship_level_rows()?
        .filter(|row| row.level_limit == Some(1))
        .filter_map(|row| row.level)
        .filter(|level| *level > max_level)
        .min()?;
    let current = data.ship_level(max_level)?;
    let rarity = data.ship_statistics(ship_varint(&ship, 2)?)?.rarity?;
    let required = match rarity {
        2 => &current.need_item_rarity2,
        3 => &current.need_item_rarity3,
        4 => &current.need_item_rarity4,
        5 => &current.need_item_rarity5,
        6 => &current.need_item_rarity6,
        _ => return None,
    };
    let mut costs = Vec::new();
    for row in required {
        if row.len() < 3 {
            return None;
        }
        let kind = DropKind::from_lua(row[0]);
        costs.push(Cost {
            kind,
            id: row[1],
            count: u64::from(row[2]),
        });
    }
    let (baseline, ledger) = inventory(ctx, doc)?;
    doc.inventory = Some(spend(&baseline, &ledger, &costs)?);
    let mut level = level;
    let mut exp = ship_varint(&ship, 4)?;
    ship.set_varint(19, u64::from(next));
    while level < next {
        let row = data.ship_level(level)?;
        let threshold = if rarity == 6 {
            row.exp_ur.or(row.exp)?
        } else {
            row.exp?
        };
        if exp < threshold {
            break;
        }
        exp -= threshold;
        level += 1;
    }
    ship.set_varint(3, u64::from(level));
    ship.set_varint(4, u64::from(exp));
    doc.ship_advancement.insert(request.ship_id, ship.encode());
    Some(())
}

pub fn upgrade_max_level(ctx: &Ctx<'_>, commander: Commander, request: Cs12038) -> Option<Sc12039> {
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        max_level_inner(ctx, doc, &request).ok_or(())
    })?;
    Some(Sc12039 {
        result: u32::from(result.is_err()),
    })
}
