use crate::{
    network::router::{Commander, Ctx},
    packet::{Packet, Required},
    player::gamedata::ArenaShopConfig,
};

const COMMON_DISPLAY_COUNT: usize = 5;
const DAY_SECONDS: u32 = 86_400;
pub(crate) const REFRESH_SEED_STEP: u32 = 0x27d4_eb2d;

#[derive(Clone, PartialEq, prost::Message)]
pub struct MilitaryShopRequest {
    #[prost(uint32, optional, tag = "1")]
    pub r#type: Option<u32>,
}

impl Required for MilitaryShopRequest {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ArenaShopEntry {
    #[prost(uint32, optional, tag = "1")]
    pub shop_id: Option<u32>,
    #[prost(uint32, optional, tag = "2")]
    pub count: Option<u32>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct MilitaryShopResponse {
    #[prost(uint32, optional, tag = "1")]
    pub flash_count: Option<u32>,
    #[prost(message, repeated, tag = "2")]
    pub arena_shop_list: Vec<ArenaShopEntry>,
    #[prost(uint32, optional, tag = "3")]
    pub next_flash_time: Option<u32>,
}

pub struct MilitaryShop;
impl Packet for MilitaryShop {
    const REQUEST: u16 = 18100;
    const RESPONSE: u16 = 18101;
    type Request = MilitaryShopRequest;
    type Response = MilitaryShopResponse;
}

fn weighted_pick(pool: &[[u32; 2]], draw: &mut impl FnMut(u32) -> u32) -> Option<usize> {
    let total = pool.iter().try_fold(0u32, |sum, row| {
        if row[0] == 0 {
            None
        } else {
            sum.checked_add(row[1])
        }
    })?;
    if total == 0 {
        return None;
    }
    let target = draw(total).min(total - 1);
    let mut cursor = 0;
    pool.iter().position(|row| {
        cursor += row[1];
        cursor > target
    })
}

pub(crate) fn stock(
    config: &ArenaShopConfig,
    mut draw: impl FnMut(u32) -> u32,
) -> Option<Vec<u32>> {
    let mut common = config.commodity_list_common.clone();
    let mut ids = Vec::new();
    for _ in 0..COMMON_DISPLAY_COUNT {
        let index = weighted_pick(&common, &mut draw)?;
        ids.push(common.remove(index)[0]);
    }
    for pool in [
        &config.commodity_list_1,
        &config.commodity_list_2,
        &config.commodity_list_3,
        &config.commodity_list_4,
        &config.commodity_list_5,
    ] {
        let index = weighted_pick(pool, &mut draw)?;
        ids.push(pool[index][0]);
    }
    Some(ids)
}

pub(super) fn next_reset(now: u32, anchor: u32) -> u32 {
    if now < anchor {
        return anchor;
    }
    ((now - anchor) / DAY_SECONDS + 1)
        .saturating_mul(DAY_SECONDS)
        .saturating_add(anchor)
}

pub(crate) fn daily_seed(commander: u32, now: u32, anchor: u32) -> u32 {
    let day = now.saturating_sub(anchor) / DAY_SECONDS;
    commander
        .wrapping_mul(0x9e37_79b9)
        .rotate_left(13)
        .wrapping_add(day.wrapping_mul(0x85eb_ca6b))
}

fn refresh_seed(commander: u32, now: u32, anchor: u32, refreshes: u32) -> u32 {
    daily_seed(commander, now, anchor).wrapping_add(refreshes.wrapping_mul(REFRESH_SEED_STEP))
}

fn response(
    req: MilitaryShopRequest,
    commander: Commander,
    now: u32,
    anchor: u32,
    refreshes: u32,
    config: &ArenaShopConfig,
) -> Option<MilitaryShopResponse> {
    if req.r#type != Some(0) || config.id != 1 {
        return None;
    }
    let mut state = refresh_seed(commander.0, now, anchor, refreshes).max(1);
    let goods = stock(config, |upper| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state % upper
    })?;
    Some(MilitaryShopResponse {
        flash_count: Some(refreshes),
        arena_shop_list: goods
            .into_iter()
            .map(|id| ArenaShopEntry {
                shop_id: Some(id),
                count: Some(0),
            })
            .collect(),
        next_flash_time: Some(next_reset(now, anchor)),
    })
}

pub fn route(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: MilitaryShopRequest,
) -> Option<MilitaryShopResponse> {
    if req.r#type != Some(0) {
        return None;
    }
    ctx.player_state?.read(Some(commander.0), |doc| {
        stock_for_player(ctx, doc, commander)
    })?
}

