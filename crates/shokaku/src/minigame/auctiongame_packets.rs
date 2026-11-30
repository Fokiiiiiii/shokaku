use crate::{
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    proto::*,
};
use serde::{Deserialize, Serialize};

pub const RESULT_INVALID: u32 = 1;
pub const EVENT_IDS: &[u32] = &[
    101, 102, 103, 104, 105, 106, 107, 108, 109, 201, 301, 302, 303, 304, 401, 402, 501, 502, 601,
    602, 603, 604, 701, 901, 1001, 1101, 1201, 1701, 1702, 1703, 1704, 1705, 1801, 1802, 1803,
    1804, 1805, 1806, 1807, 1808, 1809, 1901, 1902, 1903, 1904, 1905, 99901,
];
pub const MAX_ROUNDS: usize = 5;

pub struct SelectEvent;
impl Packet for SelectEvent {
    const REQUEST: u16 = 23402;
    const RESPONSE: u16 = 23403;
    type Request = Cs23402;
    type Response = Sc23403;
}

pub struct Bid;
impl Packet for Bid {
    const REQUEST: u16 = 23405;
    const RESPONSE: u16 = 23406;
    type Request = Cs23405;
    type Response = Sc23406;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuctionGameState {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub selected_events: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bids: Vec<u32>,
    #[serde(default)]
    pub round: u32,
    #[serde(default)]
    pub settled: bool,
    #[serde(default)]
    pub next_round_at: u32,
}

impl AuctionGameState {
    pub fn valid(&self) -> bool {
        self.selected_events.len() <= MAX_ROUNDS
            && self.selected_events.iter().all(|id| EVENT_IDS.contains(id))
            && self.bids.len() <= MAX_ROUNDS
            && self.round <= MAX_ROUNDS as u32
    }
}

const LOCAL_EVENTS: [u32; 3] = [201, 401, 501];
pub(super) const BOT_ID: u32 = u32::MAX;
const COLLECTION_ID: u32 = 8;
const COLLECTION_VALUE: u32 = 195_426;

fn effect(id: u32) -> PtgcBidKingEventEffect {
    PtgcBidKingEventEffect {
        event_id: id,
        int_value: 0,
        item_list: Vec::new(),
    }
}

pub(super) fn round_push(round: u32, now: u32) -> Sc23401 {
    Sc23401 {
        start_time: (round == 1).then_some(now),
        round,
        public_event_effect: effect(0),
        event_list: LOCAL_EVENTS.to_vec(),
        timestamp: now.saturating_add(45),
    }
}

pub fn select_event(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs23402,
) -> Option<Reply<Sc23403>> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.auction_game.get_or_insert_with(Default::default);
        if !EVENT_IDS.contains(&request.event_id)
            || state.settled
            || ctx.clock.unix_seconds() < state.next_round_at
            || (state.round != 0
                && (!LOCAL_EVENTS.contains(&request.event_id)
                    || state.selected_events.len() != state.bids.len()))
        {
            return Err(());
        }
        if state.selected_events.len() == MAX_ROUNDS {
            state.selected_events.remove(0);
        }
        state.selected_events.push(request.event_id);
        Ok(state.round != 0)
    })?;
    let Ok(matched) = result else {
        return Some(
            Sc23403 {
                result: RESULT_INVALID,
                public_event_effect: effect(0),
            }
            .into(),
        );
    };
    let mut reply = Reply::from(Sc23403 {
        result: 0,
        public_event_effect: effect(request.event_id),
    });
    if matched {
        reply = reply.with_push(
            23404,
            &Sc23404 {
                timestamp: ctx.clock.unix_seconds().saturating_add(45),
                player_events: vec![
                    PtgcBidKingPlayerEvent {
                        user_id: commander.0,
                        event_id: request.event_id,
                    },
                    PtgcBidKingPlayerEvent {
                        user_id: BOT_ID,
                        event_id: 201,
                    },
                ],
                event_effect: None,
            },
        );
    }
    Some(reply)
}

