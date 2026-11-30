use super::child_state::decode_child;
use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs27010, Sc27011},
};

pub struct GetEndings;
impl Packet for GetEndings {
    const REQUEST: u16 = 27010;
    const RESPONSE: u16 = 27011;
    type Request = Cs27010;
    type Response = Sc27011;
}
pub fn get_endings(ctx: &Ctx<'_>, commander: Commander, request: Cs27010) -> Option<Sc27011> {
    if request.r#type != 0 {
        return Some(Sc27011 {
            endings: Vec::new(),
            qualifieds: Vec::new(),
        });
    }
    ctx.player_state?.read(Some(commander.0), |document| {
        let mut collection = document.educate_endings.clone().unwrap_or_default();
        if document.educate.is_some() {
            let child = decode_child(document.educate.as_deref()).ok()?;
            collection.unlocked.extend(child.realized_wish);
        }
        Some(Sc27011 {
            endings: collection.completed.into_iter().collect(),
            qualifieds: collection.unlocked.into_iter().collect(),
        })
    })?
}
