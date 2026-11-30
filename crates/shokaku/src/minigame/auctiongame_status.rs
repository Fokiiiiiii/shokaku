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
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs23428,
) -> Option<Sc23429> {
    let active = ctx.player_state?.read(Some(commander.0), |doc| {
        request.arg == 1
            && doc
                .auction_game_social
                .as_ref()
                .is_some_and(|social| social.session_id.is_some() && !social.forfeited)
            && doc.auction_game.as_ref().is_some_and(|game| !game.settled)
    })?;
    Some(Sc23429 {
        state: if active { 2 } else { 3 },
    })
}

pub fn init(ctx: &Ctx<'_>, commander: Commander, _request: Cs23430) -> Option<Sc23431> {
    let now = ctx.clock.unix_seconds();
    let (economy, get_relief_num) = ctx.player_state?.read(Some(commander.0), |document| {
        let economy = document.auction_game_economy.clone().unwrap_or_default();
        let used = economy.relief_used(now, &document.region);
        (economy, used)
    })?;
    Some(Sc23431 {
        gold: economy.currency,
        buy_num: economy.buy_num,
        max_profit: economy.max_profit,
        acc_profit: economy.acc_profit,
        item_list: economy.collections.into_iter().collect(),
        acc_buy_price: economy.acc_buy_price,
        pre_buy_state: u32::from(economy.preorder_item.is_some()),
        pre_timestamp: economy.preorder_timestamp,
        match_time: 0,
        is_forbidden: 0,
        game_num: economy.game_num,
        inactive_num: 0,
        inactive_state: u32::from(economy.match_warning_shown),
        back_forbidden: 0,
        acc_item_price: economy.acc_item_price,
        get_relief_num,
    })
}
