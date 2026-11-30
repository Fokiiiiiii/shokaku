use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::document::{Membership, PlayerDocument},
    proto::{self, Cs60028, Cs60033, Cs60035, Sc60029, Sc60034, Sc60036},
};
use prost::Message;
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
        id: 201,
        goods: &[
            102051, 102091, 203011, 105041, 206031, 112011, 108011, 105091, 105101, 403051, 502021,
            502031, 201261, 202081, 301581, 301571, 408031, 403011, 302101, 202241, 501031, 501041,
            206051, 202111, 301201, 401251, 801041, 301821, 301831, 303091, 101391, 202101, 102251,
            408041, 408051, 101461, 102231, 102241, 103251, 108051, 202291, 301021, 301811, 403071,
            408081, 502041, 502051, 605061, 501011, 501021,
        ],
        num: 1,
        price: 800,
        limit: 1,
        weight: 0,
    },
    Good {
        id: 202,
        goods: &[
            101091, 102041, 103061, 105031, 201011, 306051, 202171, 101381, 101431,
        ],
        num: 1,
        price: 300,
        limit: 1,
        weight: 0,
    },
    Good {
        id: 203,
        goods: &[
            101161, 101271, 301261, 301211, 201241, 201251, 301311, 301231, 301591, 301601, 301651,
            301251, 301241, 401181, 101331, 301661, 102161, 101341, 301391,
        ],
        num: 1,
        price: 2000,
        limit: 1,
        weight: 0,
    },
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
    let guild = ctx.player_state?.read(Some(commander.0), |doc| {
        let keyword = req.keyword.trim().to_lowercase();
        directory(ctx, doc)
            .into_iter()
            .filter(|guild| {
                !keyword.is_empty()
                    && match req.r#type {
                        0 => keyword.parse::<u32>().ok() == Some(guild.base.id),
                        1 => guild.base.name.to_lowercase().contains(&keyword),
                        _ => false,
                    }
            })
            .collect::<Vec<_>>()
    })?;
    Some(Sc60029 {
        result: u32::from(guild.is_empty()),
        guild,
    })
}

pub(crate) fn directory(ctx: &Ctx<'_>, doc: &PlayerDocument) -> Vec<proto::GuildSimpleInfo> {
    let mut directory = BTreeMap::new();
    for info in doc
        .guild_directory
        .values()
        .map(Vec::as_slice)
        .chain(doc.guild_info.as_deref())
        .filter_map(|bytes| proto::Sc60000::decode(bytes).ok())
        .chain(
            doc.guild
                .as_ref()
                .filter(|_| doc.guild_info.is_none())
                .map(super::creation::created_guild_info),
        )
    {
        let guild = info.guild;
        let Some(leader) = guild.member.into_iter().find(|member| member.duty == 1) else {
            continue;
        };
        if guild.base.id == 0 {
            continue;
        }
        let tech_seat = guild
            .guild_ex
            .technologys
            .iter()
            .find(|tech| (1000..=1020).contains(&tech.id))
            .map_or(0, |tech| tech.id - 1000);
        let display = if leader.id == doc.commander_id {
            super::guild_profile::profile_display(ctx.snapshot).or(leader.display)
        } else {
            leader.display
        };
        directory.insert(
            guild.base.id,
            proto::GuildSimpleInfo {
                base: guild.base,
                leader: proto::PlayerInfo {
                    id: leader.id,
                    name: leader.name,
                    lv: leader.lv,
                    display,
                },
                tech_seat,
            },
        );
    }
    directory.into_values().collect()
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
    for _ in 1..(SHOP_SIZE - 3) {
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
    result.extend([201, 202, 203]);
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

pub fn buy_shop(ctx: &Ctx<'_>, commander: Commander, req: Cs60035) -> Option<Reply<Sc60036>> {
    let now = ctx.clock.unix_seconds();
    let inventory = ctx.snapshot.and_then(|snapshot| {
        Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)
    });
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if matches!(doc.guild_membership, Membership::Unknown)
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
        let total = selected
            .values()
            .try_fold(0u32, |sum, count| sum.checked_add(*count))
            .ok_or(())?;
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
        if (201..=203).contains(&good.id) {
            let template = *selected.keys().next().ok_or(())?;
            let ship = add_ship(ctx, doc, template).ok_or(())?;
            *doc.guild_shop
                .as_mut()
                .ok_or(())?
                .purchases
                .entry(req.index)
                .or_default() += total;
            doc.inventory = Some(ledger);
            return Ok((
                vec![proto::Dropinfo {
                    r#type: 4,
                    id: template,
                    number: total,
                }],
                Some(ship),
            ));
        }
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
        Ok((
            drops
                .into_iter()
                .map(|drop| proto::Dropinfo {
                    r#type: 2,
                    id: drop.id,
                    number: drop.count as u32,
                })
                .collect::<Vec<_>>(),
            None,
        ))
    })?;
    match result {
        Ok((drop_list, ship)) => {
            let reply = Reply::from(Sc60036 {
                result: 0,
                drop_list,
            });
            Some(match ship {
                Some(ship) => reply.with_push(
                    12042,
                    &proto::Sc12042 {
                        ship_list: vec![ship],
                    },
                ),
                None => reply,
            })
        }
        Err(_) => Some(
            Sc60036 {
                result: INVALID,
                drop_list: Vec::new(),
            }
            .into(),
        ),
    }
}

fn add_ship(ctx: &Ctx<'_>, doc: &mut PlayerDocument, template: u32) -> Option<proto::Shipinfo> {
    let data = ctx.gamedata?;
    let snapshot = ctx.snapshot?;
    let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
    let next = roster
        .owned_ids()
        .iter()
        .chain(snapshot.owned_ship_ids())
        .chain(&doc.retired_ships)
        .chain(&doc.ship_advancement_removed)
        .chain(doc.meta_ship_updates.keys())
        .copied()
        .max()
        .unwrap_or_default()
        .checked_add(1)?;
    let group = data.ship_template(template)?.group_type;
    use crate::ship::grant::{GrantConfig, Maximum, Retrofit, ShipMode};
    let mut config = GrantConfig::default();
    config.ships.mode = ShipMode::Groups;
    config.ships.groups = vec![group];
    config.level = Maximum::Value(1);
    config.intimacy = Maximum::Value(0);
    config.oath = false;
    config.retrofit = Retrofit::None;
    config.strength = Retrofit::None;
    config.create_time = ctx.clock.unix_seconds();
    let mut ship = crate::ship::grant::build_one(data, &config, template)
        .ok()?
        .ships
        .into_iter()
        .find(|ship| ship.template_id == template)?;
    ship.id = next;
    let stored = doc.support_shop.get_or_insert_with(Default::default);
    if stored.ships.len() >= 4096 || stored.ships.contains_key(&next) {
        return None;
    }
    stored.ships.insert(next, ship.encode_to_vec());
    Some(ship)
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
        assert_eq!(&random_stock(42, next, 0)[7..], [201, 202, 203]);
        assert_eq!(&random_stock(42, next, 1)[7..], [201, 202, 203]);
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