pub(crate) fn stock_for_player(
    ctx: &Ctx<'_>,
    doc: &crate::player::document::PlayerDocument,
    commander: Commander,
) -> Option<MilitaryShopResponse> {
    let now = ctx.clock.unix_seconds();
    let anchor = reset_anchor(ctx);
    let reset_at = next_reset(now, anchor);
    let refreshes = refresh_count(doc, reset_at);
    let mut result = response(
        MilitaryShopRequest { r#type: Some(0) },
        commander,
        now,
        anchor,
        refreshes,
        ctx.gamedata?.arena_shop(1)?,
    )?;
    if let Some(shop) = &doc.normal_shop {
        let period = purchase_period(doc, now, reset_at);
        for entry in &mut result.arena_shop_list {
            if let Some(id) = entry.shop_id {
                entry.count = Some(super::normal::count(&shop.purchases, id, period));
            }
        }
    }
    Some(result)
}

pub(super) fn reset_anchor(ctx: &Ctx<'_>) -> u32 {
    ctx.snapshot
        .and_then(|snapshot| snapshot.frame(11002).or_else(|| snapshot.frame(11000)))
        .and_then(|frame| crate::wire::WireMessage::parse(&frame.payload))
        .and_then(|wire| wire.last_varint(2))
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(0)
}

pub(super) fn refresh_count(doc: &crate::player::document::PlayerDocument, reset_at: u32) -> u32 {
    doc.arena_shop
        .as_ref()
        .filter(|state| state.reset_at == reset_at)
        .map_or(0, |state| state.refreshes)
}

fn purchase_period(doc: &crate::player::document::PlayerDocument, now: u32, reset_at: u32) -> i64 {
    let refreshes = refresh_count(doc, reset_at);
    if refreshes == 0 {
        super::normal::period(1, &doc.region, now)
    } else {
        -((i64::from(reset_at) << 16) + i64::from(refreshes))
    }
}

pub(super) fn current_purchase_period(
    ctx: &Ctx<'_>,
    doc: &crate::player::document::PlayerDocument,
) -> i64 {
    let now = ctx.clock.unix_seconds();
    purchase_period(doc, now, next_reset(now, reset_anchor(ctx)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> ArenaShopConfig {
        ArenaShopConfig {
            id: 1,
            commodity_list_common: vec![[11, 1], [12, 1], [13, 1], [14, 1], [15, 1], [16, 1]],
            commodity_list_1: vec![[21, 1]],
            commodity_list_2: vec![[22, 1]],
            commodity_list_3: vec![[23, 1]],
            commodity_list_4: vec![[24, 1]],
            commodity_list_5: vec![[25, 1]],
            refresh_price: vec![20],
        }
    }

    #[test]
    fn repeat_goods_can_be_bought_again_after_each_refresh() {
        use super::super::normal::{NormalShopState, count};
        use crate::player::document::{ArenaShopState, PlayerDocument};
        let mut doc = PlayerDocument {
            region: "JP".into(),
            ..Default::default()
        };
        let now = 1_700_000_000;
        let reset_at = next_reset(now, 0);
        let mut shop = NormalShopState::default();
        for refreshes in 0..3 {
            doc.arena_shop = Some(ArenaShopState {
                reset_at,
                refreshes,
            });
            let period = purchase_period(&doc, now, reset_at);
            assert_eq!(count(&shop.purchases, 43003, period), 0);
            shop.purchases.insert(43003, (period, 1));
            assert_eq!(count(&shop.purchases, 43003, period), 1);
        }
        assert_eq!(refresh_count(&doc, reset_at + DAY_SECONDS), 0);
        assert_eq!(
            count(
                &shop.purchases,
                43003,
                purchase_period(&doc, reset_at, reset_at + DAY_SECONDS)
            ),
            0
        );
    }

    #[test]
    fn stock_draws_unique_common_goods_and_one_from_each_configured_group() {
        let result = stock(&config(), |limit| limit - 1).unwrap();
        assert_eq!(result, vec![16, 15, 14, 13, 12, 21, 22, 23, 24, 25]);
    }

    #[test]
    fn military_shop_is_daily_and_repeatable_for_a_commander() {
        let req = MilitaryShopRequest { r#type: Some(0) };
        let anchor = 1_699_977_600;
        let first = response(
            req.clone(),
            Commander(71),
            1_700_000_000,
            anchor,
            0,
            &config(),
        )
        .unwrap();
        assert_eq!(
            first,
            response(req, Commander(71), 1_700_000_001, anchor, 0, &config()).unwrap()
        );
        assert_eq!(first.flash_count, Some(0));
        assert_eq!(
            first.next_flash_time,
            Some(next_reset(1_700_000_000, anchor))
        );
        assert_eq!(first.arena_shop_list.len(), 10);
        assert_eq!(
            next_reset(anchor + DAY_SECONDS, anchor),
            anchor + 2 * DAY_SECONDS
        );
    }

    #[test]
    fn military_shop_rejects_unsupported_request_type() {
        assert!(
            response(
                MilitaryShopRequest { r#type: Some(1) },
                Commander(1),
                0,
                0,
                0,
                &config()
            )
            .is_none()
        );
    }

    #[test]
    fn refreshed_stock_seed_is_stable_for_same_refresh_and_changes_by_refresh() {
        let config = config();
        let make = |refreshes| {
            let mut seed = refresh_seed(71, 1_700_000_000, 1_699_977_600, refreshes).max(1);
            stock(&config, |upper| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                seed % upper
            })
            .unwrap()
        };
        assert_eq!(make(1), make(1));
        assert_ne!(make(1), make(2));
    }
}
