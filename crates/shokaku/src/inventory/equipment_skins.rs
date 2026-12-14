use crate::{
    player::document::PlayerDocument,
    wire::{WireField, WireMessage, WireValue},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

type Rows = BTreeMap<u32, Vec<u8>>;

#[derive(Clone, Serialize, Deserialize)]
pub enum Slot {
    Skin(u32),
    Field(Vec<u8>),
}

pub(crate) fn import(doc: &mut PlayerDocument, payload: &[u8]) -> Option<()> {
    let mut order = Vec::new();
    let mut rows = Rows::new();
    for field in WireMessage::parse(payload)?.fields {
        if field.tag == 1 {
            let body = field.value.as_bytes()?;
            let row = WireMessage::parse(body)?;
            let id = u32::try_from(row.last_varint(1)?).ok()?;
            u32::try_from(row.last_varint(2)?).ok()?;
            if let std::collections::btree_map::Entry::Vacant(e) = rows.entry(id) {
                e.insert(body.to_vec());
                order.push(Slot::Skin(id));
            } else {
                order.push(Slot::Field(
                    WireMessage {
                        fields: vec![field],
                    }
                    .encode(),
                ));
            }
        } else {
            order.push(Slot::Field(
                WireMessage {
                    fields: vec![field],
                }
                .encode(),
            ));
        }
    }
    for (&id, &delta) in &doc.equipment_skin_deltas {
        adjust(&mut rows, id, delta)?;
    }
    doc.equipment_skin_order = Some(order);
    doc.equipment_skin_rows = rows;
    doc.equipment_skin_deltas.clear();
    Some(())
}

fn quantity(bytes: &[u8]) -> Option<u32> {
    WireMessage::parse(bytes)?.last_varint(2)?.try_into().ok()
}

pub(crate) fn count(doc: &PlayerDocument, id: u32) -> Option<u32> {
    doc.equipment_skin_rows
        .get(&id)
        .map_or(Some(0), |row| quantity(row))
}

pub(crate) fn adjust(rows: &mut Rows, id: u32, delta: i64) -> Option<()> {
    let current = rows.get(&id).map_or(Some(0), |row| quantity(row))?;
    let next = u32::try_from(i64::from(current).checked_add(delta)?).ok()?;
    if next == 0 {
        rows.remove(&id);
    } else {
        let mut row = match rows.get(&id) {
            Some(bytes) => WireMessage::parse(bytes)?,
            None => {
                let mut msg = WireMessage::default();
                msg.set_varint(1, id.into());
                msg
            }
        };
        row.set_varint(2, next.into());
        rows.insert(id, row.encode());
    }
    Some(())
}

pub(crate) fn packet(order: &[Slot], rows: &Rows) -> Vec<u8> {
    let mut out = Vec::new();
    let mut emitted = BTreeSet::new();
    let emit = |out: &mut Vec<u8>, row: &[u8]| {
        out.extend(
            WireMessage {
                fields: vec![WireField {
                    tag: 1,
                    value: WireValue::LengthDelimited(row.to_vec()),
                }],
            }
            .encode(),
        )
    };
    for slot in order {
        match slot {
            Slot::Skin(id) => {
                if let Some(row) = rows.get(id) {
                    emit(&mut out, row);
                    emitted.insert(*id);
                }
            }
            Slot::Field(bytes) => out.extend(bytes),
        }
    }
    for (id, row) in rows {
        if !emitted.contains(id) {
            emit(&mut out, row);
        }
    }
    out
}

pub(crate) fn login(doc: &PlayerDocument, baseline: &[u8]) -> Option<Vec<u8>> {
    if let Some(order) = &doc.equipment_skin_order {
        Some(packet(order, &doc.equipment_skin_rows))
    } else if doc.equipment_skin_deltas.is_empty() {
        Some(baseline.to_vec())
    } else {
        super::ledger::project_equipment_skins(baseline, &doc.equipment_skin_deltas)
    }
}
