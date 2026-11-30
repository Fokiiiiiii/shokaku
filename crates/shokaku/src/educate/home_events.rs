use super::child_state::{INVALID, decode_child, store_result};
use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs27014, Cs27016, Sc27015, Sc27017},
};
use prost::Message;

pub struct GetEvents;
impl Packet for GetEvents {
    const REQUEST: u16 = 27014;
    const RESPONSE: u16 = 27015;
    type Request = Cs27014;
    type Response = Sc27015;
}

pub struct TriggerEvent;
impl Packet for TriggerEvent {
    const REQUEST: u16 = 27016;
    const RESPONSE: u16 = 27017;
    type Request = Cs27016;
    type Response = Sc27017;
}
pub fn get_events(ctx: &Ctx<'_>, commander: Commander, request: Cs27014) -> Option<Sc27015> {
    let mut response = Sc27015 {
        result: INVALID,
        events: Vec::new(),
    };
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.r#type != 0 {
            return Err(INVALID);
        }
        let child = decode_child(document.educate.as_deref())?;
        response.events = child.home_events;
        Ok(())
    })?;
    response.result = store_result(result);
    if response.result != 0 {
        response.events.clear();
    }
    Some(response)
}

pub fn trigger_event(ctx: &Ctx<'_>, commander: Commander, request: Cs27016) -> Option<Sc27017> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let mut child = decode_child(document.educate.as_deref())?;
        let Some(index) = child
            .home_events
            .iter()
            .position(|id| *id == request.eventid)
        else {
            return Err(INVALID);
        };
        child.home_events.remove(index);
        document.educate = Some(child.encode_to_vec());
        Ok(())
    })?;
    Some(Sc27017 {
        result: store_result(result),
        drops: Vec::new(),
    })
}
