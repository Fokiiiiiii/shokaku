use crate::wire::{WireField, WireMessage, WireValue};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Serialize, Deserialize)]
pub enum Slot {
    Value(u32),
    Field(Vec<u8>),
}
pub(crate) fn capture(bytes: &[u8], owned: &[u32]) -> Option<Vec<Slot>> {
    Some(
        WireMessage::parse(bytes)?
            .fields
            .into_iter()
            .map(|f| {
                if owned.contains(&f.tag) {
                    Slot::Value(f.tag)
                } else {
                    Slot::Field(WireMessage { fields: vec![f] }.encode())
                }
            })
            .collect(),
    )
}
pub(crate) fn packet(
    order: &[Slot],
    owned: &[u32],
    value: impl Fn(u32) -> Option<WireValue>,
) -> Vec<u8> {
    let emit = |tag| {
        value(tag)
            .map(|value| {
                WireMessage {
                    fields: vec![WireField { tag, value }],
                }
                .encode()
            })
            .unwrap_or_default()
    };
    let mut body = Vec::new();
    let mut seen = BTreeSet::new();
    for slot in order {
        match slot {
            Slot::Value(tag) => {
                body.extend(emit(*tag));
                seen.insert(*tag);
            }
            Slot::Field(bytes) => body.extend(bytes),
        }
    }
    for tag in owned.iter().filter(|tag| !seen.contains(tag)) {
        body.extend(emit(*tag));
    }
    body
}
