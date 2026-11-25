use crate::{
    inventory::{Cost, Drop, DropKind, Inventory},
    packet::Packet,
    proto::{Cs14013, Sc14014},
    router::{Commander, Ctx},
    ship_equipment_build_quick::{EquippedItem, ShipEquipmentState, baseline_slots},
};
use serde_json::Value;
use std::collections::BTreeMap;

const INVALID: u32 = 1;

pub struct Transform;
impl Packet for Transform {
    const REQUEST: u16 = 14013;
    const RESPONSE: u16 = 14014;
    type Request = Cs14013;
    type Response = Sc14014;
}

fn number(value: &Value, key: &str) -> Option<u32> {
    u32::try_from(value.get(key)?.as_u64()?).ok()
}

fn pairs(value: &Value) -> Option<Vec<(u32, u32)>> {
    if value.is_null() {
        return Some(Vec::new());
    }
    value
        .as_array()?
        .iter()
        .map(|entry| {
            let pair = entry.as_array()?;
            Some((
                u32::try_from(pair.first()?.as_u64()?).ok()?,
                u32::try_from(pair.get(1)?.as_u64()?).ok()?,
            ))
        })
        .collect()
}

fn template_id(ctx: &Ctx<'_>, ship_id: u32) -> Option<u32> {
    let snapshot = ctx.snapshot?;
    let state = ctx.player_state?;
    state.read(None, |doc| {
        crate::login::roster::Roster::new(snapshot, ctx.grant, doc)
            .ship(ship_id)
            .map(|ship| ship.template_id)
    })?
}

fn fits(ctx: &Ctx<'_>, ship_template: u32, pos: u32, equip_id: u32) -> bool {
    let Some(data) = ctx.gamedata else {
        return false;
    };
    let Some(ship) = data.ship_template(ship_template) else {
        return false;
    };
    let Some(equipment) = data.equipment_templates.get(&equip_id) else {
        return false;
    };
    let Some(kind) = equipment.get("type").and_then(Value::as_u64) else {
        return false;
    };
    let slots = match pos {
        1 => &ship.equip_1,
        2 => &ship.equip_2,
        3 => &ship.equip_3,
        4 => &ship.equip_4,
        5 => &ship.equip_5,
        _ => return false,
    };
    if !slots.contains(&(kind as u32)) {
        return false;
    }
    let ship_kind = data.ship(ship_template).and_then(|row| row.kind);
    !equipment
        .get("ship_type_forbidden")
        .and_then(Value::as_array)
        .is_some_and(|forbidden| {
            ship_kind.is_some_and(|ship_kind| {
                forbidden
                    .iter()
                    .any(|value| value.as_u64() == Some(u64::from(ship_kind)))
            })
        })
}

