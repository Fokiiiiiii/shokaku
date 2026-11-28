use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs11016, Sc11008},
    wire::WireMessage,
};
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

pub struct GuideIndex;

impl Packet for GuideIndex {
    const REQUEST: u16 = 11016;
    const RESPONSE: u16 = 0;
    type Request = Cs11016;
    type Response = Sc11008;
}

fn valid_index(kind: u32, index: u32) -> bool {
    match kind {
        0 => (1..=29).contains(&index),
        1 => (1..=19).contains(&index),
        _ => false,
    }
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Option<Cs11016>) {
    let (Some(state), Some(request)) = (ctx.player_state, request) else {
        return;
    };
    if !valid_index(request.r#type, request.guide_index) {
        return;
    }
    let _ = state.write(Some(commander.0), |doc| {
        let guide = doc
            .guide_progress
            .get_or_insert_with(GuideProgress::default);
        if request.r#type == 0 {
            guide.old = Some(request.guide_index);
        } else {
            guide.new = Some(request.guide_index);
        }
        Ok::<_, ()>(())
    });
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
