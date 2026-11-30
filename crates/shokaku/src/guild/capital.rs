use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::Membership,
    proto::{Cs62024, Sc62025},
};

const INVALID: u32 = 1;
const INITIAL_CAPITAL: u32 = 20_000;
pub struct GuildCapital;
impl Packet for GuildCapital {
    const REQUEST: u16 = 62024;
    const RESPONSE: u16 = 62025;
    type Request = Cs62024;
    type Response = Sc62025;
}
pub fn capital(ctx: &Ctx<'_>, commander: Commander, req: Cs62024) -> Option<Sc62025> {
    let state = ctx.player_state?;
    if req.r#type != 0 {
        return Some(Sc62025 {
            result: INVALID,
            capital: 0,
        });
    }
    let result = state.write(Some(commander.0), |doc| {
        if !matches!(doc.guild_membership, Membership::Joined) {
            return Err(());
        }
        let logistics = doc
            .guild_logistics
            .get_or_insert_with(crate::guild::logistics::GuildLogisticsState::default);
        if !logistics.capital_initialized {
            logistics.capital = INITIAL_CAPITAL;
            logistics.capital_initialized = true;
        }
        Ok(logistics.capital)
    })?;
    match result {
        Ok(capital) => Some(Sc62025 { result: 0, capital }),
        Err(_) => Some(Sc62025 {
            result: INVALID,
            capital: 0,
        }),
    }
}
