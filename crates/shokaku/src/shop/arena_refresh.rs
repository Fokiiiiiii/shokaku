use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::ArenaShopState,
    proto::{Arenashop, Cs18102, Sc18103},
    shop::arena::{REFRESH_SEED_STEP, daily_seed, next_reset, refresh_count, reset_anchor, stock},
};

pub struct Refresh;
impl Packet for Refresh {
    const REQUEST: u16 = 18102;
    const RESPONSE: u16 = 18103;
    type Request = Cs18102;
    type Response = Sc18103;
}

fn goods(
    config: &crate::player::gamedata::ArenaShopConfig,
    commander: u32,
    now: u32,
    anchor: u32,
    count: u32,
) -> Option<Vec<Arenashop>> {
    let mut state = daily_seed(commander, now, anchor)
        .wrapping_add(count.wrapping_mul(REFRESH_SEED_STEP))
        .max(1);
    Some(
        stock(config, |upper| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state % upper
        })?
        .into_iter()
        .map(|shop_id| Arenashop { shop_id, count: 0 })
        .collect(),
    )
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, req: Cs18102) -> Option<Sc18103> {
    let config = ctx.gamedata?.arena_shop(1)?;
    let now = ctx.clock.unix_seconds();
    let anchor = reset_anchor(ctx);
    let reset_at = next_reset(now, anchor);
    let Some(snapshot) = ctx.snapshot else {
        return Some(Sc18103 {
            result: 1,
            arena_shop_list: Vec::new(),
        });
    };
    let Some(inventory) = Inventory::from_login(
        &snapshot.frame(11003)?.payload,
        &snapshot.frame(15001)?.payload,
    ) else {
        return Some(Sc18103 {
            result: 1,
            arena_shop_list: Vec::new(),
        });
    };
    let Some(state) = ctx.player_state else {
        return Some(Sc18103 {
            result: 1,
            arena_shop_list: Vec::new(),
        });
    };
    let outcome = state.write(Some(commander.0), |doc| {
        if req.r#type != 0 {
            return Err(());
        }
        let refreshes = refresh_count(doc, reset_at);
        let Some(price) = config.refresh_price.get(refreshes as usize).copied() else {
            return Err(());
        };
        let ledger = doc.inventory.clone().unwrap_or_default();
        let updated = inventory
            .spend(
                &ledger,
                &[Cost {
                    kind: DropKind::Resource,
                    id: 4,
                    count: u64::from(price),
                }],
            )
            .map_err(|_| ())?;
        let next_count = refreshes.saturating_add(1);
        let list = goods(config, commander.0, now, anchor, next_count).ok_or(())?;
        doc.inventory = Some(updated);
        doc.arena_shop = Some(ArenaShopState {
            reset_at,
            refreshes: next_count,
        });
        Ok(list)
    });
    match outcome {
        Some(Ok(arena_shop_list)) => Some(Sc18103 {
            result: 0,
            arena_shop_list,
        }),
        _ => Some(Sc18103 {
            result: 1,
            arena_shop_list: Vec::new(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::gamedata::ArenaShopConfig;

    fn config() -> ArenaShopConfig {
        ArenaShopConfig {
            id: 1,
            commodity_list_common: vec![[11, 1], [12, 1], [13, 1], [14, 1], [15, 1], [16, 1]],
            commodity_list_1: vec![[21, 1]],
            commodity_list_2: vec![[22, 1]],
            commodity_list_3: vec![[23, 1]],
            commodity_list_4: vec![[24, 1]],
            commodity_list_5: vec![[25, 1]],
            refresh_price: vec![20, 30],
        }
    }

    #[test]
    fn refresh_stock_changes_by_refresh_number_and_is_repeatable() {
        let config = config();
        let first = goods(&config, 71, 100, 0, 1).unwrap();
        assert_eq!(first, goods(&config, 71, 100, 0, 1).unwrap());
        assert_ne!(first, goods(&config, 71, 100, 0, 2).unwrap());
        assert_eq!(first.len(), 10);
    }

    #[test]
    fn refresh_price_is_indexed_by_successful_refresh_count() {
        let prices = config().refresh_price;
        assert_eq!(prices.first(), Some(&20));
        assert_eq!(prices.get(1), Some(&30));
        assert_eq!(prices.get(2), None);
    }
}
