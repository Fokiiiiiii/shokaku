use std::collections::{BTreeMap, BTreeSet};

use prost::Message;
use serde_json::Value;

use crate::equipment::upgrade::EquipmentState;
use crate::inventory::ledger::{Drop, DropKind, Inventory};
use crate::network::router::{Commander, Ctx};
use crate::packet::{Packet, Required};
use crate::proto::{Cs14008, Equipinfo, Sc14001, Sc14009};
use crate::wire::{WireMessage, has_fields};

const MAX_ENTRIES: usize = 4096;

pub struct Destroy;
impl Packet for Destroy {
    const REQUEST: u16 = 14008;
    const RESPONSE: u16 = 14009;
    type Request = Cs14008;
    type Response = Sc14009;

    fn valid_payload(payload: &[u8]) -> bool {
        WireMessage::parse(payload).is_some_and(|wire| {
            wire.repeated(1).all(|value| {
                value
                    .as_bytes()
                    .is_some_and(|bytes| has_fields(bytes, Equipinfo::REQUIRED))
            })
        })
    }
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

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs14008) -> Option<Sc14009> {
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let mut base = BTreeMap::<u32, u32>::new();
    for item in Sc14001::decode(snapshot.payload(14001)?).ok()?.equip_list {
        let count = base.entry(item.id).or_default();
        *count = count.checked_add(item.count)?;
    }
    let rows = &ctx.gamedata?.equipment_templates;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if request.equip_list.is_empty() || request.equip_list.len() > MAX_ENTRIES {
            return Err(());
        }
        let mut state: EquipmentState = doc.equipment.clone().unwrap_or_default();
        let mut seen = BTreeSet::new();
        let mut drops = Vec::new();
        for item in &request.equip_list {
            if item.id == 0 || item.count == 0 || !seen.insert(item.id) {
                return Err(());
            }
            let row = rows.get(&item.id).ok_or(())?;
            let current = state
                .counts
                .get(&item.id)
                .or_else(|| base.get(&item.id))
                .copied()
                .unwrap_or(0);
            let remaining = current.checked_sub(item.count).ok_or(())?;
            state.counts.insert(item.id, remaining);
            let gold = row.get("destory_gold").and_then(number).unwrap_or(0);
            if gold > 0 {
                drops.push(Drop {
                    kind: DropKind::Resource,
                    id: 1,
                    count: u64::from(gold) * u64::from(item.count),
                });
            }
            if let Some(materials) = row.get("destory_item") {
                for material in entries(materials).ok_or(())? {
                    let pair = entries(material).ok_or(())?;
                    if pair.len() != 2 {
                        return Err(());
                    }
                    let id = number(pair[0]).ok_or(())?;
                    let amount = number(pair[1]).ok_or(())?;
                    if amount > 0 {
                        drops.push(Drop {
                            kind: DropKind::Item,
                            id,
                            count: u64::from(amount) * u64::from(item.count),
                        });
                    }
                }
            }
        }
        if !state.valid() {
            return Err(());
        }
        let ledger = inventory
            .grant(&doc.inventory.clone().unwrap_or_default(), &drops)
            .map_err(|_| ())?;
        let effective = inventory.effective(&ledger);
        if drops
            .iter()
            .any(|drop| effective.balance(drop.kind.clone(), drop.id) > u64::from(u32::MAX))
        {
            return Err(());
        }
        doc.equipment = Some(state);
        doc.inventory = Some(ledger);
        Ok::<_, ()>(())
    })?;
    Some(Sc14009 {
        result: u32::from(result.is_err()),
    })
}
