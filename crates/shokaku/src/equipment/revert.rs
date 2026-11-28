use std::collections::{BTreeMap, BTreeSet};

use prost::Message;
use serde_json::Value;

use crate::equipment::upgrade::EquipmentState;
use crate::inventory::ledger::{Cost, Drop, DropKind, Inventory, Ledger};
use crate::network::router::{Commander, Ctx};
use crate::packet::Packet;
use crate::proto::{Cs14010, Sc14001, Sc14011};

const REVERT_ITEM: u32 = 15007;
const MAX_LEVELS: usize = 100;

pub struct Revert;
impl Packet for Revert {
    const REQUEST: u16 = 14010;
    const RESPONSE: u16 = 14011;
    type Request = Cs14010;
    type Response = Sc14011;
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

fn evaluate(
    id: u32,
    rows: &BTreeMap<u32, Value>,
    base: &BTreeMap<u32, u32>,
    state: &EquipmentState,
    inventory: &Inventory,
    ledger: &Ledger,
    gold_limit: u64,
) -> Option<(EquipmentState, Ledger)> {
    let count = state
        .counts
        .get(&id)
        .or_else(|| base.get(&id))
        .copied()
        .unwrap_or(0);
    if id == 0 || count == 0 {
        return None;
    }
    let mut current = id;
    let mut visited = BTreeSet::new();
    let mut drops = Vec::new();
    while visited.insert(current) && visited.len() <= MAX_LEVELS {
        let row = rows.get(&current)?;
        let prev = number(row.get("prev")?)?;
        if prev == 0 {
            break;
        }
        let previous = rows.get(&prev)?;
        let gold = row.get("trans_use_gold").and_then(number).unwrap_or(0);
        if gold > 0 {
            drops.push(Drop {
                kind: DropKind::Resource,
                id: 1,
                count: gold.into(),
            });
        }
        if let Some(materials) = previous.get("trans_use_item") {
            for material in entries(materials)? {
                let pair = entries(material)?;
                if pair.len() != 2 {
                    return None;
                }
                let amount = number(pair[1])?;
                if amount > 0 {
                    drops.push(Drop {
                        kind: DropKind::Item,
                        id: number(pair[0])?,
                        count: amount.into(),
                    });
                }
            }
        }
        current = prev;
    }
    if current == id
        || visited.len() > MAX_LEVELS
        || rows.get(&current)?.get("prev").and_then(number)? != 0
    {
        return None;
    }
    let root_count = state
        .counts
        .get(&current)
        .or_else(|| base.get(&current))
        .copied()
        .unwrap_or(0)
        .checked_add(1)?;
    let mut next = state.clone();
    next.counts.insert(id, count - 1);
    next.counts.insert(current, root_count);
    if !next.valid() {
        return None;
    }
    let ledger = inventory
        .spend(
            ledger,
            &[Cost {
                kind: DropKind::Item,
                id: REVERT_ITEM,
                count: 1,
            }],
        )
        .ok()?;
    let ledger = inventory.grant(&ledger, &drops).ok()?;
    let effective = inventory.effective(&ledger);
    if effective.balance(DropKind::Resource, 1) > gold_limit {
        return None;
    }
    if drops
        .iter()
        .any(|drop| effective.balance(drop.kind.clone(), drop.id) > u64::from(u32::MAX))
    {
        return None;
    }
    Some((next, ledger))
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs14010) -> Option<Sc14011> {
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let mut base = BTreeMap::<u32, u32>::new();
    for item in Sc14001::decode(snapshot.payload(14001)?).ok()?.equip_list {
        let count = base.entry(item.id).or_default();
        *count = count.checked_add(item.count)?;
    }
    let data = ctx.gamedata?;
    let rows = &data.equipment_templates;
    let gold_limit = u64::try_from(data.gameset("max_gold")?.key_value).ok()?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let (state, ledger) = evaluate(
            request.equip_id,
            rows,
            &base,
            &doc.equipment.clone().unwrap_or_default(),
            &inventory,
            &doc.inventory.clone().unwrap_or_default(),
            gold_limit,
        )
        .ok_or(())?;
        doc.equipment = Some(state);
        doc.inventory = Some(ledger);
        Ok::<_, ()>(())
    })?;
    Some(Sc14011 {
        result: u32::from(result.is_err()),
    })
}
