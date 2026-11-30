use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::store::StoreError,
    proto::{
        Cs23420, Cs23422, Cs23424, Cs23426, PtgcBidKingItem, PtgcBidKingItemPos, Sc23421, Sc23423,
        Sc23425, Sc23427,
    },
};
use serde::{Deserialize, Serialize};

pub const RESULT_INVALID: u32 = 1;
pub const PREORDER_PRICE: u32 = 150_000;
pub const PREORDER_ENABLED: bool = true;
pub const CURRENCY_CEILING: u32 = 1_000_000_000;
pub const RELIEF_LIMIT: u32 = 500_000;
pub const RELIEF_DAILY_COUNT: u32 = 3;
pub const RELIEF_PAYMENT: u32 = 500_000;
pub const ORDERED_BOX_ITEM_ID: u32 = 1;
pub const ORDERED_BOX_ITEM_RARITY: u32 = 5;
pub const ORDERED_BOX_ITEM_PRICE: u32 = 2_685_114;
pub const ORDERED_BOX_LINE_COUNT: u32 = 10;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(from = "AuctionGameEconomySave")]
pub struct AuctionGameEconomyState {
    pub currency: u32,
    pub preorder_timestamp: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preorder_item: Option<PtgcBidKingItemState>,
    pub match_warning_shown: bool,
    pub relief_count: u32,
    pub relief_day: u32,
    pub results: AuctionGameResults,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct AuctionGameEconomySave {
    currency: u32,
    preorder_timestamp: u32,
    preorder_item: Option<PtgcBidKingItemState>,
    match_warning_shown: bool,
    relief_count: u32,
    relief_day: u32,
    results: Option<AuctionGameResults>,
    game_num: u32,
    buy_num: u32,
    max_profit: u32,
    acc_profit: i32,
    acc_buy_price: u32,
    acc_item_price: u32,
    collections: std::collections::BTreeSet<u32>,
}

impl From<AuctionGameEconomySave> for AuctionGameEconomyState {
    fn from(save: AuctionGameEconomySave) -> Self {
        Self {
            currency: save.currency,
            preorder_timestamp: save.preorder_timestamp,
            preorder_item: save.preorder_item,
            match_warning_shown: save.match_warning_shown,
            relief_count: save.relief_count,
            relief_day: save.relief_day,
            results: save.results.unwrap_or_else(|| AuctionGameResults {
                played: save.game_num,
                won: save.buy_num,
                max_profit: save.max_profit,
                total_profit: save.acc_profit,
                total_bid_price: save.acc_buy_price,
                total_item_price: save.acc_item_price,
                collection_ids: save.collections.into_iter().collect(),
            }),
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuctionGameResults {
    pub played: u32,
    pub won: u32,
    pub max_profit: u32,
    pub total_profit: i32,
    pub total_bid_price: u32,
    pub total_item_price: u32,
    pub collection_ids: Vec<u32>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PtgcBidKingItemState {
    pub uid: u32,
    pub id: u32,
    pub rarity: u32,
    pub x: u32,
    pub y: u32,
    pub price: u32,
}

impl AuctionGameEconomyState {
    pub fn relief_used(&self, now: u32, region: &str) -> u32 {
        if self.relief_day == relief_day(now, region) {
            self.relief_count
        } else {
            0
        }
    }

    pub fn valid(&self) -> bool {
        self.currency <= CURRENCY_CEILING
            && self.relief_count <= RELIEF_DAILY_COUNT
            && self.preorder_item.as_ref().is_none_or(|item| {
                item.uid > 0
                    && item.id > 0
                    && (1..=5).contains(&item.rarity)
                    && (1..=10).contains(&item.x)
                    && (1..=10).contains(&item.y)
                    && item.price > 0
            })
            && (self.preorder_item.is_some() == (self.preorder_timestamp != 0))
    }
}

fn relief_day(now: u32, region: &str) -> u32 {
    let offset = if region == "JP" { 9 * 3600 } else { 0 };
    ((u64::from(now) + offset) / 86_400) as u32
}

pub struct PreorderBox;
impl Packet for PreorderBox {
    const REQUEST: u16 = 23420;
    const RESPONSE: u16 = 23421;
    type Request = Cs23420;
    type Response = Sc23421;
}

pub struct OpenBox;
impl Packet for OpenBox {
    const REQUEST: u16 = 23422;
    const RESPONSE: u16 = 23423;
    type Request = Cs23422;
    type Response = Sc23423;
}

pub struct ShowMatchWarning;
impl Packet for ShowMatchWarning {
    const REQUEST: u16 = 23424;
    const RESPONSE: u16 = 23425;
    type Request = Cs23424;
    type Response = Sc23425;
}

pub struct GetRelief;
impl Packet for GetRelief {
    const REQUEST: u16 = 23426;
    const RESPONSE: u16 = 23427;
    type Request = Cs23426;
    type Response = Sc23427;
}

pub fn preorder_box(ctx: &Ctx<'_>, commander: Commander, request: Cs23420) -> Option<Sc23421> {
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.arg != 1 || !PREORDER_ENABLED {
            return Err(RESULT_INVALID);
        }
        let state = document
            .auction_game_economy
            .get_or_insert_with(Default::default);
        if state.preorder_item.is_some() || state.currency < PREORDER_PRICE {
            return Err(RESULT_INVALID);
        }
        let timestamp = (now / 86_400).saturating_add(1).saturating_mul(86_400);
        if timestamp <= now || timestamp == 0 {
            return Err(RESULT_INVALID);
        }
        state.currency -= PREORDER_PRICE;
        state.preorder_timestamp = timestamp;
        state.preorder_item = Some(PtgcBidKingItemState {
            uid: 1,
            id: ORDERED_BOX_ITEM_ID,
            rarity: ORDERED_BOX_ITEM_RARITY,
            x: 1,
            y: 1,
            price: ORDERED_BOX_ITEM_PRICE,
        });
        Ok(timestamp)
    })?;
    Some(Sc23421 {
        result: code(&result),
        timestamp: result.unwrap_or_default(),
    })
}

pub fn open_box(ctx: &Ctx<'_>, commander: Commander, request: Cs23422) -> Option<Sc23423> {
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.arg != 1 {
            return Err(RESULT_INVALID);
        }
        let state = document
            .auction_game_economy
            .get_or_insert_with(Default::default);
        let item = state.preorder_item.as_ref().ok_or(RESULT_INVALID)?;
        if now < state.preorder_timestamp {
            return Err(RESULT_INVALID);
        }
        let item = item.clone();
        state.currency = state
            .currency
            .saturating_add(item.price)
            .min(CURRENCY_CEILING);
        state.preorder_item = None;
        state.preorder_timestamp = 0;
        Ok(item)
    })?;
    let (item_list, line) = match &result {
        Ok(item) => (vec![as_proto(item)], ORDERED_BOX_LINE_COUNT),
        Err(_) => (Vec::new(), 0),
    };
    Some(Sc23423 {
        result: code(&result),
        item_list,
        line,
    })
}

pub fn show_match_warning(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs23424,
) -> Option<Sc23425> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.arg != 1 {
            return Err(RESULT_INVALID);
        }
        document
            .auction_game_economy
            .get_or_insert_with(Default::default)
            .match_warning_shown = true;
        Ok(())
    })?;
    Some(Sc23425 {
        result: code(&result),
    })
}

