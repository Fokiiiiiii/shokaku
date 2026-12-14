use std::collections::BTreeMap;

use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::inventory::ledger::{Cost, DropKind, Inventory, Ledger};
use crate::network::router::{Commander, Ctx};
use crate::packet::Packet;
use crate::proto::{Cs14004, Sc14001, Sc14005};
use crate::wire::{WireField, WireMessage, WireValue};

const MAX_EQUIPMENT_OVERRIDES: usize = 4096;
const MAX_UPGRADE_STEPS: u32 = 100;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EquipmentState {
    pub counts: BTreeMap<u32, u32>,
}

impl EquipmentState {
    pub fn valid(&self) -> bool {
        self.valid_with(false)
    }
    pub(crate) fn valid_with(&self, current: bool) -> bool {
        (current || self.counts.len() <= MAX_EQUIPMENT_OVERRIDES)
            && self.counts.keys().all(|id| *id != 0)
    }
}

pub struct Upgrade;
impl Packet for Upgrade {
    const REQUEST: u16 = 14004;
    const RESPONSE: u16 = 14005;
    type Request = Cs14004;
    type Response = Sc14005;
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

pub(crate) fn base_counts(payload: &[u8]) -> Option<BTreeMap<u32, u32>> {
    let mut counts = BTreeMap::<u32, u32>::new();
    for item in Sc14001::decode(payload).ok()?.equip_list {
        let count = counts.entry(item.id).or_default();
        *count = count.checked_add(item.count)?;
    }
    Some(counts)
}

pub fn project(payload: &[u8], state: &EquipmentState) -> Option<Vec<u8>> {
    let mut message = WireMessage::parse(payload)?;
    let mut counts = base_counts(payload)?;
    counts.extend(state.counts.iter().map(|(&id, &count)| (id, count)));
    message.fields.retain(|field| field.tag != 1);
    for (id, count) in counts.into_iter().filter(|(_, count)| *count > 0) {
        let mut item = WireMessage::default();
        item.set_varint(1, u64::from(id));
        item.set_varint(2, u64::from(count));
        message.fields.push(WireField {
            tag: 1,
            value: WireValue::LengthDelimited(item.encode()),
        });
    }
    Some(message.encode())
}

fn evaluate(
    request: &Cs14004,
    rows: &BTreeMap<u32, Value>,
    base: &BTreeMap<u32, u32>,
    state: &EquipmentState,
    inventory: &Inventory,
    ledger: &Ledger,
) -> Option<(EquipmentState, Ledger)> {
    if request.equip_id == 0 || !(1..=MAX_UPGRADE_STEPS).contains(&request.lv) {
        return None;
    }
    let count = state
        .counts
        .get(&request.equip_id)
        .or_else(|| base.get(&request.equip_id))
        .copied()
        .unwrap_or(0);
    if count == 0 {
        return None;
    }
    let mut current = request.equip_id;
    let mut costs = Vec::new();
    for _ in 0..request.lv {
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
    if current == request.equip_id {
        return None;
    }
    let ledger = inventory.spend(ledger, &costs).ok()?;
    let target_count = state
        .counts
        .get(&current)
        .or_else(|| base.get(&current))
        .copied()
        .unwrap_or(0)
        .checked_add(1)?;
    let mut next = state.clone();
    next.counts.insert(request.equip_id, count - 1);
    next.counts.insert(current, target_count);
    next.valid().then_some((next, ledger))
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs14004) -> Option<Sc14005> {
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::starting(snapshot)?;
    let bag = snapshot.payload(14001)?;
    let rows = &ctx.gamedata?.equipment_templates;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let base = doc.bag_counts(bag).ok_or(())?;
        let state = doc.equipment.clone().unwrap_or_default();
        let ledger = doc.inventory.clone().unwrap_or_default();
        let (next, ledger) =
            evaluate(&request, rows, &base, &state, &inventory, &ledger).ok_or(())?;
        *doc.equipment_mut() = next;
        doc.inventory = Some(ledger);
        Ok::<_, ()>(())
    })?;
    Some(Sc14005 {
        result: u32::from(result.is_err()),
    })
}
