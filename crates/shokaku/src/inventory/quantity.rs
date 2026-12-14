use crate::wire::{WireField, WireMessage, WireValue};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Shape {
    #[serde(default = "quantity_tag")]
    tag: u32,
    other: Vec<u8>,
    pos: Option<usize>,
}
fn quantity_tag() -> u32 {
    2
}
impl Shape {
    pub(crate) fn import(bytes: &[u8]) -> Option<Self> {
        Self::import_tag(bytes, 2)
    }
    pub(crate) fn import_tag(bytes: &[u8], tag: u32) -> Option<Self> {
        let mut record = WireMessage::parse(bytes)?;
        let pos = record
            .fields
            .iter()
            .position(|f| f.tag == tag && f.value.as_varint().is_some());
        if let Some(pos) = pos {
            record.fields.remove(pos);
        }
        Some(Self {
            tag,
            other: record.encode(),
            pos,
        })
    }
    pub(crate) fn field(&self, tag: u32, count: u32) -> Option<Vec<u8>> {
        let mut row = WireMessage::parse(&self.other)?;
        if self.pos.is_some() || count != 0 {
            row.fields.insert(
                self.pos.unwrap_or(row.fields.len()),
                WireField {
                    tag: self.tag,
                    value: WireValue::Varint(count.into()),
                },
            );
        }
        Some(
            WireMessage {
                fields: vec![WireField {
                    tag,
                    value: WireValue::LengthDelimited(row.encode()),
                }],
            }
            .encode(),
        )
    }
}
