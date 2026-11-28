use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
};
use prost::Message;
use serde::{Deserialize, Serialize};

pub const MAX_MARKS: usize = 64;
const DATABASE_ERROR: u32 = 11;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheaterMark {
    pub reason: u32,
    pub marked_at: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct Request {
    #[prost(uint32, required, tag = "1")]
    pub kind: u32,
}

impl crate::packet::Required for Request {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, Message)]
pub struct Response {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

pub struct Mark;

impl Packet for Mark {
    const REQUEST: u16 = 10994;
    const RESPONSE: u16 = 10995;
    type Request = Request;
    type Response = Response;
}

fn valid_reason(reason: u32) -> bool {
    reason <= 10 || matches!(reason, 99 | 100)
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Request) -> Option<Response> {
    if !valid_reason(request.kind) {
        return Some(Response { result: 1 });
    }
    let Some(state) = ctx.player_state else {
        return Some(Response {
            result: DATABASE_ERROR,
        });
    };
    let result = state.write(Some(commander.0), |document| {
        let marks = &mut document.cheater_marks;
        if marks.len() == MAX_MARKS {
            marks.remove(0);
        }
        marks.push(CheaterMark {
            reason: request.kind,
            marked_at: ctx.clock.unix_seconds(),
        });
        Ok::<(), ()>(())
    });
    Some(Response {
        result: match result {
            Some(Ok(())) => 0,
            Some(Err(crate::player::store::StoreError::Rejected(()))) => 1,
            Some(Err(crate::player::store::StoreError::Persist(_))) | None => DATABASE_ERROR,
        },
    })
}
