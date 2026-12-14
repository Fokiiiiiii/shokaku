use crate::{
    player::document::PlayerDocument,
    wire::{WireField, WireMessage, WireValue},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
enum Slot {
    Field(Vec<u8>),
    Number(u32),
}
#[derive(Clone, Serialize, Deserialize)]
pub struct ClockRows {
    captured: u32,
    end_stamp: u32,
    end_count: u64,
    first: Vec<Slot>,
    last: Vec<Slot>,
}

impl ClockRows {
    pub(crate) fn captured_month(&self, region: &str) -> u32 {
        crate::minigame::game_room_settlement::month(self.captured, region)
    }
}

fn layout(bytes: &[u8], end: bool) -> Option<Vec<Slot>> {
    let mut slots = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for f in WireMessage::parse(bytes)?.fields {
        if (matches!(f.tag, 1 | 2) || (end && f.tag == 3))
            && f.value.as_varint().is_some()
            && seen.insert(f.tag)
        {
            slots.push(Slot::Number(f.tag));
        } else {
            slots.push(Slot::Field(WireMessage { fields: vec![f] }.encode()));
        }
    }
    if !seen.contains(&2) {
        slots.push(Slot::Number(2));
    }
    Some(slots)
}
impl PlayerDocument {
    pub(crate) fn import_clock(&mut self, first: &[u8], end: &[u8]) -> Option<()> {
        let a = WireMessage::parse(first)?;
        let b = WireMessage::parse(end)?;
        self.clock_rows = Some(ClockRows {
            captured: a.last_varint(1)?.try_into().ok()?,
            end_stamp: b.last_varint(1)?.try_into().ok()?,
            end_count: b.last_varint(3)?,
            first: layout(first, false)?,
            last: layout(end, true)?,
        });
        Some(())
    }
    pub(crate) fn clock_packet(&self, id: u16, now: Option<u32>) -> Option<Vec<u8>> {
        let times = self.clock_rows.as_ref()?;
        let end = id == 11002;
        let stamp = now.unwrap_or(if end { times.end_stamp } else { times.captured });
        let monday = super::monday_reference(crate::login::Region::parse(&self.region)?);
        let count = if end && self.ship_layout.is_some() {
            self.base_ship_count()
        } else {
            times.end_count
        };
        let mut bytes = Vec::new();
        for slot in if end { &times.last } else { &times.first } {
            match slot {
                Slot::Field(b) => bytes.extend(b),
                Slot::Number(tag) => bytes.extend(
                    WireMessage {
                        fields: vec![WireField {
                            tag: *tag,
                            value: WireValue::Varint(match tag {
                                1 => stamp.into(),
                                2 => monday.into(),
                                3 => count,
                                _ => return None,
                            }),
                        }],
                    }
                    .encode(),
                ),
            }
        }
        Some(bytes)
    }
}