pub fn bid(ctx: &Ctx<'_>, commander: Commander, request: Cs23405) -> Option<Reply<Sc23406>> {
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.auction_game.get_or_insert_with(Default::default);
        let round = state.round;
        if state.settled
            || now < state.next_round_at
            || (round != 0
                && (state.selected_events.len() != state.bids.len() + 1
                    || doc
                        .auction_game_social
                        .as_ref()
                        .is_some_and(|social| social.forfeited)))
        {
            return Err(());
        }
        let bot_price = if round == 0 { 0 } else { round * 50 };
        let mut settlement = None;
        if round != 0 {
            let economy = doc
                .auction_game_economy
                .get_or_insert_with(Default::default);
            if request.price > economy.currency {
                return Err(());
            }
            if round == MAX_ROUNDS as u32 {
                state.settled = true;
                let won = request.price >= bot_price;
                let gold = if won {
                    (economy.currency - request.price)
                        .saturating_add(COLLECTION_VALUE)
                        .min(super::auctiongame_economy::CURRENCY_CEILING)
                } else {
                    economy.currency
                };
                let change_gold = gold as i32 - economy.currency as i32;
                economy.currency = gold;
                economy.game_num = economy.game_num.saturating_add(1);
                if won {
                    let profit = COLLECTION_VALUE as i32 - request.price as i32;
                    economy.buy_num = economy.buy_num.saturating_add(1);
                    economy.max_profit = economy.max_profit.max(profit.max(0) as u32);
                    economy.acc_profit = economy.acc_profit.saturating_add(profit);
                    economy.acc_buy_price = economy.acc_buy_price.saturating_add(request.price);
                    economy.acc_item_price =
                        economy.acc_item_price.saturating_add(COLLECTION_VALUE);
                    economy.collections.insert(COLLECTION_ID);
                }
                settlement = Some(Sc23408 {
                    bid_user_id: if won { commander.0 } else { BOT_ID },
                    bid_price: request.price.max(bot_price),
                    item_list: vec![PtgcBidKingItem {
                        uid: 1,
                        id: COLLECTION_ID,
                        rarity: 5,
                        price: COLLECTION_VALUE,
                        pos: vec![PtgcBidKingItemPos { x: 1, y: 1 }],
                    }],
                    change_gold,
                });
            }
        }
        if state.bids.len() == MAX_ROUNDS {
            state.bids.remove(0);
        }
        state.bids.push(request.price);
        if round != 0 && settlement.is_none() {
            state.round += 1;
            state.next_round_at = now.saturating_add(3);
        }
        Ok((round, bot_price, settlement))
    })?;
    let Ok((round, bot_price, settlement)) = result else {
        return Some(
            Sc23406 {
                result: RESULT_INVALID,
            }
            .into(),
        );
    };
    let mut reply = Reply::from(Sc23406 { result: 0 });
    if round > 0 {
        reply = reply.with_push(
            23407,
            &Sc23407 {
                timestamp: now.saturating_add(3),
                bid_list: vec![
                    PtgcBidKingPlayerBid {
                        user_id: commander.0,
                        price: request.price,
                        state: 0,
                    },
                    PtgcBidKingPlayerBid {
                        user_id: BOT_ID,
                        price: bot_price,
                        state: 0,
                    },
                ],
            },
        );
        reply = if let Some(settlement) = settlement {
            reply.with_push(23408, &settlement)
        } else {
            reply.with_push(23401, &round_push(round + 1, now.saturating_add(3)))
        };
    }
    Some(reply)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auction_state_accepts_catalog_events_and_bounds_history() {
        let state = AuctionGameState {
            selected_events: vec![201, 401, 501],
            bids: vec![1000, 2500],
            ..Default::default()
        };
        assert!(state.valid());
        let invalid = AuctionGameState {
            selected_events: vec![23402],
            ..Default::default()
        };
        assert!(!invalid.valid());
    }
}
