use crate::network::router::{Commander, Ctx};
use crate::proto::*;
use prost::Message;

const GOLD: u32 = 1;
const PEARL: u32 = 9900;
const LIMIT: u32 = 200;
const BUY_PERCENT: u32 = 110;
const PRICE_MIN: u32 = 200;
const PRICE_SPAN: u32 = 651;
const DAY: u32 = 86400;

macro_rules! packet {
    ($name:ident, $req:ty, $resp:ty, $id:expr) => {
        pub struct $name;
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $req;
            type Response = $resp;
        }
    };
}
packet!(Trade, Cs21240, Sc21241, 21240);
packet!(Price, Cs21243, Sc21244, 21243);
packet!(Invite, Cs21245, Sc21246, 21245);
packet!(Access, Cs21300, Sc21301, 21300);

pub(crate) fn day_end(now: u32, region: &str) -> u32 {
    let hour = match region {
        "CN" | "TW" => 19,
        "EN" => 10,
        _ => 18,
    };
    let offset = hour * 3600;
    now.saturating_sub(offset) / DAY * DAY + offset + DAY
}

fn week(end: u32) -> u32 {
    (end.saturating_sub(DAY) / DAY + 3) / 7
}

pub(crate) fn refresh(snapshot: &mut Sc21201, now: u32, region: &str) {
    let id = snapshot.island.public_data.id;
    let treasure = &mut snapshot.island.public_data.treasure;
    let end = day_end(now, region);
    let previous = treasure
        .price_list
        .iter()
        .map(|p| p.timestamp)
        .max()
        .unwrap_or(0);
    if previous < end {
        if previous == 0 || week(previous) != week(end) {
            treasure.week_buy_num = 0;
        }
        treasure.sell_list.clear();
        treasure.invite_list.clear();
        treasure.price_list.push(PbTreHistoryPrice {
            timestamp: end,
            price: PRICE_MIN + (id.wrapping_mul(31).wrapping_add(end / DAY)) % PRICE_SPAN,
        });
        if treasure.price_list.len() > 7 {
            treasure.price_list.remove(0);
        }
    }
}

fn transaction<T>(
    ctx: &Ctx<'_>,
    commander: Commander,
    f: impl FnOnce(&mut Sc21201, u32, &str) -> Option<T>,
) -> Option<Result<T, crate::player::store::StoreError<()>>> {
    ctx.player_state?.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let result = f(&mut snapshot, ctx.clock.unix_seconds(), &doc.region).ok_or(())?;
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        Ok(result)
    })
}

pub(super) fn price_rollover(ctx: &Ctx<'_>, commander: Commander) -> Option<Sc21242> {
    let needs_refresh = |snapshot: &Sc21201, now, region: &str| {
        let prices = &snapshot.island.public_data.treasure.price_list;
        !prices.is_empty()
            && prices
                .iter()
                .all(|price| price.timestamp < day_end(now, region))
    };
    if !ctx.player_state?.read(Some(commander.0), |doc| {
        doc.island
            .as_ref()
            .and_then(|saved| Sc21201::decode(saved.snapshot.as_slice()).ok())
            .is_some_and(|snapshot| needs_refresh(&snapshot, ctx.clock.unix_seconds(), &doc.region))
    })? {
        return None;
    }
    transaction(ctx, commander, |snapshot, now, region| {
        if !needs_refresh(snapshot, now, region) {
            return None;
        }
        refresh(snapshot, now, region);
        let today_price = snapshot
            .island
            .public_data
            .treasure
            .price_list
            .last()?
            .clone();
        Some(Sc21242 {
            island_id: commander.0,
            today_price,
        })
    })?
    .ok()
}

