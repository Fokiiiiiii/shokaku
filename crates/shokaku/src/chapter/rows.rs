use crate::{
    player::document::PlayerDocument,
    wire::{WireField, WireMessage, WireValue},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Deserialize, Serialize)]
pub enum Slot {
    Chapter(u32),
    ExtraChapter(u32, Vec<u8>),
    Record(u32),
    ShapedRecord(u32, crate::inventory::quantity::Shape),
    ExtraRecord(u32, u32, crate::inventory::quantity::Shape),
    Field(Vec<u8>),
}

pub type Rows = BTreeMap<u32, Vec<u8>>;

impl PlayerDocument {
    pub(crate) fn take_chapter_fields(&mut self) {
        let Some(slots) = &mut self.chapter_layout else {
            return;
        };
        let mut mask = 0u16;
        for (active, tags) in [
            (self.remaster_tickets.is_some(), 1 << 2),
            (self.chapter_elite.is_some(), 1 << 3),
            (self.chapter_auto_time.is_some(), 1 << 5 | 1 << 9),
            (self.chapter_auto_ops.is_some(), 1 << 6 | 1 << 7 | 1 << 8),
            (self.chapter_auto_run.is_some(), 1 << 5 | 1 << 6),
        ] {
            if active {
                mask |= tags;
            }
        }
        if self.chapter_owned_fields == Some(mask) {
            return;
        }
        slots.retain(|slot| {
            let Slot::Field(bytes) = slot else {
                return true;
            };
            let Some(f) = WireMessage::parse(bytes).and_then(|mut m| m.fields.pop()) else {
                return true;
            };
            if f.tag >= 16 || mask & (1 << f.tag) == 0 {
                return true;
            }
            if f.tag == 2
                && let Some(react) = f
                    .value
                    .as_bytes()
                    .and_then(|v| crate::proto::ReactchapterInfo::decode(v).ok())
            {
                self.chapter_react_active = Some((react.active_timestamp, react.active_id));
            }
            false
        });
        self.chapter_owned_fields = Some(mask);
    }
    pub(crate) fn campaign_packet(&self, now: u32) -> Option<Vec<u8>> {
        let bytes = packet(
            self.chapter_layout.as_ref()?,
            &self.chapter_progress,
            self.chapter_records_changed
                .map(|_| &self.chapter_auto_records),
        )?;
        if self.chapter_owned_fields.unwrap_or(0) == 0
            && self.chapter_clear_days.is_empty()
            && !self
                .chapter_records_changed
                .unwrap_or(!self.chapter_auto_records.is_empty())
        {
            return Some(bytes);
        }
        let mut current = crate::proto::Sc13001::decode(bytes.as_slice()).ok()?;
        if let Some((time, id)) = self.chapter_react_active {
            current.react_chapter = Some(crate::proto::ReactchapterInfo {
                active_timestamp: time,
                active_id: id,
                ..Default::default()
            });
        }
        super::campaign::progress::apply_fields(&mut current, self, now)?;
        Some(current.encode_to_vec())
    }
}

pub fn import(doc: &mut PlayerDocument, payload: &[u8]) -> Option<()> {
    let mut imported = Rows::new();
    let mut layout = Vec::new();
    for field in WireMessage::parse(payload)?.fields {
        if field.tag == 1
            && let WireValue::LengthDelimited(bytes) = &field.value
        {
            let id = u32::try_from(WireMessage::parse(bytes)?.last_varint(1)?).ok()?;
            if doc.chapter_progress.contains_key(&id) {
                continue;
            }
            match imported.entry(id) {
                std::collections::btree_map::Entry::Vacant(entry) => {
                    entry.insert(bytes.clone());
                    layout.push(Slot::Chapter(id));
                }
                std::collections::btree_map::Entry::Occupied(_) => {
                    layout.push(Slot::ExtraChapter(id, bytes.clone()))
                }
            }
        } else {
            layout.push(Slot::Field(
                WireMessage {
                    fields: vec![field],
                }
                .encode(),
            ));
        }
    }
    doc.chapter_progress.append(&mut imported);
    if let Some((layout, records)) = import_records(&layout, &doc.chapter_auto_records) {
        doc.chapter_records_changed = Some(!doc.chapter_auto_records.is_empty());
        doc.chapter_auto_records = records;
        doc.chapter_layout = Some(layout);
    } else {
        doc.chapter_layout = Some(layout);
    }
    Some(())
}

