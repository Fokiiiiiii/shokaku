use super::*;
use crate::wire::{WireField, WireMessage, WireValue};

#[derive(Clone, Serialize, Deserialize)]
enum Part {
    Field(Vec<u8>),
    Number(u32),
}
#[derive(Clone, Serialize, Deserialize)]
pub(super) enum Slot {
    Field(Vec<u8>),
    Entry(u32, Shape),
    Duplicate(u32, Shape, TaskEntry),
}
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Shape(Vec<Part>);
fn field(tag: u32, value: WireValue) -> Vec<u8> {
    WireMessage {
        fields: vec![WireField { tag, value }],
    }
    .encode()
}

impl Shape {
    fn import(bytes: &[u8]) -> Option<Self> {
        let mut m = WireMessage::parse(bytes)?;
        let mut seen = BTreeSet::new();
        let mut parts = Vec::new();
        for f in m.fields.drain(..).rev() {
            parts.push(
                if matches!(f.tag, 1..=4) && f.value.as_varint().is_some() && seen.insert(f.tag) {
                    Part::Number(f.tag)
                } else {
                    Part::Field(WireMessage { fields: vec![f] }.encode())
                },
            );
        }
        parts.reverse();
        Some(Self(parts))
    }
    fn row(&self, t: &Taskinfo) -> Vec<u8> {
        let mut bytes = Vec::new();
        for p in &self.0 {
            match p {
                Part::Field(b) => bytes.extend(b),
                Part::Number(tag) => bytes.extend(field(
                    *tag,
                    WireValue::Varint(
                        match tag {
                            1 => t.id,
                            2 => t.progress,
                            3 => t.accept_time,
                            _ => t.submit_time,
                        }
                        .into(),
                    ),
                )),
            }
        }
        for (tag, n) in [
            (1, t.id),
            (2, t.progress),
            (3, t.accept_time),
            (4, t.submit_time),
        ] {
            if n != 0
                && !self
                    .0
                    .iter()
                    .any(|p| matches!(p,Part::Number(i) if *i==tag))
            {
                bytes.extend(field(tag, WireValue::Varint(n.into())));
            }
        }
        field(1, WireValue::LengthDelimited(bytes))
    }
}

impl TaskState {
    pub(super) fn import_wire(previous: Option<&Self>, payload: &[u8]) -> Option<Self> {
        let mut state = previous.cloned().unwrap_or_default();
        let mut order = Vec::new();
        let mut slots = Vec::new();
        let updated: BTreeSet<_> = state.entries.keys().copied().collect();
        for f in WireMessage::parse(payload)?.fields {
            if f.tag != 1 {
                slots.push(Slot::Field(WireMessage { fields: vec![f] }.encode()));
                continue;
            }
            let b = f.value.as_bytes()?;
            let t = Taskinfo::decode(b).ok()?;
            if t.id == 0 {
                slots.push(Slot::Field(WireMessage { fields: vec![f] }.encode()));
                continue;
            }
            if updated.contains(&t.id) {
                continue;
            }
            let entry = TaskEntry {
                progress: t.progress,
                accept_time: t.accept_time,
                submit_time: t.submit_time,
            };
            let shape = Shape::import(b)?;
            if let std::collections::btree_map::Entry::Vacant(v) = state.entries.entry(t.id) {
                v.insert(entry);
                order.push(t.id);
                slots.push(Slot::Entry(t.id, shape));
            } else {
                slots.push(Slot::Duplicate(t.id, shape, entry));
            }
        }
        state.order = Some(order);
        state.wire = Some(slots);
        state.valid().then_some(state)
    }
    pub(super) fn encode_entries(
        &self,
        packet: Sc20001,
        clock: Option<(u32, crate::login::Region)>,
    ) -> Vec<u8> {
        let Some(slots) = &self.wire else {
            return packet.encode_to_vec();
        };
        let entries: BTreeMap<_, _> = packet.info.iter().map(|e| (e.id, e)).collect();
        let mut bytes = Vec::new();
        let mut seen = BTreeSet::new();
        for slot in slots {
            match slot {
                Slot::Field(b) => bytes.extend(b),
                Slot::Entry(id, shape) => {
                    if let Some(t) = entries.get(id) {
                        seen.insert(*id);
                        bytes.extend(shape.row(t));
                    }
                }
                Slot::Duplicate(id, shape, e) => {
                    if clock.is_some_and(|(now, region)| {
                        matches!(*id, DAILY_BATTLE_WIN | DAILY_CHALLENGE_WIN)
                            && !same_task_day(e.accept_time, now, region)
                    }) {
                        continue;
                    }
                    bytes.extend(shape.row(&Taskinfo {
                        id: *id,
                        progress: e.progress,
                        accept_time: e.accept_time,
                        submit_time: e.submit_time,
                    }));
                }
            }
        }
        for t in &packet.info {
            if !seen.contains(&t.id) {
                bytes.extend(field(1, WireValue::LengthDelimited(t.encode_to_vec())));
            }
        }
        bytes
    }
    pub(super) fn remove_slots(&mut self, id: u32) {
        if let Some(slots) = &mut self.wire {
            slots.retain(|s| !matches!(s,Slot::Entry(i,_)|Slot::Duplicate(i,_,_) if *i==id));
        }
    }
}