fn exchange(snapshot: &mut Sc21201, req: &Cs21240) -> Option<Dropinfo> {
    if req.island_id != snapshot.island.public_data.id || req.num == 0 {
        return None;
    }
    let treasure = &mut snapshot.island.public_data.treasure;
    let price = treasure
        .price_list
        .iter()
        .max_by_key(|p| p.timestamp)?
        .price;
    let (cost_id, cost, reward_id, reward) = match req.r#type {
        1 => {
            let next = treasure.week_buy_num.checked_add(req.num)?;
            if next > LIMIT {
                return None;
            }
            treasure.week_buy_num = next;
            (
                GOLD,
                (price * BUY_PERCENT / 100).checked_mul(req.num)?,
                PEARL,
                req.num,
            )
        }
        2 => (PEARL, req.num, GOLD, price.checked_mul(req.num)?),
        _ => return None,
    };
    let items = &mut snapshot.island.private_data.as_mut()?.item_list;
    let item = items.iter_mut().find(|i| i.id == cost_id)?;
    item.num = item.num.checked_sub(cost)?;
    if let Some(item) = items.iter_mut().find(|i| i.id == reward_id) {
        item.num = item.num.checked_add(reward)?;
    } else {
        items.push(PbIslandItem {
            id: reward_id,
            num: reward,
        });
    }
    items.retain(|i| i.num > 0);
    Some(Dropinfo {
        r#type: 41,
        id: reward_id,
        number: reward,
    })
}

pub fn trade(ctx: &Ctx<'_>, commander: Commander, req: Cs21240) -> Option<Sc21241> {
    let result = transaction(ctx, commander, |s, now, region| {
        refresh(s, now, region);
        exchange(s, &req)
    })?;
    Some(match result {
        Ok(drop) => Sc21241 {
            result: 0,
            drop_list: vec![drop],
        },
        Err(_) => Sc21241 {
            result: 1,
            drop_list: vec![],
        },
    })
}

pub fn price(ctx: &Ctx<'_>, commander: Commander, req: Cs21243) -> Option<Sc21244> {
    if req.island_id != commander.0 {
        return Some(Sc21244 {
            today_price: PbTreHistoryPrice::default(),
            island_lv: 0,
        });
    }
    let result = transaction(ctx, commander, |s, now, region| {
        refresh(s, now, region);
        Some((
            s.island.public_data.treasure.price_list.last()?.clone(),
            s.island.public_data.level,
        ))
    })?
    .ok()?;
    Some(Sc21244 {
        today_price: result.0,
        island_lv: result.1,
    })
}

pub fn invite(ctx: &Ctx<'_>, commander: Commander, req: Cs21245) -> Option<Sc21246> {
    let result = transaction(ctx, commander, |s, now, region| {
        if req.friend_list.is_empty() {
            return None;
        }
        refresh(s, now, region);
        let list = &mut s.island.public_data.treasure.invite_list;
        for id in req.friend_list {
            if !list.contains(&id) {
                list.push(id);
            }
        }
        Some(())
    })?;
    Some(Sc21246 {
        result: u32::from(result.is_err()),
    })
}

pub fn access(ctx: &Ctx<'_>, commander: Commander, req: Cs21300) -> Option<Sc21301> {
    let result = transaction(ctx, commander, |s, _, _| {
        if req.open_flag > 1 {
            return None;
        }
        s.island.private_data.as_mut()?.open_flag = req.open_flag;
        Some(())
    })?;
    Some(Sc21301 {
        result: u32::from(result.is_err()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn island_trade_buy_sell_and_daily_refresh() {
        let mut s = crate::island::snapshot::initial(7, None);
        refresh(&mut s, 1_700_000_000, "JP");
        s.island
            .private_data
            .as_mut()
            .unwrap()
            .item_list
            .push(PbIslandItem {
                id: GOLD,
                num: 100_000,
            });
        let buy = exchange(
            &mut s,
            &Cs21240 {
                island_id: 7,
                r#type: 1,
                num: 2,
            },
        )
        .unwrap();
        assert_eq!((buy.id, buy.number), (PEARL, 2));
        let sell = exchange(
            &mut s,
            &Cs21240 {
                island_id: 7,
                r#type: 2,
                num: 1,
            },
        )
        .unwrap();
        assert_eq!(sell.id, GOLD);
        assert_eq!(s.island.public_data.treasure.week_buy_num, 2);
        refresh(&mut s, 1_700_000_000 + DAY, "JP");
        assert_eq!(s.island.public_data.treasure.price_list.len(), 2);
    }
}
