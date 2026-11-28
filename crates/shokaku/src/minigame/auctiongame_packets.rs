use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::store::StoreError,
    proto::{Cs23402, Cs23405, PtgcBidKingEventEffect, Sc23403, Sc23406},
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
}

impl AuctionGameState {
    pub fn valid(&self) -> bool {
        self.selected_events.len() <= MAX_ROUNDS
            && self.selected_events.iter().all(|id| EVENT_IDS.contains(id))
            && self.bids.len() <= MAX_ROUNDS
    }
}

pub fn select_event(ctx: &Ctx<'_>, commander: Commander, request: Cs23402) -> Option<Sc23403> {
    if !EVENT_IDS.contains(&request.event_id) {
        return Some(Sc23403 {
            result: RESULT_INVALID,
            public_event_effect: PtgcBidKingEventEffect {
                event_id: 0,
                int_value: 0,
                item_list: Vec::new(),
            },
        });
    }
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let state = document
            .auction_game
            .get_or_insert_with(AuctionGameState::default);
        if state.selected_events.len() == MAX_ROUNDS {
            state.selected_events.remove(0);
        }
        state.selected_events.push(request.event_id);
        Ok(())
    })?;
    let result = match result {
        Ok(()) => 0,
        Err(StoreError::Rejected(code)) => code,
        Err(StoreError::Persist(_)) => RESULT_INVALID,
    };
    Some(Sc23403 {
        result,
        public_event_effect: PtgcBidKingEventEffect {
            event_id: if result == 0 { request.event_id } else { 0 },
            int_value: 0,
            item_list: Vec::new(),
        },
    })
}

pub fn bid(ctx: &Ctx<'_>, commander: Commander, request: Cs23405) -> Option<Sc23406> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let state = document
            .auction_game
            .get_or_insert_with(AuctionGameState::default);
        if state.bids.len() == MAX_ROUNDS {
            state.bids.remove(0);
        }
        state.bids.push(request.price);
        Ok(())
    })?;
    Some(Sc23406 {
        result: match result {
            Ok(()) => 0,
            Err(StoreError::Rejected(code)) => code,
            Err(StoreError::Persist(_)) => RESULT_INVALID,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auction_state_accepts_catalog_events_and_bounds_history() {
        let state = AuctionGameState {
            selected_events: vec![201, 401, 501],
            bids: vec![1000, 2500],
        };
        assert!(state.valid());
        let invalid = AuctionGameState {
            selected_events: vec![23402],
            bids: Vec::new(),
        };
        assert!(!invalid.valid());
    }
}
