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
    let results = economy.results;
    Some(Sc23431 {
        gold: economy.currency,
        buy_num: results.won,
        max_profit: results.max_profit,
        acc_profit: results.total_profit,
        item_list: results.collection_ids,
        acc_buy_price: results.total_bid_price,
        pre_buy_state: u32::from(economy.preorder_item.is_some()),
        pre_timestamp: economy.preorder_timestamp,
        match_time: 0,
        is_forbidden: 0,
        game_num: results.played,
        inactive_num: 0,
        inactive_state: u32::from(economy.match_warning_shown),
        back_forbidden: 0,
        acc_item_price: results.total_item_price,
        get_relief_num,
    })
}