fn import_records(
    layout: &[Slot],
    saved: &BTreeMap<u32, u32>,
) -> Option<(Vec<Slot>, BTreeMap<u32, u32>)> {
    let mut slots = Vec::new();
    let mut records = BTreeMap::new();
    for slot in layout {
        if let Slot::Field(bytes) = slot {
            let field = WireMessage::parse(bytes)?.fields.pop()?;
            if field.tag == 4 {
                let bytes = field.value.as_bytes()?;
                let row = crate::proto::ChapterAutoRecord::decode(bytes).ok()?;
                if row.r#type == 1 {
                    if !saved.contains_key(&row.id) {
                        if let std::collections::btree_map::Entry::Vacant(e) = records.entry(row.id)
                        {
                            e.insert(row.seconds);
                            slots.push(if row.encode_to_vec() == bytes {
                                Slot::Record(row.id)
                            } else {
                                Slot::ShapedRecord(
                                    row.id,
                                    crate::inventory::quantity::Shape::import_tag(bytes, 3)?,
                                )
                            });
                        } else {
                            slots.push(Slot::ExtraRecord(
                                row.id,
                                row.seconds,
                                crate::inventory::quantity::Shape::import_tag(bytes, 3)?,
                            ));
                        }
                    }
                    continue;
                }
            }
        }
        slots.push(slot.clone());
    }
    records.extend(saved);
    Some((slots, records))
}

pub(crate) fn best_time(
    doc: &mut PlayerDocument,
    id: u32,
    seconds: u32,
    baseline: impl FnOnce() -> u32,
) -> u32 {
    if let Some(changed) = &mut doc.chapter_records_changed {
        *changed = true;
        if let Some(layout) = &mut doc.chapter_layout {
            layout.retain(|slot| !matches!(slot,Slot::Record(key)|Slot::ShapedRecord(key,_)|Slot::ExtraRecord(key,_,_) if *key == id));
        }
        let prior = doc
            .chapter_auto_records
            .get(&id)
            .copied()
            .filter(|v| *v != 0)
            .unwrap_or(seconds);
        let best = seconds.min(prior);
        doc.chapter_auto_records.insert(id, best);
        best
    } else {
        let record = doc.chapter_auto_records.entry(id).or_insert_with(baseline);
        *record = (*record).min(seconds);
        *record
    }
}

pub fn save(doc: &mut PlayerDocument, id: u32, bytes: Vec<u8>) {
    if let Some(layout) = &mut doc.chapter_layout {
        layout.retain(
            |slot| !matches!(slot, Slot::Chapter(key)|Slot::ExtraChapter(key,_) if *key == id),
        );
    }
    doc.chapter_progress.insert(id, bytes);
}

pub fn packet(
    layout: &[Slot],
    rows: &Rows,
    records: Option<&BTreeMap<u32, u32>>,
) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut emitted = BTreeSet::new();
    let append = |body: &[u8], output: &mut Vec<u8>| {
        output.extend(
            WireMessage {
                fields: vec![WireField {
                    tag: 1,
                    value: WireValue::LengthDelimited(body.to_vec()),
                }],
            }
            .encode(),
        );
    };
    let mut emitted_records = BTreeSet::new();
    let record = |id, seconds| {
        WireMessage {
            fields: vec![WireField {
                tag: 4,
                value: WireValue::LengthDelimited(
                    crate::proto::ChapterAutoRecord {
                        r#type: 1,
                        id,
                        seconds,
                    }
                    .encode_to_vec(),
                ),
            }],
        }
        .encode()
    };
    for slot in layout {
        match slot {
            Slot::Record(id) => {
                bytes.extend(record(*id, *records?.get(id)?));
                emitted_records.insert(*id);
            }
            Slot::Chapter(id) => {
                append(rows.get(id)?, &mut bytes);
                emitted.insert(*id);
            }
            Slot::Field(field) => bytes.extend(field),
            Slot::ExtraChapter(_, body) => append(body, &mut bytes),
            Slot::ShapedRecord(id, shape) => {
                bytes.extend(shape.field(4, *records?.get(id)?)?);
                emitted_records.insert(*id);
            }
            Slot::ExtraRecord(_, seconds, shape) => bytes.extend(shape.field(4, *seconds)?),
        }
    }
    for (id, body) in rows {
        if !emitted.contains(id) {
            append(body, &mut bytes);
        }
    }
    if let Some(records) = records {
        for (&id, &seconds) in records {
            if !emitted_records.contains(&id) {
                bytes.extend(record(id, seconds));
            }
        }
    }
    Some(bytes)
}
pub(crate) const UNDATED_REPAIRS: u64 = u64::MAX;

pub(crate) fn session_packet(count: u32, chapter: Option<&[u8]>) -> Vec<u8> {
    let mut packet = crate::wire::WireMessage::default();
    packet.set_varint(1, count.into());
    if let Some(bytes) = chapter {
        packet.set_length_delimited(2, bytes.to_vec());
    }
    packet.encode()
}

pub(crate) fn import_session(
    doc: &mut crate::player::document::PlayerDocument,
    payload: &[u8],
) -> Option<()> {
    let wire = crate::wire::WireMessage::parse(payload)?;
    let count = wire.last_varint(1)?.try_into().ok()?;
    let chapter = wire.length_delimited(2);
    if session_packet(count, chapter) != payload {
        doc.session_fields = crate::login::field_order::capture(payload, &[1, 2]);
    }
    if let Some(bytes) = chapter {
        doc.chapter_session.get_or_insert_with(|| bytes.to_vec());
    }
    doc.chapter_repairs.get_or_insert((UNDATED_REPAIRS, count));
    doc.chapter_session_current = true;
    Some(())
}
