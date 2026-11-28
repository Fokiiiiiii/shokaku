use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::Sc11003,
    wire::WireMessage,
};
use prost::Message;
use serde::{Deserialize, Serialize};

const INVALID_OPERATION: u32 = 1;
const DATABASE_ERROR: u32 = 11;
const ICON_FRAME: u32 = 2;
const CHAT_FRAME: u32 = 3;
const COMBAT_UI: u32 = 4;
const FREE_COMBAT_UI: &[u32] = &[0, 101];

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttireState {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_frame: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_frame: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battle_ui: Option<u32>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub earned_icon_frames: std::collections::BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub earned_chat_frames: std::collections::BTreeSet<u32>,
}

impl AttireState {
    pub fn valid(&self) -> bool {
        [self.icon_frame, self.chat_frame, self.battle_ui]
            .into_iter()
            .flatten()
            .all(|id| id <= 100_000_000)
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct Request {
    #[prost(uint32, required, tag = "1")]
    pub attire_type: u32,
    #[prost(uint32, required, tag = "2")]
    pub id: u32,
}

impl crate::packet::Required for Request {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, Message)]
pub struct Response {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

pub struct Apply;

impl Packet for Apply {
    const REQUEST: u16 = 11005;
    const RESPONSE: u16 = 11006;
    type Request = Request;
    type Response = Response;
}

fn owns(snapshot: &crate::login::snapshot::Snapshot, request: &Request, now: u32) -> bool {
    if request.id == 0 {
        return true;
    }
    let Some(payload) = snapshot.payload(11003) else {
        return false;
    };
    let Some(player) = Sc11003::decode(payload).ok() else {
        return false;
    };
    match request.attire_type {
        ICON_FRAME => player
            .icon_frame_list
            .iter()
            .any(|frame| frame.id == request.id && (frame.time == 0 || frame.time > now)),
        CHAT_FRAME => player
            .chat_frame_list
            .iter()
            .any(|frame| frame.id == request.id && (frame.time == 0 || frame.time > now)),
        COMBAT_UI => {
            FREE_COMBAT_UI.contains(&request.id) || player.battle_ui_list.contains(&request.id)
        }
        _ => false,
    }
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Request) -> Option<Response> {
    let Some(snapshot) = ctx.snapshot else {
        return Some(Response {
            result: DATABASE_ERROR,
        });
    };
    let Some(state) = ctx.player_state else {
        return Some(Response {
            result: DATABASE_ERROR,
        });
    };
    let update = state.write(Some(commander.0), |document| {
        let purchased =
            document
                .charge_state
                .as_ref()
                .is_some_and(|charge| match request.attire_type {
                    ICON_FRAME => charge.icon_frames.contains(&request.id),
                    COMBAT_UI => charge.combat_ui.contains(&request.id),
                    _ => false,
                });
        let earned = document
            .attire
            .as_ref()
            .is_some_and(|attire| match request.attire_type {
                ICON_FRAME => attire.earned_icon_frames.contains(&request.id),
                CHAT_FRAME => attire.earned_chat_frames.contains(&request.id),
                _ => false,
            });
        if !purchased && !earned && !owns(snapshot, &request, ctx.clock.unix_seconds()) {
            return Err(());
        }
        let attire = document.attire.get_or_insert_with(AttireState::default);
        match request.attire_type {
            ICON_FRAME => attire.icon_frame = Some(request.id),
            CHAT_FRAME => attire.chat_frame = Some(request.id),
            COMBAT_UI => attire.battle_ui = Some(request.id),
            _ => return Err(()),
        }
        Ok(())
    });
    Some(Response {
        result: match update {
            Some(Ok(())) => 0,
            Some(Err(crate::player::store::StoreError::Rejected(()))) => INVALID_OPERATION,
            Some(Err(crate::player::store::StoreError::Persist(_))) | None => DATABASE_ERROR,
        },
    })
}

pub fn project(payload: &[u8], state: &AttireState) -> Option<Vec<u8>> {
    let mut wire = WireMessage::parse(payload)?;
    let mut player = Sc11003::decode(payload).ok()?;
    for (tag, earned, owned) in [
        (32, &state.earned_icon_frames, &player.icon_frame_list),
        (33, &state.earned_chat_frames, &player.chat_frame_list),
    ] {
        for &id in earned {
            if !owned.iter().any(|frame| frame.id == id && frame.time == 0) {
                wire.fields.push(crate::wire::WireField {
                    tag,
                    value: crate::wire::WireValue::LengthDelimited(
                        crate::proto::Idtimeinfo { id, time: 0 }.encode_to_vec(),
                    ),
                });
            }
        }
    }
    let display = player.display.get_or_insert_with(Default::default);
    if let Some(id) = state.icon_frame {
        display.icon_frame = id;
    }
    if let Some(id) = state.chat_frame {
        display.chat_frame = id;
    }
    if let Some(id) = state.battle_ui {
        player.battle_ui = id;
    }
    wire.set_length_delimited(34, display.encode_to_vec());
    if let Some(id) = state.battle_ui {
        wire.set_varint(50, u64::from(id));
    }
    Some(wire.encode())
}
