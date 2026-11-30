use super::child_state::{INVALID, decode_child, store_result};
use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs27031, Cs27041, Cs27047, Sc27032, Sc27042, Sc27048},
};
use prost::Message;

const MIN_NAME_WIDTH: usize = 4;
const MAX_NAME_WIDTH: usize = 14;
pub struct SetCallName;
impl Packet for SetCallName {
    const REQUEST: u16 = 27031;
    const RESPONSE: u16 = 27032;
    type Request = Cs27031;
    type Response = Sc27032;
}
pub struct ChangeCharacter;
impl Packet for ChangeCharacter {
    const REQUEST: u16 = 27041;
    const RESPONSE: u16 = 27042;
    type Request = Cs27041;
    type Response = Sc27042;
}
pub struct Refresh;
impl Packet for Refresh {
    const REQUEST: u16 = 27047;
    const RESPONSE: u16 = 27048;
    type Request = Cs27047;
    type Response = Sc27048;
}
pub fn refresh(ctx: &Ctx<'_>, commander: Commander, request: Cs27047) -> Option<Sc27048> {
    if request.r#type != 1 {
        return Some(Sc27048 { result: INVALID });
    }
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        super::lifecycle::restart_run(document, false)
    })?;
    Some(Sc27048 {
        result: store_result(result),
    })
}
pub fn set_call_name(ctx: &Ctx<'_>, commander: Commander, request: Cs27031) -> Option<Sc27032> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let mut child = decode_child(document.educate.as_deref())?;
        let width: usize = request
            .name
            .chars()
            .map(|c| if c.is_ascii() { 1 } else { 2 })
            .sum();
        if !(MIN_NAME_WIDTH..=MAX_NAME_WIDTH).contains(&width)
            || request.name.chars().any(char::is_control)
        {
            return Err(INVALID);
        }
        child.user_name = request.name;
        document.educate = Some(child.encode_to_vec());
        Ok(())
    })?;
    Some(Sc27032 {
        result: store_result(result),
    })
}
pub fn change_character(ctx: &Ctx<'_>, commander: Commander, request: Cs27041) -> Option<Sc27042> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        document.educate_character = Some(request.ending_id);
        Ok(())
    })?;
    Some(Sc27042 {
        result: store_result(result),
    })
}