fn transform(
    ctx: &Ctx<'_>,
    request: &Cs14013,
    doc: &mut crate::player::document::PlayerDocument,
    base: &Inventory,
    formula: &Value,
    ship_template: u32,
    base_slots: &BTreeMap<u32, EquippedItem>,
) -> Result<(), ()> {
    if request.ship_id == 0 || !(1..=5).contains(&request.pos) {
        return Err(());
    }
    let target = number(formula, "target_id").ok_or(())?;
    let root = number(formula, "upgrade_from").ok_or(())?;
    let templates = &ctx.gamedata.ok_or(())?.equipment_templates;
    let mut slots = base_slots.clone();
    if let Some(saved) = doc
        .ship_equipment_build
        .as_ref()
        .and_then(|state| state.ships.get(&request.ship_id))
    {
        slots.extend(saved.iter().map(|(&pos, &item)| (pos, item)));
    }
    if let Some(upgrades) = doc.ship_equipment_upgrades.get(&request.ship_id) {
        for (&pos, &id) in upgrades {
            slots.entry(pos).or_default().id = id;
        }
    }
    let current = slots.get(&request.pos).copied().unwrap_or_default();
    if current.id == 0 || current.id == target || !templates.contains_key(&target) {
        return Err(());
    }
    let mut equip_root = current.id;
    for _ in 0..32 {
        let row = templates.get(&equip_root).ok_or(())?;
        let previous = number(row, "prev").unwrap_or(0);
        if previous == 0 {
            break;
        }
        if previous == equip_root {
            return Err(());
        }
        equip_root = previous;
    }
    if equip_root != root {
        return Err(());
    }
    let gold = number(formula, "coin_consume").unwrap_or(0);
    let materials = pairs(formula.get("material_consume").unwrap_or(&Value::Null)).ok_or(())?;
    let mut costs = Vec::new();
    if gold > 0 {
        costs.push(Cost {
            kind: DropKind::Resource,
            id: 1,
            count: u64::from(gold),
        });
    }
    costs.extend(materials.iter().map(|(id, count)| Cost {
        kind: DropKind::Item,
        id: *id,
        count: u64::from(*count),
    }));
    let inventory = base;
    let mut ledger = inventory
        .spend(&doc.inventory.clone().unwrap_or_default(), &costs)
        .map_err(|_| ())?;
    let mut returns = Vec::new();
    let mut at = current.id;
    for _ in 0..32 {
        let row = templates.get(&at).ok_or(())?;
        let previous = number(row, "prev").unwrap_or(0);
        if previous == 0 {
            break;
        }
        let previous_row = templates.get(&previous).ok_or(())?;
        for (id, count) in
            pairs(previous_row.get("trans_use_item").unwrap_or(&Value::Null)).ok_or(())?
        {
            returns.push(Drop {
                kind: DropKind::Item,
                id,
                count: u64::from(count),
            });
        }
        at = previous;
    }
    let destroy_gold = number(templates.get(&current.id).ok_or(())?, "destory_gold").unwrap_or(0);
    if destroy_gold > 0 {
        returns.push(Drop {
            kind: DropKind::Resource,
            id: 1,
            count: u64::from(destroy_gold),
        });
    }
    ledger = inventory.grant(&ledger, &returns).map_err(|_| ())?;
    let next_equipment = if fits(ctx, ship_template, request.pos, target) {
        target
    } else {
        0
    };
    let mut equipment = doc.equipment.clone().unwrap_or_default();
    if next_equipment == 0 {
        let count = equipment.counts.get(&target).copied().unwrap_or_default();
        equipment
            .counts
            .insert(target, count.checked_add(1).ok_or(())?);
    }
    if !equipment.valid() {
        return Err(());
    }
    let ship_equipment = doc
        .ship_equipment_build
        .get_or_insert_with(ShipEquipmentState::default);
    ship_equipment
        .ships
        .entry(request.ship_id)
        .or_default()
        .insert(
            request.pos,
            EquippedItem {
                id: next_equipment,
                skin_id: current.skin_id,
            },
        );
    if let Some(upgrades) = doc.ship_equipment_upgrades.get_mut(&request.ship_id) {
        upgrades.remove(&request.pos);
        if upgrades.is_empty() {
            doc.ship_equipment_upgrades.remove(&request.ship_id);
        }
    }
    doc.equipment = Some(equipment);
    doc.inventory = Some(ledger);
    Ok(())
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs14013) -> Option<Sc14014> {
    let response = || Sc14014 { result: INVALID };
    let (Some(snapshot), Some(state), Some(data)) = (ctx.snapshot, ctx.player_state, ctx.gamedata)
    else {
        return Some(response());
    };
    let (Some(base), Some(base_slots), Some(ship_template), Some(formula)) = (
        Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?),
        baseline_slots(ctx, request.ship_id),
        template_id(ctx, request.ship_id),
        data.world_table("equip_upgrade_data")?
            .get(&request.upgrade_id),
    ) else {
        return Some(response());
    };
    let result = state.write(Some(commander.0), |doc| {
        transform(
            ctx,
            &request,
            doc,
            &base,
            formula,
            ship_template,
            &base_slots,
        )
    });
    Some(Sc14014 {
        result: u32::from(!result.is_some_and(|result| result.is_ok())),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formula_costs_and_returns_parse() {
        let formula = serde_json::json!({"coin_consume": 20, "material_consume": [[1,2],[3,4]]});
        assert_eq!(
            pairs(formula.get("material_consume").unwrap()),
            Some(vec![(1, 2), (3, 4)])
        );
        assert_eq!(number(&formula, "coin_consume"), Some(20));
    }
}
