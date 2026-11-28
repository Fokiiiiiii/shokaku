use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::{GuildState, Membership},
    proto::{self, Cs60028, Cs60033, Cs60035, Sc60029, Sc60034, Sc60036},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const INVALID: u32 = 1;
const GUILD_COIN: u32 = 8;
const SHOP_SIZE: usize = 10;
const REFRESH_COST: u64 = 50;
const WEEKLY_REFRESH_DAYS: [u32; 2] = [1, 5];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Good {
    id: u32,
    goods: &'static [u32],
    num: u32,
    price: u32,
    limit: u32,
    weight: u32,
}

const GOODS: &[Good] = &[
    Good {
        id: 1,
        goods: &[15008],
        num: 50,
        price: 200,
        limit: 1,
        weight: 100,
    },
    Good {
        id: 2,
        goods: &[20011],
        num: 1,
        price: 20,
        limit: 1,
        weight: 800,
    },
    Good {
        id: 3,
        goods: &[20012],
        num: 1,
        price: 80,
        limit: 1,
        weight: 400,
    },
    Good {
        id: 4,
        goods: &[20013],
        num: 1,
        price: 400,
        limit: 1,
        weight: 200,
    },
    Good {
        id: 5,
        goods: &[50005],
        num: 1,
        price: 20,
        limit: 1,
        weight: 800,
    },
    Good {
        id: 6,
        goods: &[50006],
        num: 1,
        price: 40,
        limit: 1,
        weight: 400,
    },
    Good {
        id: 101,
        goods: &[16002, 16012, 16022],
        num: 1,
        price: 40,
        limit: 3,
        weight: 1500,
    },
    Good {
        id: 102,
        goods: &[16003, 16013, 16023],
        num: 1,
        price: 80,
        limit: 3,
        weight: 500,
    },
    Good {
        id: 111,
        goods: &[17002, 17012, 17022, 17032, 17042],
        num: 1,
        price: 10,
        limit: 5,
        weight: 1500,
    },
    Good {
        id: 112,
        goods: &[17003, 17013, 17023, 17033, 17043],
        num: 1,
        price: 20,
        limit: 5,
        weight: 500,
    },
    Good {
        id: 113,
        goods: &[17004, 17014, 17024, 17034, 17044],
        num: 1,
        price: 60,
        limit: 5,
        weight: 0,
    },
    Good {
        id: 121,
        goods: &[18002, 18012, 18022, 18032],
        num: 1,
        price: 50,
        limit: 2,
        weight: 750,
    },
    Good {
        id: 122,
        goods: &[18003, 18013, 18023, 18033],
        num: 1,
        price: 100,
        limit: 2,
        weight: 250,
    },
    Good {
        id: 131,
        goods: &[30013, 30023, 30033, 30043],
        num: 1,
        price: 70,
        limit: 1,
        weight: 1500,
    },
    Good {
        id: 132,
        goods: &[30014, 30024, 30034, 30044],
        num: 1,
        price: 180,
        limit: 1,
        weight: 500,
    },
    Good {
        id: 301,
        goods: &[42001, 42002, 42003, 42004, 42005, 42006],
        num: 1,
        price: 50,
        limit: 1,
        weight: 100,
    },
    Good {
        id: 302,
        goods: &[42011, 42012, 42013, 42016],
        num: 1,
        price: 50,
        limit: 1,
        weight: 100,
    },
    Good {
        id: 303,
        goods: &[42021, 42023, 42024, 42025],
        num: 1,
        price: 50,
        limit: 1,
        weight: 100,
    },
];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildShopState {
    pub next_refresh_time: u32,
    pub refresh_count: u32,
    #[serde(default)]
    pub purchases: BTreeMap<u32, u32>,
}

impl GuildShopState {
    pub fn valid(&self) -> bool {
        self.next_refresh_time > 0
            && self.purchases.len() <= SHOP_SIZE
            && self
                .purchases
                .iter()
                .all(|(&slot, &count)| slot > 0 && slot as usize <= SHOP_SIZE && count <= 5)
    }
}

pub struct Search;
pub struct GetShop;
pub struct BuyShop;

impl Packet for Search {
    const REQUEST: u16 = 60028;
    const RESPONSE: u16 = 60029;
    type Request = Cs60028;
    type Response = Sc60029;
}
impl Packet for GetShop {
    const REQUEST: u16 = 60033;
    const RESPONSE: u16 = 60034;
    type Request = Cs60033;
    type Response = Sc60034;
}
impl Packet for BuyShop {
    const REQUEST: u16 = 60035;
    const RESPONSE: u16 = 60036;
    type Request = Cs60035;
    type Response = Sc60036;
}

