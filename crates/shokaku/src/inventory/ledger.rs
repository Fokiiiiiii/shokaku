use prost::Message;
use serde::{Deserialize, Serialize};
use shokaku_core::proto::{Sc11003, Sc15001};
use shokaku_core::wire::{WireMessage, WireValue};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DropKind {
    Resource,
    Item,
    Unsupported(u32),
}

impl DropKind {
    pub fn from_lua(value: u32) -> Self {
        match value {
            1 => Self::Resource,
            2 => Self::Item,
            other => Self::Unsupported(other),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cost {
    pub kind: DropKind,
    pub id: u32,
    pub count: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Drop {
    pub kind: DropKind,
    pub id: u32,
    pub count: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Delta {
    pub kind: DropKind,
    pub id: u32,
    pub amount: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ledger {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deltas: Vec<Delta>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current: Option<Inventory>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inventory {
    resources: BTreeMap<u32, u64>,
    items: BTreeMap<u32, u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InventoryError {
    Insufficient {
        kind: DropKind,
        id: u32,
        need: u64,
        have: u64,
    },
    Unsupported {
        kind: DropKind,
        id: u32,
    },
    InvalidCount,
    Overflow,
}

impl Inventory {
    pub(crate) fn resource_quantity(&self, id: u32) -> u64 {
        self.resources.get(&id).copied().unwrap_or(0)
    }
    pub(crate) fn resource_rows(&self) -> impl Iterator<Item = (u32, u64)> + '_ {
        self.resources.iter().map(|(&id, &n)| (id, n))
    }
    pub fn starting(snapshot: &crate::login::snapshot::Snapshot) -> Option<Self> {
        snapshot
            .inventory
            .get_or_init(|| {
                Self::import_packets(snapshot.payload(11003)?, snapshot.payload(15001)?)
            })
            .clone()
    }

    pub fn import_packets(resources: &[u8], items: &[u8]) -> Option<Self> {
        let player = Sc11003::decode(resources).ok()?;
        let bag = Sc15001::decode(items).ok()?;
        let mut result = Self::default();
        for resource in player.resource_list {
            add_base(
                &mut result.resources,
                resource.r#type,
                u64::from(resource.num),
            )?;
        }
        for item in bag.item_list {
            add_base(&mut result.items, item.id, u64::from(item.count))?;
        }
        Some(result)
    }

    pub(super) fn item_ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.items.keys().copied()
    }

    pub fn balance(&self, kind: DropKind, id: u32) -> u64 {
        match kind {
            DropKind::Resource if id == 4 => self
                .resources
                .get(&4)
                .copied()
                .unwrap_or(0)
                .saturating_add(self.resources.get(&14).copied().unwrap_or(0)),
            DropKind::Resource => self.resources.get(&id).copied().unwrap_or(0),
            DropKind::Item => self.items.get(&id).copied().unwrap_or(0),
            DropKind::Unsupported(_) => 0,
        }
    }

    pub fn effective(&self, ledger: &Ledger) -> Inventory {
        if let Some(current) = &ledger.current {
            return current.clone();
        }
        let mut result = self.clone();
        for delta in &ledger.deltas {
            let map = match delta.kind {
                DropKind::Resource => &mut result.resources,
                DropKind::Item => &mut result.items,
                DropKind::Unsupported(_) => continue,
            };
            if let Some(value) = apply_delta(map.get(&delta.id).copied().unwrap_or(0), delta.amount)
            {
                map.insert(delta.id, value);
            }
        }
        result
    }

    pub fn spend(&self, ledger: &Ledger, costs: &[Cost]) -> Result<Ledger, InventoryError> {
        let mut aggregated = BTreeMap::<(DropKind, u32), u64>::new();
        for cost in costs {
            validate(&cost.kind, cost.id, cost.count)?;
            let entry = aggregated.entry((cost.kind.clone(), cost.id)).or_default();
            *entry = entry
                .checked_add(cost.count)
                .ok_or(InventoryError::Overflow)?;
            if *entry > i64::MAX as u64 {
                return Err(InventoryError::Overflow);
            }
        }
        let effective = self.effective(ledger);
        let mut changes = Vec::<Delta>::new();
        for ((kind, id), count) in aggregated {
            let have = effective.balance(kind.clone(), id);
            if count > have {
                return Err(InventoryError::Insufficient {
                    kind,
                    id,
                    need: count,
                    have,
                });
            }
            if kind == DropKind::Resource && id == 4 {
                let free = effective
                    .resources
                    .get(&14)
                    .copied()
                    .unwrap_or(0)
                    .min(count);
                if free > 0 {
                    changes.push(Delta {
                        kind: kind.clone(),
                        id: 14,
                        amount: -(free as i64),
                    });
                }
                let paid = count - free;
                if paid > 0 {
                    changes.push(Delta {
                        kind,
                        id: 4,
                        amount: -(paid as i64),
                    });
                }
            } else {
                changes.push(Delta {
                    kind,
                    id,
                    amount: -(count as i64),
                });
            }
        }
        merge_changes(self, ledger, changes)
    }

    pub(crate) fn set_count(
        &self,
        ledger: &Ledger,
        kind: DropKind,
        id: u32,
        count: u32,
    ) -> Result<Ledger, InventoryError> {
        let effective = self.effective(ledger);
        let balances = match kind {
            DropKind::Resource => &effective.resources,
            DropKind::Item => &effective.items,
            DropKind::Unsupported(_) => return Err(InventoryError::Unsupported { kind, id }),
        };
        let have = balances.get(&id).copied().unwrap_or(0);
        let amount =
            i64::from(count) - i64::try_from(have).map_err(|_| InventoryError::Overflow)?;
        merge_changes(self, ledger, vec![Delta { kind, id, amount }])
    }

    pub fn grant(&self, ledger: &Ledger, drops: &[Drop]) -> Result<Ledger, InventoryError> {
        let mut aggregated = BTreeMap::<(DropKind, u32), u64>::new();
        for drop in drops {
            validate(&drop.kind, drop.id, drop.count)?;
            let entry = aggregated.entry((drop.kind.clone(), drop.id)).or_default();
            *entry = entry
                .checked_add(drop.count)
                .ok_or(InventoryError::Overflow)?;
            if *entry > i64::MAX as u64 {
                return Err(InventoryError::Overflow);
            }
        }
        let effective = self.effective(ledger);
        let mut changes = Vec::new();
        for ((kind, id), count) in aggregated {
            let have = effective.balance(kind.clone(), id);
            let updated = have.checked_add(count).ok_or(InventoryError::Overflow)?;
            if updated > i64::MAX as u64 {
                return Err(InventoryError::Overflow);
            }
            changes.push(Delta {
                kind,
                id,
                amount: count as i64,
            });
        }
        merge_changes(self, ledger, changes)
    }
}

pub fn project_resources(payload: &[u8], effective: &Inventory) -> Option<Vec<u8>> {
    let mut message = WireMessage::parse(payload)?;
    for field in &mut message.fields {
        if field.tag != 5 {
            continue;
        }
        if let WireValue::LengthDelimited(bytes) = &mut field.value {
            let mut resource = WireMessage::parse(bytes)?;
            let id = u32::try_from(resource.varint(1)?).ok()?;
            let count = effective.resources.get(&id).copied().unwrap_or(0);
            set_nested_varint(&mut resource, 2, count)?;
            *bytes = resource.encode();
        }
    }
    for (&id, &count) in &effective.resources {
        if !message
            .fields
            .iter()
            .any(|f| f.tag == 5 && nested_id(&f.value) == Some(id))
        {
            let mut resource = WireMessage::default();
            resource.set_varint(1, u64::from(id));
            resource.set_varint(2, count);
            message.fields.push(shokaku_core::wire::WireField {
                tag: 5,
                value: WireValue::LengthDelimited(resource.encode()),
            });
        }
    }
    Some(message.encode())
}

pub(crate) fn project_equipment_skins(
    payload: &[u8],
    deltas: &BTreeMap<u32, i64>,
) -> Option<Vec<u8>> {
    let mut skins = crate::proto::Sc14101::decode(payload).ok()?;
    for (&id, &delta) in deltas {
        let row = skins.equip_skin_list.iter_mut().find(|row| row.id == id);
        if let Some(row) = row {
            row.count = u32::try_from(i64::from(row.count).checked_add(delta)?).ok()?;
        } else if delta > 0 {
            skins.equip_skin_list.push(crate::proto::Equipskininfo {
                id,
                count: u32::try_from(delta).ok()?,
            });
        } else {
            return None;
        }
    }
    skins.equip_skin_list.retain(|row| row.count > 0);
    Some(skins.encode_to_vec())
}

pub fn project_items(payload: &[u8], effective: &Inventory) -> Option<Vec<u8>> {
    let mut message = WireMessage::parse(payload)?;
    let mut existing = BTreeMap::<u32, usize>::new();
    for field in &mut message.fields {
        if field.tag != 1 {
            continue;
        }
        if let WireValue::LengthDelimited(bytes) = &mut field.value {
            let mut item = WireMessage::parse(bytes)?;
            let id = u32::try_from(item.varint(1)?).ok()?;
            let count = effective.items.get(&id).copied().unwrap_or(0);
            set_nested_varint(&mut item, 2, count)?;
            *bytes = item.encode();
            *existing.entry(id).or_default() += 1;
        }
    }
    for (&id, &count) in &effective.items {
        if !existing.contains_key(&id) {
            let mut item = WireMessage::default();
            item.set_varint(1, u64::from(id));
            item.set_varint(2, count);
            message.fields.push(shokaku_core::wire::WireField {
                tag: 1,
                value: WireValue::LengthDelimited(item.encode()),
            });
        }
    }
    Some(message.encode())
}

fn nested_id(value: &WireValue) -> Option<u32> {
    let WireValue::LengthDelimited(bytes) = value else {
        return None;
    };
    u32::try_from(WireMessage::parse(bytes)?.varint(1)?).ok()
}

fn set_nested_varint(message: &mut WireMessage, tag: u32, value: u64) -> Option<()> {
    if value > u32::MAX as u64 {
        return None;
    }
    message.set_varint(tag, value);
    Some(())
}

fn add_base(map: &mut BTreeMap<u32, u64>, id: u32, amount: u64) -> Option<()> {
    let value = map.get(&id).copied().unwrap_or(0).checked_add(amount)?;
    map.insert(id, value);
    Some(())
}

fn apply_delta(value: u64, amount: i64) -> Option<u64> {
    if amount >= 0 {
        value.checked_add(amount as u64)
    } else {
        value.checked_sub(amount.unsigned_abs())
    }
}

fn validate(kind: &DropKind, id: u32, count: u64) -> Result<(), InventoryError> {
    if count == 0 {
        return Err(InventoryError::InvalidCount);
    }
    if let DropKind::Unsupported(_) = kind {
        return Err(InventoryError::Unsupported {
            kind: kind.clone(),
            id,
        });
    }
    if id == 0 || count > i64::MAX as u64 {
        return Err(InventoryError::InvalidCount);
    }
    Ok(())
}

pub(crate) fn merge_changes(
    inventory: &Inventory,
    ledger: &Ledger,
    changes: Vec<Delta>,
) -> Result<Ledger, InventoryError> {
    if let Some(mut current) = ledger.current.clone() {
        for delta in changes {
            let map = match delta.kind {
                DropKind::Resource => &mut current.resources,
                DropKind::Item => &mut current.items,
                DropKind::Unsupported(_) => {
                    return Err(InventoryError::Unsupported {
                        kind: delta.kind,
                        id: delta.id,
                    });
                }
            };
            let have = map.get(&delta.id).copied().unwrap_or(0);
            let next = apply_delta(have, delta.amount).ok_or(InventoryError::Overflow)?;
            map.insert(delta.id, next);
        }
        return Ok(Ledger {
            current: Some(current),
            ..Default::default()
        });
    }
    let mut totals = BTreeMap::<(DropKind, u32), i64>::new();
    for delta in ledger.deltas.iter().chain(changes.iter()) {
        let value = totals.entry((delta.kind.clone(), delta.id)).or_default();
        *value = value
            .checked_add(delta.amount)
            .ok_or(InventoryError::Overflow)?;
    }
    let result = Ledger {
        current: None,
        deltas: totals
            .into_iter()
            .filter_map(|((kind, id), amount)| (amount != 0).then_some(Delta { kind, id, amount }))
            .collect(),
    };
    for delta in &result.deltas {
        let base = match delta.kind {
            DropKind::Resource => inventory.resources.get(&delta.id).copied().unwrap_or(0),
            DropKind::Item => inventory.items.get(&delta.id).copied().unwrap_or(0),
            DropKind::Unsupported(_) => {
                return Err(InventoryError::Unsupported {
                    kind: delta.kind.clone(),
                    id: delta.id,
                });
            }
        };
        if apply_delta(base, delta.amount).is_none() {
            let total = i128::from(base) + i128::from(delta.amount);
            if total < 0 {
                return Err(InventoryError::Insufficient {
                    kind: delta.kind.clone(),
                    id: delta.id,
                    need: delta.amount.unsigned_abs(),
                    have: base,
                });
            }
            return Err(InventoryError::Overflow);
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inventory() -> Inventory {
        Inventory {
            resources: BTreeMap::from([(1, 100), (4, 5), (14, 10)]),
            items: BTreeMap::from([(200, 7)]),
        }
    }

    fn cost(kind: DropKind, id: u32, count: u64) -> Cost {
        Cost { kind, id, count }
    }
    fn drop_item(kind: DropKind, id: u32, count: u64) -> Drop {
        Drop { kind, id, count }
    }

    #[test]
    fn spend_is_aggregated_atomic_and_free_gems_are_used_first() {
        let inv = inventory();
        let original = Ledger::default();
        let costs = [
            cost(DropKind::Resource, 1, 40),
            cost(DropKind::Resource, 1, 60),
            cost(DropKind::Resource, 4, 12),
        ];
        let next = inv.spend(&original, &costs).unwrap();
        assert_eq!(inv.balance(DropKind::Resource, 1), 100);
        assert_eq!(inv.effective(&next).balance(DropKind::Resource, 1), 0);
        assert_eq!(inv.effective(&next).balance(DropKind::Resource, 4), 3);
        assert_eq!(next.deltas.iter().find(|d| d.id == 14).unwrap().amount, -10);
        assert_eq!(next.deltas.iter().find(|d| d.id == 4).unwrap().amount, -2);
        assert!(matches!(
            inv.spend(&original, &[cost(DropKind::Item, 200, 8)]),
            Err(InventoryError::Insufficient { .. })
        ));
        assert!(original.deltas.is_empty());
    }

    #[test]
    fn rejects_invalid_counts_and_unsupported_kinds() {
        let inv = inventory();
        assert_eq!(
            inv.spend(&Ledger::default(), &[cost(DropKind::Item, 200, 0)]),
            Err(InventoryError::InvalidCount)
        );
        assert!(matches!(
            inv.spend(&Ledger::default(), &[cost(DropKind::from_lua(3), 77, 1)]),
            Err(InventoryError::Unsupported { .. })
        ));
    }

    #[test]
    fn grant_handles_new_items_and_overflow() {
        let inv = inventory();
        let ledger = inv
            .grant(&Ledger::default(), &[drop_item(DropKind::Item, 999, 3)])
            .unwrap();
        assert_eq!(inv.effective(&ledger).balance(DropKind::Item, 999), 3);
        let mut full = inventory();
        full.resources.insert(1, u64::MAX);
        assert_eq!(
            full.grant(&Ledger::default(), &[drop_item(DropKind::Resource, 1, 1)]),
            Err(InventoryError::Overflow)
        );
    }

    #[test]
    fn ledger_round_trips_and_omits_empty_deltas() {
        assert_eq!(serde_json::to_string(&Ledger::default()).unwrap(), "{}");
        let ledger = Ledger {
            current: None,
            deltas: vec![Delta {
                kind: DropKind::Item,
                id: 9,
                amount: 4,
            }],
        };
        assert_eq!(
            serde_json::from_str::<Ledger>(&serde_json::to_string(&ledger).unwrap()).unwrap(),
            ledger
        );
    }

    #[test]
    fn cannot_spend_below_zero() {
        let inv = inventory();
        assert!(matches!(
            inv.spend(&Ledger::default(), &[cost(DropKind::Item, 200, 8)]),
            Err(InventoryError::Insufficient { .. })
        ));
    }

    #[test]
    fn projections_preserve_unknown_fields_and_reject_bad_wire() {
        let mut inv = inventory();
        inv.items.insert(999, 2);
        let mut item = WireMessage::default();
        item.set_varint(1, 200);
        item.set_varint(2, 7);
        let original = WireMessage {
            fields: vec![
                shokaku_core::wire::WireField {
                    tag: 77,
                    value: WireValue::Varint(123),
                },
                shokaku_core::wire::WireField {
                    tag: 1,
                    value: WireValue::LengthDelimited(item.encode()),
                },
            ],
        }
        .encode();
        let projected = WireMessage::parse(&project_items(&original, &inv).unwrap()).unwrap();
        assert_eq!(projected.fields[0].tag, 77);
        assert_eq!(projected.fields[0].value, WireValue::Varint(123));
        assert_eq!(projected.fields[1].tag, 1);
        assert_eq!(projected.fields[2].tag, 1);
        let mut resource = WireMessage::default();
        resource.set_varint(1, 1);
        resource.set_varint(2, 100);
        let resource_payload = WireMessage {
            fields: vec![
                shokaku_core::wire::WireField {
                    tag: 5,
                    value: WireValue::LengthDelimited(resource.encode()),
                },
                shokaku_core::wire::WireField {
                    tag: 88,
                    value: WireValue::Varint(456),
                },
            ],
        }
        .encode();
        let projected_resources =
            WireMessage::parse(&project_resources(&resource_payload, &inv).unwrap()).unwrap();
        let nested = match &projected_resources.fields[0].value {
            WireValue::LengthDelimited(bytes) => WireMessage::parse(bytes).unwrap(),
            _ => panic!(),
        };
        assert_eq!(nested.varint(2), Some(100));
        assert_eq!(projected_resources.fields[1].tag, 88);
        assert_eq!(projected_resources.fields[1].value, WireValue::Varint(456));
        assert!(project_items(&[0x0f], &inv).is_none());
        assert!(project_resources(&[0x0f], &inv).is_none());
    }

    #[test]
    fn from_login_rejects_invalid_payloads() {
        assert!(Inventory::import_packets(&[0x0f], &[]).is_none());
        assert!(Inventory::import_packets(&[], &[0x0f]).is_none());
    }

    #[test]
    fn from_login_reads_generated_messages() {
        let mut player = Sc11003::default();
        player.resource_list.push(shokaku_core::proto::Resource {
            r#type: 1,
            num: 123,
        });
        let mut bag = Sc15001::default();
        bag.item_list
            .push(shokaku_core::proto::Iteminfo { id: 200, count: 4 });
        let inv = Inventory::import_packets(&player.encode_to_vec(), &bag.encode_to_vec()).unwrap();
        assert_eq!(inv.balance(DropKind::Resource, 1), 123);
        assert_eq!(inv.balance(DropKind::Item, 200), 4);
    }
}
