use crate::{
    player::document::{Dorm3dState, PlayerDocument},
    proto::{ApartmentGift, ApartmentGiftShop},
    wire::{WireField, WireMessage, WireValue},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Serialize, Deserialize)]
pub enum Slot {
    Row(u32, u32),
    Deferred(u32, u32, Vec<u8>),
    Quantity(u32, u32, Vec<Part>),
    Vigor,
    Field(Vec<u8>),
}
#[derive(Clone, Serialize, Deserialize)]
pub enum Part {
    Number(u32),
    Field(Vec<u8>),
}
fn quantity_layout(bytes: &[u8], tag: u32) -> Option<Vec<Part>> {
    let mut fields = Vec::new();
    let mut seen = BTreeSet::new();
    for f in WireMessage::parse(bytes)?.fields.into_iter().rev() {
        if (f.tag == 2 || (f.tag == 3 && tag == 1))
            && f.value.as_varint().is_some()
            && seen.insert(f.tag)
        {
            fields.push(Part::Number(f.tag));
        } else {
            fields.push(Part::Field(WireMessage { fields: vec![f] }.encode()));
        }
    }
    fields.reverse();
    Some(fields)
}

pub(crate) fn import(doc: &mut PlayerDocument, bytes: &[u8]) -> Option<()> {
    if structured(doc, bytes).is_some() {
        return Some(());
    }
    let mut seen = BTreeSet::new();
    let mut order = Vec::new();
    for f in WireMessage::parse(bytes)?.fields {
        let id = f
            .value
            .as_bytes()
            .and_then(WireMessage::parse)
            .and_then(|m| m.last_varint(1))
            .and_then(|n| n.try_into().ok());
        if f.tag == 7 && f.value.as_varint().is_some() && seen.insert((7, 0)) {
            order.push(Slot::Vigor);
        } else if matches!(f.tag, 1 | 2 | 6 | 8 | 9)
            && let Some(id) = id
            && seen.insert((f.tag, id))
        {
            order.push(Slot::Deferred(
                f.tag,
                id,
                WireMessage { fields: vec![f] }.encode(),
            ));
        } else {
            order.push(Slot::Field(WireMessage { fields: vec![f] }.encode()));
        }
    }
    doc.apartment_order = Some(order);
    doc.dorm3d.get_or_insert_with(Default::default);
    Some(())
}
pub(crate) fn adopt(doc: &mut PlayerDocument) {
    let (Some(slots), Some(s)) = (&mut doc.apartment_order, &doc.dorm3d) else {
        return;
    };
    for slot in slots {
        if let Slot::Deferred(tag, id, _) = slot
            && match tag {
                1 => s.gifts.contains_key(id),
                2 => s.ships.contains_key(id),
                6 => s.furniture.contains_key(id),
                8 => s.rooms.contains_key(id),
                9 => s.ins.contains_key(id),
                _ => false,
            }
        {
            *slot = Slot::Row(*tag, *id);
        }
    }
}
fn structured(doc: &mut PlayerDocument, bytes: &[u8]) -> Option<()> {
    let mut state = doc.dorm3d.clone().unwrap_or_default();
    let mut order = Vec::new();
    let mut seen = BTreeSet::new();
    for field in WireMessage::parse(bytes)?.fields {
        let tag = field.tag;
        match tag {
            1 | 2 | 6 | 8 | 9 => {
                let bytes = field.value.as_bytes()?;
                let id = WireMessage::parse(bytes)?.last_varint(1)?.try_into().ok()?;
                if !seen.insert((tag, id)) {
                    order.push(Slot::Field(
                        WireMessage {
                            fields: vec![field],
                        }
                        .encode(),
                    ));
                    continue;
                }
                let mut shape = None;
                match tag {
                    1 => {
                        let row = ApartmentGift::decode(bytes).ok()?;
                        if row.encode_to_vec() != bytes {
                            shape = Some(quantity_layout(bytes, tag)?);
                        }
                        state
                            .gifts
                            .entry(id)
                            .or_insert([row.number, row.used_number]);
                    }
                    6 => {
                        let row = ApartmentGiftShop::decode(bytes).ok()?;
                        if row.encode_to_vec() != bytes {
                            shape = Some(quantity_layout(bytes, tag)?);
                        }
                        state.furniture.entry(id).or_insert(row.count);
                    }
                    _ => {
                        let table = match tag {
                            2 => &mut state.ships,
                            8 => &mut state.rooms,
                            _ => &mut state.ins,
                        };
                        table.entry(id).or_insert_with(|| bytes.to_vec());
                    }
                }
                order.push(if let Some(shape) = shape {
                    Slot::Quantity(tag, id, shape)
                } else {
                    Slot::Row(tag, id)
                });
            }
            7 => {
                field.value.as_varint()?;
                if !seen.insert((7, 0)) {
                    order.push(Slot::Field(
                        WireMessage {
                            fields: vec![field],
                        }
                        .encode(),
                    ));
                    continue;
                }
                order.push(Slot::Vigor);
            }
            _ => order.push(Slot::Field(
                WireMessage {
                    fields: vec![field],
                }
                .encode(),
            )),
        }
    }
    if !super::overview::valid_state(&state) {
        return None;
    }
    doc.apartment_order = Some(order);
    doc.dorm3d = Some(state);
    Some(())
}