pub fn search(ctx: &Ctx<'_>, commander: Commander, req: Cs60028) -> Option<Sc60029> {
    let own = ctx.player_state?.read(Some(commander.0), |doc| {
        if !matches!(doc.guild_membership, Membership::Joined) {
            return None;
        }
        let state = doc.guild.as_ref()?;
        let matches = if req.r#type == 0 {
            req.keyword.trim().parse::<u32>().ok() == Some(state.id)
        } else {
            state
                .name
                .to_lowercase()
                .contains(&req.keyword.trim().to_lowercase())
        };
        matches.then(|| simple_guild(state, commander.0))
    })?;
    Some(Sc60029 {
        result: u32::from(own.is_none()),
        guild: own.into_iter().collect(),
    })
}

fn simple_guild(state: &GuildState, commander: u32) -> proto::GuildSimpleInfo {
    proto::GuildSimpleInfo {
        base: proto::GuildBaseInfo {
            id: state.id,
            policy: state.policy,
            faction: state.faction,
            name: state.name.clone(),
            level: 1,
            announce: state.announce.clone(),
            manifesto: state.manifesto.clone(),
            exp: 0,
            member_count: 1,
            change_faction_cd: state.change_faction_cd,
            kick_leader_cd: 0,
        },
        leader: proto::PlayerInfo {
            id: commander,
            name: state.commander_name.clone(),
            lv: state.commander_level,
            display: None,
        },
        tech_seat: 0,
    }
}

fn next_refresh(now: u32) -> u32 {
    let local = i64::from(now) + 8 * 60 * 60;
    let today = local.div_euclid(86_400);
    for offset in 1..=7 {
        let day = today + offset;
        let weekday = (day + 3).rem_euclid(7) as u32 + 1;
        if WEEKLY_REFRESH_DAYS.contains(&weekday) {
            return (day * 86_400 - 8 * 60 * 60) as u32;
        }
    }
    now
}

fn random_stock(commander: u32, next: u32, refresh: u32) -> Vec<u32> {
    let mut pool: Vec<_> = GOODS
        .iter()
        .copied()
        .filter(|good| good.weight > 0)
        .collect();
    let mut seed = (u64::from(commander) << 32) ^ u64::from(next) ^ u64::from(refresh);
    let mut result = Vec::with_capacity(SHOP_SIZE);
    result.push(113);
    for _ in 1..SHOP_SIZE {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let total: u64 = pool.iter().map(|good| u64::from(good.weight)).sum();
        let mut pick = (seed >> 32) % total;
        let index = pool
            .iter()
            .position(|good| {
                if pick < u64::from(good.weight) {
                    true
                } else {
                    pick -= u64::from(good.weight);
                    false
                }
            })
            .unwrap_or(0);
        result.push(pool.remove(index).id);
    }
    result
}

fn ensure_shop(state: &mut GuildShopState, now: u32) {
    let next = next_refresh(now);
    if state.next_refresh_time != next {
        state.next_refresh_time = next;
        state.refresh_count = 0;
        state.purchases.clear();
    }
}

fn shop_info(state: &GuildShopState, commander: u32) -> proto::ShopInfo {
    let goods = random_stock(commander, state.next_refresh_time, state.refresh_count);
    proto::ShopInfo {
        refresh_count: state.refresh_count,
        next_refresh_time: state.next_refresh_time,
        good_list: goods
            .into_iter()
            .enumerate()
            .map(|(index, id)| {
                let good = GOODS.iter().find(|good| good.id == id).unwrap();
                proto::GoodsInfo {
                    id,
                    count: good
                        .limit
                        .saturating_sub(*state.purchases.get(&((index + 1) as u32)).unwrap_or(&0)),
                    index: (index + 1) as u32,
                }
            })
            .collect(),
    }
}

pub fn get_shop(ctx: &Ctx<'_>, commander: Commander, req: Cs60033) -> Option<Sc60034> {
    let now = ctx.clock.unix_seconds();
    let inventory = ctx.snapshot.and_then(|snapshot| {
        Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)
    });
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if req.r#type > 2 {
            return Err(());
        }
        if !matches!(doc.guild_membership, Membership::Joined) {
            if req.r#type == 2 {
                return Err(());
            }
            return Ok(proto::ShopInfo {
                refresh_count: 0,
                next_refresh_time: next_refresh(now),
                good_list: Vec::new(),
            });
        }
        let state = doc.guild_shop.get_or_insert_with(GuildShopState::default);
        ensure_shop(state, now);
        if req.r#type == 2 {
            if state.refresh_count >= 1 {
                return Err(());
            }
            let inventory = inventory.as_ref().ok_or(())?;
            let ledger = inventory
                .spend(
                    &doc.inventory.clone().unwrap_or_default(),
                    &[Cost {
                        kind: DropKind::Resource,
                        id: GUILD_COIN,
                        count: REFRESH_COST,
                    }],
                )
                .map_err(|_| ())?;
            state.refresh_count += 1;
            state.purchases.clear();
            doc.inventory = Some(ledger);
        }
        Ok(shop_info(state, commander.0))
    })?;
    match result {
        Ok(info) => Some(Sc60034 { result: 0, info }),
        Err(_) => Some(Sc60034 {
            result: INVALID,
            info: proto::ShopInfo {
                refresh_count: 0,
                next_refresh_time: next_refresh(now),
                good_list: Vec::new(),
            },
        }),
    }
}

