use shokaku_core::proto::{Cs40005, Sc40006};

pub struct Quit;

impl crate::packet::Packet for Quit {
    const REQUEST: u16 = 40005;
    const RESPONSE: u16 = 40006;
    type Request = Cs40005;
    type Response = Sc40006;
}

pub fn route(
    _ctx: &crate::network::router::Ctx<'_>,
    _commander: crate::network::router::Commander,
    _request: Cs40005,
) -> Option<Sc40006> {
    Some(Sc40006 { result: 0 })
}
