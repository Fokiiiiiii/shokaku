use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs23428, Cs23430, Sc23429, Sc23431},
};

pub struct MatchingReconnect;
impl Packet for MatchingReconnect {
    const REQUEST: u16 = 23428;
    const RESPONSE: u16 = 23429;
    type Request = Cs23428;
    type Response = Sc23429;
}

pub struct Init;
impl Packet for Init {
    const REQUEST: u16 = 23430;
    const RESPONSE: u16 = 23431;
    type Request = Cs23430;
    type Response = Sc23431;
}

pub fn matching_reconnect(
    _ctx: &Ctx<'_>,
    _commander: Commander,
    _request: Cs23428,
) -> Option<Sc23429> {
    Some(Sc23429 { state: 0 })
}

pub fn init(ctx: &Ctx<'_>, commander: Commander, _request: Cs23430) -> Option<Sc23431> {
    let economy = ctx.player_state?.read(Some(commander.0), |document| {
        document.auction_game_economy.clone().unwrap_or_default()
    })?;
    Some(Sc23431 {
        gold: economy.currency,
        buy_num: 0,
        max_profit: 0,
        acc_profit: 0,
        item_list: Vec::new(),
        acc_buy_price: 0,
        pre_buy_state: u32::from(economy.preorder_item.is_some()),
        pre_timestamp: economy.preorder_timestamp,
        match_time: 0,
        is_forbidden: 0,
        game_num: 0,
        inactive_num: 0,
        inactive_state: u32::from(economy.match_warning_shown),
        back_forbidden: 0,
        acc_item_price: 0,
        get_relief_num: economy.relief_used(ctx.clock.unix_seconds()),
    })
}
