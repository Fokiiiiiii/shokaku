use super::ledger::{DropKind, Inventory};
use crate::{
    proto::Iteminfo,
    wire::{WireField, WireMessage, WireValue},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Serialize, Deserialize)]
pub enum Slot {
    Limit(u32),
    ShapedLimit(u32, super::quantity::Shape),
    ExtraLimit(u32, u32, super::quantity::Shape),
    Item(u32),
    ShapedItem(u32, super::quantity::Shape),
    Field(Vec<u8>),
    Letter(u32, u32),
    AddedLetter(u32, u32, usize),
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Limit {
    pub(crate) month: u32,
    pub(crate) count: u32,
    moved: bool,
}

impl crate::player::document::PlayerDocument {
    pub(crate) fn import_item_limits(&mut self, month: u32) -> Option<()> {
        let mut layout = self.item_layout.clone()?;
        let mut rows = std::collections::BTreeMap::new();
        for slot in &mut layout {
            if let Slot::Field(bytes) = slot {
                let f = WireMessage::parse(bytes)?.fields.pop()?;
                if f.tag != 2 {
                    continue;
                }
                let body = f.value.as_bytes()?;
                let row = Iteminfo::decode(body).ok()?;
                let shape = super::quantity::Shape::import(body)?;
                if let std::collections::btree_map::Entry::Vacant(e) = rows.entry(row.id) {
                    e.insert(Limit {
                        month,
                        count: row.count,
                        moved: false,
                    });
                    *slot = if row.encode_to_vec() == body {
                        Slot::Limit(row.id)
                    } else {
                        Slot::ShapedLimit(row.id, shape)
                    };
                } else {
                    *slot = Slot::ExtraLimit(row.id, row.count, shape);
                }
            }
        }
        self.item_layout = Some(layout);
        self.item_limits = Some(rows);
        Some(())
    }
    pub(crate) fn store_limit(&mut self, id: u32, month: u32, count: u32) -> Option<()> {
        if let Some(slots) = &mut self.item_layout {
            slots.retain(|s| !matches!(s,Slot::ExtraLimit(key,_,_) if *key==id));
        }
        self.item_limits.as_mut()?.insert(
            id,
            Limit {
                month,
                count,
                moved: true,
            },
        );
        Some(())
    }
}

fn letter(id: u32, data: u32) -> Vec<u8> {
    WireMessage {
        fields: vec![WireField {
            tag: 3,
            value: WireValue::LengthDelimited(crate::proto::Itemmisc { id, data }.encode_to_vec()),
        }],
    }
    .encode()
}

fn letter_key(slot: &Slot) -> Option<(u32, u32)> {
    match slot {
        Slot::Letter(id, group) | Slot::AddedLetter(id, group, _) => Some((*id, *group)),
        Slot::Field(bytes) => {
            let f = WireMessage::parse(bytes)?.fields.pop()?;
            if f.tag != 3 {
                return None;
            }
            let row = crate::proto::Itemmisc::decode(f.value.as_bytes()?).ok()?;
            Some((row.id, row.data))
        }
        _ => None,
    }
}

impl crate::player::document::PlayerDocument {
    pub(crate) fn letter_count(&self, id: u32, group: u32) -> Option<usize> {
        Some(
            self.item_layout
                .as_ref()?
                .iter()
                .filter(|s| letter_key(s) == Some((id, group)))
                .map(|s| match s {
                    Slot::AddedLetter(_, _, n) => *n,
                    _ => 1,
                })
                .sum(),
        )
    }