pub(crate) fn packet(
    order: &[Slot],
    state: &Dorm3dState,
    now: u32,
    region: crate::login::Region,
) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut seen = BTreeSet::new();
    let row = |tag, id| -> Option<Vec<u8>> {
        let body = match tag {
            1 => {
                let &[number, used_number] = state.gifts.get(&id)?;
                ApartmentGift {
                    gift_id: id,
                    number,
                    used_number,
                }
                .encode_to_vec()
            }
            6 => ApartmentGiftShop {
                gift_id: id,
                count: *state.furniture.get(&id)?,
            }
            .encode_to_vec(),
            2 => state.ships.get(&id)?.clone(),
            8 => state.rooms.get(&id)?.clone(),
            9 => state.ins.get(&id)?.clone(),
            _ => return None,
        };
        Some(
            WireMessage {
                fields: vec![WireField {
                    tag,
                    value: WireValue::LengthDelimited(body),
                }],
            }
            .encode(),
        )
    };
    let mut vigor = WireMessage::default();
    vigor.set_varint(7, super::weekly::vigor_used(state, now, region).into());
    for slot in order {
        match slot {
            Slot::Field(b) => bytes.extend(b),
            Slot::Deferred(tag, id, raw) => {
                seen.insert((*tag, *id));
                if let Some(body) = row(*tag, *id) {
                    bytes.extend(body);
                } else {
                    bytes.extend(raw);
                }
            }
            Slot::Quantity(tag, id, shape) => {
                seen.insert((*tag, *id));
                let counts = if *tag == 1 {
                    *state.gifts.get(id)?
                } else {
                    [*state.furniture.get(id)?, 0]
                };
                let mut body = Vec::new();
                let mut placed = BTreeSet::new();
                for part in shape {
                    match part {
                        Part::Field(b) => body.extend(b),
                        Part::Number(n) => {
                            placed.insert(*n);
                            body.extend(
                                WireMessage {
                                    fields: vec![WireField {
                                        tag: *n,
                                        value: WireValue::Varint(counts[(*n - 2) as usize].into()),
                                    }],
                                }
                                .encode(),
                            );
                        }
                    }
                }
                for (i, n) in counts.into_iter().enumerate() {
                    let key = i as u32 + 2;
                    if !placed.contains(&key) && n != 0 {
                        body.extend(
                            WireMessage {
                                fields: vec![WireField {
                                    tag: key,
                                    value: WireValue::Varint(n.into()),
                                }],
                            }
                            .encode(),
                        );
                    }
                }
                bytes.extend(
                    WireMessage {
                        fields: vec![WireField {
                            tag: *tag,
                            value: WireValue::LengthDelimited(body),
                        }],
                    }
                    .encode(),
                );
            }
            Slot::Vigor => {
                bytes.extend(vigor.encode());
                seen.insert((7, 0));
            }
            Slot::Row(tag, id) => {
                if let Some(body) = row(*tag, *id) {
                    bytes.extend(body);
                }
                seen.insert((*tag, *id));
            }
        }
    }
    for (tag, records) in [(8, &state.rooms), (2, &state.ships), (9, &state.ins)] {
        for id in records.keys().filter(|id| !seen.contains(&(tag, **id))) {
            bytes.extend(row(tag, *id)?);
        }
    }
    if !seen.contains(&(7, 0)) {
        bytes.extend(vigor.encode());
    }
    for id in state
        .furniture
        .keys()
        .filter(|id| !seen.contains(&(6, **id)))
    {
        bytes.extend(row(6, *id)?);
    }
    for id in state.gifts.keys().filter(|id| !seen.contains(&(1, **id))) {
        bytes.extend(row(1, *id)?);
    }
    Some(bytes)
}
