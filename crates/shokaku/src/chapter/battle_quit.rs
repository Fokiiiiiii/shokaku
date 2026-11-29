use shokaku_core::proto::{Cs40005, Sc40006};

pub struct Quit;

impl crate::packet::Packet for Quit {
    const REQUEST: u16 = 40005;
    const RESPONSE: u16 = 40006;
    type Request = Cs40005;
    type Response = Sc40006;
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs40005,
) -> Option<Sc40006> {
    if request.system == super::cooperative::SYSTEM {
        let cleared = ctx.player_state?.write(Some(commander.0), |doc| {
            if let Some(state) = &mut doc.battle_packets {
                state.cooperative_started = None;
            }
            Ok::<_, ()>(())
        })?;
        return Some(Sc40006 {
            result: u32::from(cleared.is_err()),
        });
    }
    Some(Sc40006 { result: 0 })
}
