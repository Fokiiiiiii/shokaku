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
pub const ROUND_RESULT_SECONDS: u32 = 3;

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
const LOT: [(u32, u32, u32); 4] = [
    (8, 5, 195_426),
    (106, 1, 9_053),
    (108, 1, 3_844),
    (109, 1, 1_814),
];

fn lot_items() -> Vec<PtgcBidKingItem> {
    LOT.iter()
        .enumerate()
        .map(|(index, &(id, rarity, price))| PtgcBidKingItem {
            uid: index as u32 + 1,
            id,
            rarity,
            price,
            pos: vec![PtgcBidKingItemPos {
                x: index as u32 + 1,
                y: 1,
            }],
        })
        .collect()
}

fn effect(id: u32) -> PtgcBidKingEventEffect {
    let count = match id {
        201 => 4,
        401 => 2,
        501 => 1,
        _ => 0,
    };
    let mut item_list = if count > 0 { lot_items() } else { Vec::new() };
    for i in 0..count {
        let mut random = [0; 4];
        let _ = getrandom::fill(&mut random);
        let offset = u32::from_le_bytes(random) as usize % (item_list.len() - i);
        item_list.swap(i, i + offset);
    }
    item_list.truncate(count);
    for item in &mut item_list {
        if id != 501 {
            item.id = 0;
            item.price = 0;
        }
        if id == 201 {
            item.rarity = 0;
        }
    }
    PtgcBidKingEventEffect {
        event_id: id,
        int_value: 0,
        item_list,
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
    let effect = effect(request.event_id);
    let mut reply = Reply::from(Sc23403 {
        result: 0,
        public_event_effect: effect.clone(),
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
                event_effect: Some(effect),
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
                let item_list = lot_items();
                let item_value = item_list.iter().map(|item| item.price).sum::<u32>();
                let gold = if won {
                    (economy.currency - request.price)
                        .saturating_add(item_value)
                        .min(super::auctiongame_economy::CURRENCY_CEILING)
                } else {
                    economy.currency
                };
                let change_gold = gold as i32 - economy.currency as i32;
                economy.currency = gold;
                let results = &mut economy.results;
                results.played = results.played.saturating_add(1);
                if won {
                    let profit = item_value as i32 - request.price as i32;
                    results.won = results.won.saturating_add(1);
                    results.max_profit = results.max_profit.max(profit.max(0) as u32);
                    results.total_profit = results.total_profit.saturating_add(profit);
                    results.total_bid_price = results.total_bid_price.saturating_add(request.price);
                    results.total_item_price = results.total_item_price.saturating_add(item_value);
                    for item in &item_list {
                        if !results.collection_ids.contains(&item.id) {
                            results.collection_ids.push(item.id);
                        }
                    }
                }
                settlement = Some(Sc23408 {
                    bid_user_id: if won { commander.0 } else { BOT_ID },
                    bid_price: request.price.max(bot_price),
                    item_list,
                    change_gold,
                });
            }
        }
        if state.bids.len() == MAX_ROUNDS {
            state.bids.remove(0);
        }
        state.bids.push(request.price);
        if round != 0 {
            state.next_round_at = now.saturating_add(ROUND_RESULT_SECONDS);
            if settlement.is_none() {
                state.round += 1;
            }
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
        let next_at = now.saturating_add(ROUND_RESULT_SECONDS);
        let winner = settlement.as_ref().map(|settlement| settlement.bid_user_id);
        reply = reply.with_push(
            23407,
            &Sc23407 {
                timestamp: next_at,
                bid_list: vec![
                    PtgcBidKingPlayerBid {
                        user_id: commander.0,
                        price: request.price,
                        state: u32::from(winner == Some(commander.0)),
                    },
                    PtgcBidKingPlayerBid {
                        user_id: BOT_ID,
                        price: bot_price,
                        state: u32::from(winner == Some(BOT_ID)),
                    },
                ],
            },
        );
        reply = if let Some(settlement) = settlement {
            reply.with_push(23408, &settlement)
        } else {
            reply.with_push(23401, &round_push(round + 1, next_at))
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