    pub(crate) fn store_letters(&mut self) {
        let (Some(layout), Some(mail)) = (&mut self.item_layout, &mut self.mailbox) else {
            return;
        };
        if mail.used_letter_groups.is_empty() && mail.received_letter_groups.is_empty() {
            return;
        }
        let mut used = std::mem::take(&mut mail.used_letter_groups);
        let mut added = std::mem::take(&mut mail.received_letter_groups);
        layout.retain(|slot| {
            if let Slot::AddedLetter(id, group, n) = slot {
                *added.entry(*id).or_default().entry(*group).or_default() += n;
                return false;
            }
            if let Some((id, group)) = letter_key(slot)
                && let Some(n) = used.get_mut(&id).and_then(|g| g.get_mut(&group))
                && *n > 0
            {
                *n -= 1;
                return false;
            }
            true
        });
        for (id, groups) in added {
            for (group, n) in groups {
                let n = n.saturating_sub(
                    used.get(&id)
                        .and_then(|g| g.get(&group))
                        .copied()
                        .unwrap_or(0),
                );
                if n != 0 {
                    layout.push(Slot::AddedLetter(id, group, n));
                }
            }
        }
    }
}

pub(crate) fn import(bytes: &[u8]) -> Option<Vec<Slot>> {
    WireMessage::parse(bytes)?
        .fields
        .into_iter()
        .map(|field| {
            if field.tag == 3
                && let Some(body) = field.value.as_bytes()
                && let Ok(row) = crate::proto::Itemmisc::decode(body)
                && row.encode_to_vec() == body
            {
                return Some(Slot::Letter(row.id, row.data));
            }
            if field.tag != 1 {
                return Some(Slot::Field(
                    WireMessage {
                        fields: vec![field],
                    }
                    .encode(),
                ));
            }
            let bytes = field.value.as_bytes()?;
            let item = Iteminfo::decode(bytes).ok()?;
            if item.encode_to_vec() == bytes {
                Some(Slot::Item(item.id))
            } else {
                Some(Slot::ShapedItem(
                    item.id,
                    super::quantity::Shape::import(bytes)?,
                ))
            }
        })
        .collect()
}

pub(crate) fn parts(
    layout: &[Slot],
    inventory: &Inventory,
    limits: Option<&std::collections::BTreeMap<u32, Limit>>,
    period: Option<(u32, u32, u32)>,
) -> Option<(Vec<u8>, Vec<u8>)> {
    let mut payload = Vec::new();
    let mut added = Vec::new();
    let mut seen = BTreeSet::new();
    let limit_field = |id, count| {
        WireMessage {
            fields: vec![WireField {
                tag: 2,
                value: WireValue::LengthDelimited(Iteminfo { id, count }.encode_to_vec()),
            }],
        }
        .encode()
    };
    let current = period.and_then(|(id, month, legacy)| {
        let row = limits?.get(&id);
        let count = row
            .filter(|v| v.month == month)
            .map_or(0, |v| v.count)
            .saturating_add(legacy);
        (row.is_some_and(|v| v.moved) || count != row.map_or(0, |v| v.count)).then_some((id, count))
    });
    let mut ordered = Vec::new();
    let mut seen_limits = BTreeSet::new();
    let row = |id| -> Option<Vec<u8>> {
        let count = inventory.balance(DropKind::Item, id).try_into().ok()?;
        Some(
            WireMessage {
                fields: vec![WireField {
                    tag: 1,
                    value: WireValue::LengthDelimited(Iteminfo { id, count }.encode_to_vec()),
                }],
            }
            .encode(),
        )
    };
    for slot in layout {
        match slot {
            Slot::ExtraLimit(id, n, shape) => {
                if let Some((core, _)) = current {
                    if core != *id {
                        ordered.extend(limit_field(*id, *n));
                    }
                } else {
                    payload.extend(shape.field(2, *n)?);
                }
            }
            Slot::ShapedLimit(id, shape) => {
                let n = limits?.get(id)?.count;
                seen_limits.insert(*id);
                if let Some((core, _)) = current {
                    if core != *id {
                        ordered.extend(limit_field(*id, n));
                    }
                } else {
                    payload.extend(shape.field(2, n)?);
                }
            }
            Slot::Limit(id) => {
                let n = limits?.get(id)?.count;
                seen_limits.insert(*id);
                if let Some((core, _)) = current {
                    if *id != core {
                        ordered.extend(limit_field(*id, n));
                    }
                } else {
                    payload.extend(limit_field(*id, n));
                }
            }
            Slot::Field(bytes) => payload.extend(bytes),
            Slot::Letter(id, group) => payload.extend(letter(*id, *group)),
            Slot::AddedLetter(..) => {}
            Slot::Item(id) => {
                seen.insert(*id);
                payload.extend(row(*id)?);
            }
            Slot::ShapedItem(id, shape) => {
                seen.insert(*id);
                payload.extend(
                    shape.field(1, inventory.balance(DropKind::Item, *id).try_into().ok()?)?,
                );
            }
        }
    }
    for (&id, limit) in limits.into_iter().flatten() {
        if !seen_limits.contains(&id) && current.is_none_or(|(core, _)| core != id) {
            ordered.extend(limit_field(id, limit.count));
        }
    }
    if let Some((id, n)) = current
        && n != 0
    {
        ordered.extend(limit_field(id, n));
    }
    payload.extend(ordered);
    for id in inventory.item_ids().filter(|id| !seen.contains(id)) {
        added.extend(row(id)?);
    }
    for slot in layout {
        if let Slot::AddedLetter(id, group, n) = slot {
            let wire = letter(*id, *group);
            for _ in 0..*n {
                added.extend(&wire);
            }
        }
    }
    Some((payload, added))
}
