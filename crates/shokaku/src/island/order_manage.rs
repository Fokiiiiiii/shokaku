use crate::island::config::IslandConfig;
use crate::network::router::{Commander, Ctx};
use crate::proto::*;
use prost::Message;

const LOAD_FUNDS_PERCENT: u32 = 25;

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
packet!(Load, Cs21416, Sc21417, 21416);
packet!(Open, Cs21418, Sc21419, 21418);
packet!(Close, Cs21420, Sc21421, 21420);
packet!(Ticket, Cs21423, Sc21424, 21423);

pub(crate) fn refresh(s: &mut Sc21201, c: &IslandConfig) {
    let public = &mut s.island.public_data;
    for (&id, config) in &c.restaurants {
        if !public.ability_list.contains(&config.ability_id) {
            continue;
        }
        if !public.trade_sys.trade_list.iter().any(|x| x.id == id) {
            public.trade_sys.trade_list.push(PbIslandTrade {
                id,
                lv: 1,
                ..Default::default()
            });
        }
        if let Some(trade) = public.trade_sys.trade_list.iter_mut().find(|x| x.id == id) {
            for post in &config.assistant_slot {
                if c.assistants.get(post).is_some_and(|a| {
                    a.unlock_type == 0 || public.ability_list.contains(&a.unlock_type)
                }) && !trade.post_list.iter().any(|x| x.post_id == *post)
                {
                    trade.post_list.push(PbTradePost {
                        post_id: *post,
                        ship_id: 0,
                    });
                }
            }
        }
    }
}

