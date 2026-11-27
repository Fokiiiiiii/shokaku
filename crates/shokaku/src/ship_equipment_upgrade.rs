use std::collections::BTreeMap;

use serde_json::Value;

use crate::inventory::{Cost, DropKind, Inventory, Ledger};
use crate::packet::Packet;
use crate::proto::{Cs14002, Sc14003};
use crate::router::{Commander, Ctx};
use crate::wire::{WireMessage, WireValue};

const MAX_STEPS: u32 = 100;
const MAX_SHIPS: usize = 4096;
const MAX_SLOTS: u32 = 32;

pub struct Upgrade;
impl Packet for Upgrade {
    const REQUEST: u16 = 14002;
    const RESPONSE: u16 = 14003;
    type Request = Cs14002;
    type Response = Sc14003;
}

pub fn valid(state: &BTreeMap<u32, BTreeMap<u32, u32>>) -> bool {
    state.len() <= MAX_SHIPS
        && state.iter().all(|(id, slots)| {
            *id != 0
                && !slots.is_empty()
                && slots.len() <= MAX_SLOTS as usize
                && slots
                    .iter()
                    .all(|(pos, equip)| (1..=MAX_SLOTS).contains(pos) && *equip != 0)
        })
}

fn entries(value: &Value) -> Option<Vec<&Value>> {
    match value {
        Value::Array(values) => Some(values.iter().collect()),
        Value::Object(values) => (1..=values.len())
            .map(|i| values.get(&i.to_string()))
            .collect(),
        _ => None,
    }
}

fn number(value: &Value) -> Option<u32> {
    u32::try_from(value.as_u64()?).ok()
}

fn upgrade(
    id: u32,
    steps: u32,
    rows: &BTreeMap<u32, Value>,
    inventory: &Inventory,
    ledger: &Ledger,
) -> Option<(u32, Ledger)> {
    if id == 0 || !(1..=MAX_STEPS).contains(&steps) {
        return None;
    }
    let mut current = id;
    let mut costs = Vec::new();
    for _ in 0..steps {
        let row = rows.get(&current)?;
        let next = number(row.get("next")?)?;
        if next == 0 || next == current || !rows.contains_key(&next) {
            return None;
        }
        let gold = row.get("trans_use_gold").and_then(number).unwrap_or(0);
        if gold > 0 {
            costs.push(Cost {
                kind: DropKind::Resource,
                id: 1,
                count: gold.into(),
            });
        }
        if let Some(materials) = row.get("trans_use_item") {
            for material in entries(materials)? {
                let pair = entries(material)?;
                if pair.len() != 2 {
                    return None;
                }
                costs.push(Cost {
                    kind: DropKind::Item,
                    id: number(pair[0])?,
                    count: number(pair[1])?.into(),
                });
            }
        }
        current = next;
    }
    Some((current, inventory.spend(ledger, &costs).ok()?))
}

pub fn project(ship: &mut WireMessage, slots: &BTreeMap<u32, u32>) -> Option<()> {
    let mut pos = 0;
    for field in &mut ship.fields {
        if field.tag != 5 {
            continue;
        }
        pos += 1;
        if let Some(id) = slots.get(&pos) {
            let WireValue::LengthDelimited(bytes) = &mut field.value else {
                return None;
            };
            let mut equipment = WireMessage::parse(bytes)?;
            equipment.set_varint(1, u64::from(*id));
            *bytes = equipment.encode();
        }
    }
    if slots.keys().any(|slot| *slot > pos) {
        return None;
    }
    Some(())
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs14002) -> Option<Sc14003> {
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let rows = &ctx.gamedata?.equipment_templates;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if !(1..=MAX_SLOTS).contains(&request.pos) {
            return Err(());
        }
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        let slots =
            crate::ship_equipment_build_quick::effective_slots(&roster, doc, request.ship_id)
                .ok_or(())?;
        let current = slots.get(&request.pos).ok_or(())?.id;
        let (target, ledger) = upgrade(
            current,
            request.lv,
            rows,
            &inventory,
            &doc.inventory.clone().unwrap_or_default(),
        )
        .ok_or(())?;
        if let Some(slot) = doc
            .ship_equipment_build
            .as_mut()
            .and_then(|state| state.ships.get_mut(&request.ship_id))
            .and_then(|slots| slots.get_mut(&request.pos))
        {
            slot.id = target;
        } else if let Some(slot) = doc
            .ship_equipment
            .get_mut(&request.ship_id)
            .and_then(|slots| slots.get_mut(&request.pos))
        {
            *slot = target;
        } else {
            let mut state = doc.ship_equipment_upgrades.clone();
            state
                .entry(request.ship_id)
                .or_default()
                .insert(request.pos, target);
            if !valid(&state) {
                return Err(());
            }
            doc.ship_equipment_upgrades = state;
        }
        doc.inventory = Some(ledger);
        Ok::<_, ()>(())
    })?;
    Some(Sc14003 {
        result: u32::from(result.is_err()),
    })
}