pub fn get_relief(ctx: &Ctx<'_>, commander: Commander, request: Cs23426) -> Option<Sc23427> {
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.arg != 1 {
            return Err(RESULT_INVALID);
        }
        let state = document
            .auction_game_economy
            .get_or_insert_with(Default::default);
        state.relief_count = state.relief_used(now, &document.region);
        state.relief_day = relief_day(now, &document.region);
        if state.currency >= RELIEF_LIMIT || state.relief_count >= RELIEF_DAILY_COUNT {
            return Err(RESULT_INVALID);
        }
        state.currency = state
            .currency
            .saturating_add(RELIEF_PAYMENT)
            .min(CURRENCY_CEILING);
        state.relief_count += 1;
        Ok(())
    })?;
    Some(Sc23427 {
        result: code(&result),
    })
}

fn as_proto(item: &PtgcBidKingItemState) -> PtgcBidKingItem {
    PtgcBidKingItem {
        uid: item.uid,
        id: item.id,
        rarity: item.rarity,
        pos: vec![PtgcBidKingItemPos {
            x: item.x,
            y: item.y,
        }],
        price: item.price,
    }
}

fn code<T>(result: &Result<T, StoreError<u32>>) -> u32 {
    match result {
        Ok(_) => 0,
        Err(StoreError::Rejected(value)) => *value,
        Err(StoreError::Persist(_)) => RESULT_INVALID,
    }
}