fn transaction<T>(
    ctx: &Ctx<'_>,
    commander: Commander,
    f: impl FnOnce(&mut Sc21201, &IslandConfig, u32) -> Option<T>,
) -> Option<Result<T, crate::player::store::StoreError<()>>> {
    let fallback = IslandConfig::default();
    let config = ctx.gamedata.map_or(&fallback, |data| &data.island);
    ctx.player_state?.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let now = ctx.clock.unix_seconds();
        let day = crate::island::trade::day_end(now, &doc.region);
        if doc.island_restaurant_day != day {
            snapshot.island.public_data.trade_sys.today_num.clear();
            doc.island_restaurant_day = day;
        }
        refresh(&mut snapshot, config);
        let result = f(&mut snapshot, config, now).ok_or(())?;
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

fn pay(items: &mut Vec<PbIslandItem>, id: u32, num: u32) -> Option<()> {
    let item = items.iter_mut().find(|x| x.id == id)?;
    item.num = item.num.checked_sub(num)?;
    items.retain(|x| x.num > 0);
    Some(())
}
fn add(items: &mut Vec<PbIslandItem>, id: u32, num: u32) {
    if num == 0 {
        return;
    }
    if let Some(item) = items.iter_mut().find(|x| x.id == id) {
        item.num += num;
    } else {
        items.push(PbIslandItem { id, num });
    }
}
fn drop_item(items: &mut Vec<PbIslandItem>, id: u32, num: u32, drops: &mut Vec<Dropinfo>) {
    if num > 0 {
        add(items, id, num);
        drops.push(Dropinfo {
            r#type: 41,
            id,
            number: num,
        });
    }
}
fn load(
    s: &mut Sc21201,
    c: &IslandConfig,
    now: u32,
    req: &Cs21416,
) -> Option<(u32, Vec<Dropinfo>)> {
    let private = s.island.private_data.as_mut()?;
    let slot = private
        .order_system
        .ship_slot_list
        .iter_mut()
        .find(|x| x.id == req.ship_slot_id && x.state == 1)?;
    let limit = c.number("island_shiporder_limit").unwrap_or(1);
    if req.item_id.is_empty()
        || slot.get_time > now
        || (slot.finish_num >= limit && slot.auto_time > now)
    {
        return None;
    }
    let mut funds = 0;
    for id in &req.item_id {
        let entry = slot.cost.iter_mut().find(|x| x.id == *id && x.state == 0)?;
        pay(&mut private.item_list, *id, entry.num)?;
        funds += c.items.get(id)?.order_price * entry.num * LOAD_FUNDS_PERCENT / 100;
        entry.state = 1;
    }
    if slot.cost.iter().all(|x| x.state == 1) {
        slot.state = 2;
        slot.get_time = now.saturating_add(slot.load_time);
        if slot.auto_time <= now {
            slot.finish_num = slot.finish_num.saturating_sub(1);
        }
        slot.finish_num = slot.finish_num.saturating_add(1).min(limit);
        private
            .order_system
            .speed_list
            .retain(|x| x.slot_id != req.ship_slot_id);
    }
    let mut drops = vec![];
    drop_item(&mut private.item_list, 1, funds, &mut drops);
    Some((slot.get_time, drops))
}
pub fn load_route(ctx: &Ctx<'_>, commander: Commander, req: Cs21416) -> Option<Sc21417> {
    let result = transaction(ctx, commander, |s, c, n| {
        let (get_time, drops) = load(s, c, n, &req)?;
        let slot = s
            .island
            .private_data
            .as_mut()?
            .order_system
            .ship_slot_list
            .iter_mut()
            .find(|slot| slot.id == req.ship_slot_id)?;
        if slot.state == 2 {
            let region = ctx.snapshot.map_or("JP", |s| s.region().code());
            let end = crate::island::config::next_boundary(
                n,
                crate::island::shop::anchor(region) % 86400,
                86400,
            );
            let offsets: Vec<u32> = c
                .ids("island_shiporder_refresh")
                .into_iter()
                .filter(|v| *v < 86400)
                .collect();
            let offsets = if offsets.is_empty() {
                &[10800, 64800][..]
            } else {
                &offsets
            };
            slot.auto_time = offsets
                .iter()
                .map(|offset| end.saturating_sub(86400).saturating_add(*offset))
                .filter(|time| *time > n)
                .min()
                .unwrap_or_else(|| end.saturating_add(*offsets.iter().min().unwrap_or(&10800)));
        }
        Some((get_time, drops))
    })?;
    Some(match result {
        Ok((get_time, drop_list)) => Sc21417 {
            result: 0,
            get_time,
            drop_list,
        },
        Err(_) => Sc21417 {
            result: 1,
            get_time: 0,
            drop_list: vec![],
        },
    })
}
fn open(
    s: &mut Sc21201,
    c: &IslandConfig,
    now: u32,
    req: &Cs21418,
) -> Option<(PbIslandTrade, Vec<PbIslandShipPower>)> {
    let config = c.restaurants.get(&req.trade_id)?;
    let public = &mut s.island.public_data;
    let event = if public.trade_sys.today_trade == req.trade_id {
        public.trade_sys.effect.clone()
    } else {
        vec![]
    };
    let global = &s.island.private_data.as_ref()?.global_buff;
    let ships = &public.ship_sys.ship_list;
    let mut assigned = std::collections::BTreeSet::new();
    let mut assistant_bonus = 0u32;
    for post in req.post_list.iter().filter(|post| post.ship_id != 0) {
        if !assigned.insert(post.ship_id) {
            return None;
        }
        let ship = ships.iter().find(|ship| ship.id == post.ship_id)?;
        assistant_bonus = c
            .ship_skill_buffs(ship)
            .filter(|buff| buff.buff_type == 601)
            .chain(ship.buff_list.iter().filter_map(|entry| {
                c.buffs.get(&entry.id).filter(|buff| {
                    buff.buff_type == 601 && now < entry.start_time.saturating_add(buff.buff_time)
                })
            }))
            .map(|buff| buff.bonus_for(req.trade_id))
            .fold(assistant_bonus, u32::saturating_add);
    }
    assistant_bonus = global
        .forever_list
        .iter()
        .filter_map(|id| ships.iter().find(|ship| ship.id == *id))
        .flat_map(|ship| c.ship_skill_buffs(ship))
        .filter(|buff| buff.buff_type == 603)
        .chain(global.limit_list.iter().filter_map(|entry| {
            c.buffs.get(&entry.id).filter(|buff| {
                buff.buff_type == 603 && now < entry.start_time.saturating_add(buff.buff_time)
            })
        }))
        .map(|buff| buff.bonus_for(req.trade_id))
        .fold(assistant_bonus, u32::saturating_add);
    let trade = public
        .trade_sys
        .trade_list
        .iter_mut()
        .find(|x| x.id == req.trade_id && x.end_time == 0)?;
    let count = public
        .trade_sys
        .today_num
        .iter()
        .find(|x| x.trade_id == req.trade_id)
        .map_or(0, |x| x.num);
    if count >= config.opening_number || req.food_list.is_empty() {
        return None;
    }
    let items = &mut s.island.private_data.as_mut()?.item_list;
    let total: u32 = req.food_list.iter().map(|x| x.num).sum();
    if total == 0 {
        return None;
    }
    let sold = req
        .presell
        .sell_num_min
        .min(req.presell.sell_num_max)
        .min(total);
    let mut left = sold;
    for food in &req.food_list {
        if food.num == 0
            || !config.item_id.iter().any(|x| x[0] == food.food_id)
            || trade.sell_list.iter().any(|x| x.food_id == food.food_id)
        {
            return None;
        }
        pay(items, food.food_id, food.num)?;
        let amount = left.min(food.num).max(1);
        left = left.saturating_sub(amount);
        let price = c.items.get(&food.food_id)?.order_price;
        let event_bonus = event
            .iter()
            .find(|x| x.food_id == food.food_id)
            .map_or(0, |x| x.add_per);
        trade.sell_list.push(PbTradeSellFood {
            food_id: food.food_id,
            num: amount,
            sell_money: u32::try_from(
                u128::from(amount)
                    * u128::from(price)
                    * u128::from(c.number("island_manage_price_coefficient").unwrap_or(100))
                    * (100 + u128::from(event_bonus) + u128::from(assistant_bonus))
                    / 10_000,
            )
            .ok()?,
        });
        if food.num > amount {
            trade.rest_list.push(PbTradeFood {
                food_id: food.food_id,
                num: food.num - amount,
            });
        }
    }
    let mut power = vec![];
    for post in &req.post_list {
        let entry = trade
            .post_list
            .iter_mut()
            .find(|x| x.post_id == post.post_id)?;
        entry.ship_id = post.ship_id;
        if post.ship_id != 0 {
            let ship = public
                .ship_sys
                .ship_list
                .iter_mut()
                .find(|x| x.id == post.ship_id && x.work_place.r#type == 0)?;
            ship.work_place = PbShipWorkPlace {
                r#type: 3,
                place: req.trade_id,
            };
            power.push(PbIslandShipPower {
                ship_id: ship.id,
                power: ship.power,
            });
        }
    }
    trade.end_time = now.saturating_add(config.opening_time);
    trade.speed_time = 0;
    let result = trade.clone();
    if let Some(entry) = public
        .trade_sys
        .today_num
        .iter_mut()
        .find(|x| x.trade_id == req.trade_id)
    {
        entry.num += 1;
    } else {
        public.trade_sys.today_num.push(PbTradeNum {
            trade_id: req.trade_id,
            num: 1,
        });
    }
    public
        .trade_sys
        .presell_list
        .retain(|x| x.trade_id != req.trade_id);
    let mut presell = req.presell.clone();
    presell.trade_id = req.trade_id;
    public.trade_sys.presell_list.push(presell);
    Some((result, power))
}
pub fn open_route(ctx: &Ctx<'_>, commander: Commander, req: Cs21418) -> Option<Sc21419> {
    let result = transaction(ctx, commander, |s, c, n| open(s, c, n, &req))?;
    Some(match result {
        Ok((trade_data, ship_power)) => Sc21419 {
            result: 0,
            trade_data,
            ship_power,
        },
        Err(_) => Sc21419 {
            result: 1,
            trade_data: PbIslandTrade::default(),
            ship_power: vec![],
        },
    })
}
fn close(
    s: &mut Sc21201,
    c: &IslandConfig,
    now: u32,
    id: u32,
) -> Option<(Vec<Dropinfo>, u32, u32)> {
    let trades = &mut s.island.public_data.trade_sys;
    let trade = trades
        .trade_list
        .iter_mut()
        .find(|x| x.id == id && x.end_time > 0 && x.end_time <= now.saturating_add(x.speed_time))?;
    let items = &mut s.island.private_data.as_mut()?.item_list;
    let money = trade.sell_list.iter().map(|x| x.sell_money).sum();
    let bonus = if trades.today_trade == id {
        trade
            .sell_list
            .iter()
            .map(|food| {
                let base = c
                    .items
                    .get(&food.food_id)
                    .map_or(0, |item| item.order_price)
                    * c.number("island_manage_price_coefficient").unwrap_or(100)
                    / 100
                    * food.num;
                let percent = trades
                    .effect
                    .iter()
                    .find(|x| x.food_id == food.food_id)
                    .map_or(0, |x| x.add_per);
                base * percent / 100
            })
            .sum()
    } else {
        0
    };
    let mut drops = vec![];
    drop_item(items, 1, money, &mut drops);
    for food in &trade.rest_list {
        drop_item(items, food.food_id, food.num, &mut drops);
    }
    trade.total_sell += money;
    if c.manage_ranks.get(&trade.lv).is_some_and(|rank| {
        rank.level_up_exp
            .iter()
            .any(|x| x[0] == id && x[1] > 0 && trade.total_sell >= x[1])
    }) && c.manage_ranks.contains_key(&(trade.lv + 1))
    {
        trade.lv += 1;
    }
    trade.sell_list.clear();
    trade.rest_list.clear();
    for post in &mut trade.post_list {
        if let Some(ship) = s
            .island
            .public_data
            .ship_sys
            .ship_list
            .iter_mut()
            .find(|x| x.id == post.ship_id && x.work_place.r#type == 3 && x.work_place.place == id)
        {
            ship.work_place = PbShipWorkPlace::default();
        }
        post.ship_id = 0;
    }
    trade.end_time = 0;
    trade.speed_time = 0;
    trades.presell_list.retain(|x| x.trade_id != id);
    Some((
        drops,
        if trades.today_trade == id {
            trades.today_event
        } else {
            0
        },
        bonus,
    ))
}
pub fn close_route(ctx: &Ctx<'_>, commander: Commander, req: Cs21420) -> Option<Sc21421> {
    let result = transaction(ctx, commander, |s, c, n| close(s, c, n, req.trade_id))?;
    Some(match result {
        Ok((drop_list, event_id, event_add)) => Sc21421 {
            result: 0,
            drop_list,
            event_add,
            event_id,
        },
        Err(_) => Sc21421 {
            result: 1,
            drop_list: vec![],
            event_add: 0,
            event_id: 0,
        },
    })
}
fn ticket(s: &mut Sc21201, c: &IslandConfig, now: u32, req: &Cs21423) -> Option<()> {
    let private = s.island.private_data.as_mut()?;
    if req.tickets.is_empty() {
        return None;
    }
    let mut seconds: u32 = 0;
    for requested in &req.tickets {
        if requested.num == 0 || (requested.key.end_time != 0 && requested.key.end_time <= now) {
            return None;
        }
        let owned = private
            .speed_tickets
            .iter_mut()
            .find(|x| x.key == requested.key)?;
        owned.num = owned.num.checked_sub(requested.num)?;
        seconds += c.task_tickets.get(&requested.key.speed_id)?.speedup_time * requested.num;
    }
    private.speed_tickets.retain(|x| x.num > 0);
    let orders = &mut private.order_system;
    match req.r#type {
        1 => {
            let slot = orders
                .slot_list
                .iter_mut()
                .find(|x| x.id == req.target_id && x.submit_time > now)?;
            slot.submit_time = slot.submit_time.saturating_sub(seconds);
        }
        2 => {
            let slot = orders
                .ship_slot_list
                .iter_mut()
                .find(|x| x.id == req.target_id && x.state == 2 && x.get_time > now)?;
            slot.get_time = slot.get_time.saturating_sub(seconds);
        }
        3 => {
            let trade = s
                .island
                .public_data
                .trade_sys
                .trade_list
                .iter_mut()
                .find(|x| x.id == req.target_id && x.end_time > now.saturating_add(x.speed_time))?;
            trade.speed_time += seconds;
        }
        5 => {
            if orders.ship_refresh <= now {
                return None;
            }
            orders.ship_refresh = orders.ship_refresh.saturating_sub(seconds);
        }
        _ => return None,
    }
    Some(())
}
pub fn ticket_route(ctx: &Ctx<'_>, commander: Commander, req: Cs21423) -> Option<Sc21424> {
    let result = transaction(ctx, commander, |s, c, n| ticket(s, c, n, &req))?;
    Some(Sc21424 {
        result: u32::from(result.is_err()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_load_open_speed_and_close_survive_snapshot() {
        let path = std::env::temp_dir().join(format!("shokaku-manage-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("island_item_data_template.json"), r#"{"10":{"type":1,"group_max":999,"rarity":1,"order_price":100},"11":{"type":1,"group_max":999,"rarity":1,"order_price":20}}"#).unwrap();
        std::fs::write(path.join("island_manage_restaurant.json"), r#"{"601":{"ability_id":77,"assistant_slot":[5],"opening_time":100,"opening_number":1,"item_id":[[11,1]]}}"#).unwrap();
        std::fs::write(
            path.join("island_manage_assistant.json"),
            r#"{"5":{"unlock_type":0}}"#,
        )
        .unwrap();
        std::fs::write(
            path.join("island_speedup_ticket.json"),
            r#"{"1":{"expiration_type":0,"duration":0,"expiration_time":[],"speedup_time":100}}"#,
        )
        .unwrap();
        let c = IslandConfig::load(&path).unwrap();
        let mut s = crate::island::snapshot::initial(7, None);
        s.island.public_data.ability_list.push(77);
        refresh(&mut s, &c);
        let private = s.island.private_data.as_mut().unwrap();
        private.item_list = vec![
            PbIslandItem { id: 10, num: 2 },
            PbIslandItem { id: 11, num: 5 },
        ];
        private
            .order_system
            .ship_slot_list
            .push(PbIslandOrderShipSlot {
                id: 301,
                state: 1,
                load_time: 30,
                cost: vec![PbIslandOrderShipLoad {
                    id: 10,
                    num: 2,
                    state: 0,
                }],
                ..Default::default()
            });
        private.speed_tickets.push(PbSpeedupTicket {
            key: PbSpeedupKey {
                speed_id: 1,
                end_time: 0,
            },
            num: 1,
        });
        let (time, drops) = load(
            &mut s,
            &c,
            100,
            &Cs21416 {
                ship_slot_id: 301,
                item_id: vec![10],
            },
        )
        .unwrap();
        assert_eq!((time, drops[0].number), (130, 50));
        let req = Cs21418 {
            trade_id: 601,
            post_list: vec![],
            food_list: vec![PbTradeFood {
                food_id: 11,
                num: 5,
            }],
            presell: PbTradePresell {
                sell_num_min: 3,
                sell_num_max: 3,
                ..Default::default()
            },
        };
        let (trade, _) = open(&mut s, &c, 100, &req).unwrap();
        assert_eq!(
            (
                trade.end_time,
                trade.sell_list[0].sell_money,
                trade.rest_list[0].num
            ),
            (200, 60, 2)
        );
        ticket(
            &mut s,
            &c,
            100,
            &Cs21423 {
                r#type: 3,
                target_id: 601,
                tickets: vec![PbSpeedupTicket {
                    key: PbSpeedupKey {
                        speed_id: 1,
                        end_time: 0,
                    },
                    num: 1,
                }],
            },
        )
        .unwrap();
        let mut restored = Sc21201::decode(s.encode_to_vec().as_slice()).unwrap();
        let (drops, _, _) = close(&mut restored, &c, 100, 601).unwrap();
        assert_eq!(
            drops.iter().map(|x| (x.id, x.number)).collect::<Vec<_>>(),
            vec![(1, 60), (11, 2)]
        );
        assert_eq!(
            restored.island.public_data.trade_sys.trade_list[0].end_time,
            0
        );
        assert!(
            restored
                .island
                .private_data
                .unwrap()
                .speed_tickets
                .is_empty()
        );
        std::fs::remove_dir_all(path).unwrap();
    }
}