pub fn buy_shop(ctx: &Ctx<'_>, commander: Commander, req: Cs60035) -> Option<Sc60036> {
    let now = ctx.clock.unix_seconds();
    let inventory = ctx.snapshot.and_then(|snapshot| {
        Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)
    });
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if !matches!(doc.guild_membership, Membership::Joined)
            || req.index == 0
            || req.index as usize > SHOP_SIZE
            || req.selected.is_empty()
        {
            return Err(());
        }
        let state = doc.guild_shop.get_or_insert_with(GuildShopState::default);
        ensure_shop(state, now);
        let stock = random_stock(commander.0, state.next_refresh_time, state.refresh_count);
        if stock.get((req.index - 1) as usize) != Some(&req.goodsid) {
            return Err(());
        }
        let good = GOODS.iter().find(|good| good.id == req.goodsid).ok_or(())?;
        let mut selected = BTreeMap::<u32, u32>::new();
        for item in &req.selected {
            if item.count == 0 || !good.goods.contains(&item.id) {
                return Err(());
            }
            let count = selected.entry(item.id).or_default();
            *count = count.checked_add(item.count).ok_or(())?;
        }
        let total: u32 = selected.values().copied().sum();
        let bought = *state.purchases.get(&req.index).unwrap_or(&0);
        if total == 0 || total > good.limit.saturating_sub(bought) {
            return Err(());
        }
        let inventory = inventory.as_ref().ok_or(())?;
        let mut ledger = inventory
            .spend(
                &doc.inventory.clone().unwrap_or_default(),
                &[Cost {
                    kind: DropKind::Resource,
                    id: GUILD_COIN,
                    count: u64::from(good.price) * u64::from(total),
                }],
            )
            .map_err(|_| ())?;
        let drops: Vec<Drop> = selected
            .iter()
            .map(|(&id, &count)| Drop {
                kind: DropKind::Item,
                id,
                count: u64::from(good.num) * u64::from(count),
            })
            .collect();
        ledger = inventory.grant(&ledger, &drops).map_err(|_| ())?;
        *state.purchases.entry(req.index).or_default() += total;
        doc.inventory = Some(ledger);
        Ok(drops
            .into_iter()
            .map(|drop| proto::Dropinfo {
                r#type: 2,
                id: drop.id,
                number: drop.count as u32,
            })
            .collect::<Vec<_>>())
    })?;
    match result {
        Ok(drop_list) => Some(Sc60036 {
            result: 0,
            drop_list,
        }),
        Err(_) => Some(Sc60036 {
            result: INVALID,
            drop_list: Vec::new(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::{GuildShopState, ensure_shop, next_refresh, random_stock, shop_info};

    #[test]
    fn shop_stock_is_repeatable_and_refreshes_at_lua_weekdays() {
        let now = 1_706_713_200;
        let next = next_refresh(now);
        assert!(next > now);
        assert_eq!(random_stock(42, next, 0), random_stock(42, next, 0));
        assert_eq!(random_stock(42, next, 0).len(), 10);
        assert_eq!(next_refresh(0), 57_600);
        assert_eq!(random_stock(42, next, 0)[0], 113);
    }

    #[test]
    fn shop_info_reports_remaining_purchases_and_week_refresh_resets_them() {
        let mut state = GuildShopState {
            next_refresh_time: next_refresh(1_706_713_200),
            refresh_count: 1,
            purchases: [(1, 1)].into_iter().collect(),
        };
        assert!(state.valid());
        let info = shop_info(&state, 42);
        assert_eq!(info.refresh_count, 1);
        assert_eq!(info.good_list.len(), 10);
        assert!(
            info.good_list[0].count
                < super::GOODS
                    .iter()
                    .find(|good| good.id == info.good_list[0].id)
                    .unwrap()
                    .limit
        );
        let refresh_time = state.next_refresh_time;
        ensure_shop(&mut state, refresh_time);
        assert_eq!(state.refresh_count, 0);
        assert!(state.purchases.is_empty());
    }
}
