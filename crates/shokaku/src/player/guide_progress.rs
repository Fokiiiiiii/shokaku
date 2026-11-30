use crate::wire::WireMessage;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuideProgress {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub old: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new: Option<u32>,
}

impl GuideProgress {
    pub fn valid(&self) -> bool {
        self.old.is_none_or(|index| valid_index(0, index))
            && self.new.is_none_or(|index| valid_index(1, index))
    }
}

fn valid_index(kind: u32, index: u32) -> bool {
    match kind {
        0 => (1..=29).contains(&index),
        1 => (1..=19).contains(&index),
        _ => false,
    }
}

pub fn project(payload: &[u8], guide: &GuideProgress) -> Option<Vec<u8>> {
    let mut wire = WireMessage::parse(payload)?;
    if let Some(index) = guide.old {
        wire.set_varint(17, u64::from(index));
    }
    if let Some(index) = guide.new {
        wire.set_varint(52, u64::from(index));
    }
    Some(wire.encode())
}
