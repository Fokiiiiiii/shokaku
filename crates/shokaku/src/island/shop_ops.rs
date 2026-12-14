use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory, Ledger},
    network::router::{Commander, Ctx, Reply},
    proto::*,
};
use prost::Message;
use serde_json::Value;

pub struct Convert;
impl crate::packet::Packet for Convert {
    const REQUEST: u16 = 21014;
    const RESPONSE: u16 = 21015;
    type Request = Cs21014;
    type Response = Sc21015;
}

pub struct Buy;
impl crate::packet::Packet for Buy {
    const REQUEST: u16 = 21018;
    const RESPONSE: u16 = 21019;
    type Request = Cs21018;
    type Response = Sc21019;
}

pub struct Refresh;
impl crate::packet::Packet for Refresh {
    const REQUEST: u16 = 21020;
    const RESPONSE: u16 = 21021;
    type Request = Cs21020;
    type Response = Sc21021;
}

const ISLAND_ITEM: u32 = 41;

fn take(items: &mut Vec<PbIslandItem>, id: u32, count: u32) -> Option<()> {
    let item = items.iter_mut().find(|item| item.id == id)?;
    item.num = item.num.checked_sub(count)?;
    items.retain(|item| item.num > 0);
    Some(())
}

pub(crate) fn add(items: &mut Vec<PbIslandItem>, id: u32, count: u32) -> Option<()> {
    if let Some(item) = items.iter_mut().find(|item| item.id == id) {
        item.num = item.num.checked_add(count)?;
    } else {
        items.push(PbIslandItem { id, num: count });
    }
    Some(())
}

fn parse_cost(value: &Value) -> Option<[u32; 3]> {
    let values = crate::player::gamedata::value_entries_from(value.clone()).ok()?;
    if values.len() < 3 {
        return None;
    }
    Some([
        u32::try_from(values[0].as_u64()?).ok()?,
        u32::try_from(values[1].as_u64()?).ok()?,
        u32::try_from(values[2].as_u64()?).ok()?,
    ])
}

fn timed(config: &crate::island::config::IslandConfig, id: u32, now: u32, anchor: u32) -> bool {
    config
        .normal_shops
        .get(&id)
        .is_some_and(|shop| shop.exist_time.window(now, anchor).is_some())
}

fn apply_cost(
    snapshot: &mut Sc21201,
    inventory: &Inventory,
    ledger: &Ledger,
    cost: [u32; 3],
) -> Option<Ledger> {
    if cost[0] == ISLAND_ITEM {
        let private = snapshot.island.private_data.as_mut()?;
        take(&mut private.item_list, cost[1], cost[2])?;
        Some(ledger.clone())
    } else {
        inventory
            .spend(
                ledger,
                &[Cost {
                    kind: DropKind::from_lua(cost[0]),
                    id: cost[1],
                    count: u64::from(cost[2]),
                }],
            )
            .ok()
    }
}

fn grant(
    snapshot: &mut Sc21201,
    inventory: &Inventory,
    ledger: &Ledger,
    kind: u32,
    id: u32,
    count: u32,
) -> Option<Ledger> {
    match kind {
        ISLAND_ITEM => {
            add(
                &mut snapshot.island.private_data.as_mut()?.item_list,
                id,
                count,
            )?;
            Some(ledger.clone())
        }
        1 | 2 => inventory
            .grant(
                ledger,
                &[Drop {
                    kind: DropKind::from_lua(kind),
                    id,
                    count: u64::from(count),
                }],
            )
            .ok(),
        _ => None,
    }
}

fn grant_island_goods(
    snapshot: &mut Sc21201,
    config: &super::config::IslandConfig,
    drop: Dropinfo,
    now: u32,
    region: &str,
    drops: &mut Vec<Dropinfo>,
) -> Option<()> {
    let (id, number) = (drop.id, drop.number);
    if id == 0 || number == 0 {
        return None;
    }
    let private = snapshot.island.private_data.as_mut()?;
    let ships = &mut snapshot.island.public_data.ship_sys;
    match drop.r#type {
        44 => {
            config.characters.get(&id)?;
            if !ships.invite_list.contains(&id) {
                ships.invite_list.push(id);
            }
        }
        46 if config.dresses.get(&id)?.belongto == 1 => {
            if !private.user_dress.had_dress.iter().any(|row| row.id == id) {
                private.user_dress.had_dress.push(PbIslandDressUser {
                    id,
                    ..Default::default()
                });
            }
        }
        46 => {
            if let Some(row) = ships.had_dress.iter_mut().find(|row| row.id == id) {
                row.num = row.num.checked_add(number)?;
            } else {
                ships.had_dress.push(PbIslandDressNum {
                    id,
                    num: number,
                    time: now,
                    read: 0,
                });
            }
        }
        47 => {
            let ship_id = config.skins.get(&id)?.ship_group;
            let index = ships
                .skin_list
                .iter()
                .position(|row| row.ship_id == ship_id)
                .unwrap_or_else(|| {
                    ships.skin_list.push(PbIslandShipSkin {
                        ship_id,
                        skin_list: vec![],
                    });
                    ships.skin_list.len() - 1
                });
            let skins = &mut ships.skin_list[index].skin_list;
            if !skins.iter().any(|row| row.id == id) {
                skins.push(PbIslandSkin {
                    id,
                    ..Default::default()
                });
            }
        }
        50 => drops.push(super::tasks::grant_ticket(
            private, config, id, number, now, region,
        )?),
        51 => {
            if !private.action_list.contains(&id) {
                private.action_list.push(id);
            }
        }
        _ => return None,
    }
    drops.push(drop);
    Some(())
}

fn transaction<T>(
    ctx: &Ctx<'_>,
    commander: Commander,
    f: impl FnOnce(
        &mut Sc21201,
        &Inventory,
        Ledger,
        &str,
        u32,
        &mut std::collections::BTreeMap<u32, u32>,
    ) -> Option<(T, Ledger)>,
) -> Option<Result<T, ()>> {
    let login = ctx.snapshot?;
    let inventory = Inventory::starting(login)?;
    ctx.player_state?
        .write(Some(commander.0), |doc| {
            let mut snapshot = match &doc.island {
                Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
                None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
            };
            let ledger = doc.inventory.clone().unwrap_or_default();
            let mut awards = Default::default();
            let (value, ledger) = f(
                &mut snapshot,
                &inventory,
                ledger,
                &doc.region,
                ctx.clock.unix_seconds(),
                &mut awards,
            )
            .ok_or(())?;
            for (id, count) in awards {
                doc.credit_activity(id, count).ok_or(())?;
            }
            let saved = crate::island::snapshot::IslandState {
                snapshot: snapshot.encode_to_vec(),
            };
            if !saved.valid(commander.0) {
                return Err(());
            }
            doc.island = Some(saved);
            doc.inventory = Some(ledger);
            Ok(value)
        })
        .map(|result| result.map_err(|_| ()))
}

pub fn convert(ctx: &Ctx<'_>, commander: Commander, request: Cs21014) -> Option<Sc21015> {
    let config = &ctx.gamedata?.island;
    let result = transaction(ctx, commander, |snapshot, _, ledger, _, _, _| {
        if request.item_list.is_empty() || !matches!(request.r#type, 1 | 2) {
            return None;
        }
        let private = snapshot.island.private_data.as_mut()?;
        let mut points = 0u32;
        for item in &request.item_list {
            let item_config = config.items.get(&item.id)?;
            if item_config.convert != 1 || item.num == 0 {
                return None;
            }
            let source = if request.r#type == 1 {
                &mut private.item_list
            } else {
                &mut private.item_list_cache
            };
            take(source, item.id, item.num)?;
            points = points.checked_add(item_config.pt_num.checked_mul(item.num)?)?;
        }
        private.season.pt = private.season.pt.checked_add(points)?;
        Some((points, ledger))
    })?;
    Some(Sc21015 {
        result: u32::from(result.is_err()),
        item_list: Vec::new(),
    })
}

pub fn buy(ctx: &Ctx<'_>, commander: Commander, request: Cs21018) -> Option<Reply<Sc21019>> {
    let data = ctx.gamedata?;
    let config = &data.island;
    let result = transaction(
        ctx,
        commander,
        |snapshot, inventory, mut ledger, region, now, activity_points| {
            let anchor = crate::island::shop::anchor(region);
            let mut drops = Vec::new();
            let mut book_items = Vec::new();
            if request.goods_list.is_empty() {
                return None;
            }
            for entry in &request.goods_list {
                let shop_id = entry.key;
                let goods_id = entry.value1;
                let count = entry.value2;
                let shop_config = config.shops.get(&shop_id)?;
                let goods_config = config.goods.get(&goods_id)?;
                if config
                    .season()
                    .is_some_and(|(_, season)| season.shop_id.contains(&shop_id))
                    && shop_config.shop_type == 1
                {
                    crate::island::shop::get_shop(config, snapshot, shop_id, now, anchor)?;
                }
                let shop_open = match shop_config.shop_type {
                    1 => config.normal_shops.get(&shop_id).is_some_and(|normal| {
                        normal.exist_time.window(now, anchor).is_some()
                            && normal
                                .unlock
                                .iter()
                                .all(|id| snapshot.island.public_data.ability_list.contains(id))
                    }),
                    2 => snapshot
                        .island
                        .private_data
                        .as_ref()
                        .is_some_and(|private| {
                            private.shop_list.iter().any(|shop| {
                                shop.id == shop_id
                                    && (shop.exist_time == 0 || now < shop.exist_time)
                            })
                        }),
                    _ => false,
                };
                if !shop_config.goods_id.contains(&goods_id)
                    || !shop_open
                    || goods_config.time.window(now, anchor).is_none()
                    || count == 0
                    || goods_config.pay_id != 0
                    || !goods_config
                        .unlock
                        .iter()
                        .all(|id| snapshot.island.public_data.ability_list.contains(id))
                {
                    return None;
                }
                {
                    let private = snapshot.island.private_data.as_mut()?;
                    let shop = private
                        .shop_list
                        .iter_mut()
                        .find(|shop| shop.id == shop_id)?;
                    let bought = shop
                        .goods_list
                        .iter_mut()
                        .find(|item| item.id == goods_id)?;
                    let next = bought.num.checked_add(count)?;
                    if goods_config.limited_num > 0 && next > goods_config.limited_num {
                        return None;
                    }
                    bought.num = next;
                }
                let [kind, id, base_cost] = parse_cost(&goods_config.resource_consume)?;
                let discount = if goods_config
                    .discount_time
                    .as_ref()
                    .is_some_and(|time| time.window(now, anchor).is_some())
                {
                    goods_config.discount.min(100)
                } else {
                    0
                };
                let price = (u64::from(base_cost) * u64::from(count))
                    .checked_mul(u64::from(100 - discount))?
                    .div_ceil(100);
                let price = u32::try_from(price).ok()?;
                ledger = apply_cost(snapshot, inventory, &ledger, [kind, id, price])?;
                for [drop_kind, drop_id, number] in &goods_config.items {
                    let quantity = number.checked_mul(count)?;
                    let drop = Dropinfo {
                        r#type: *drop_kind,
                        id: *drop_id,
                        number: quantity,
                    };
                    if matches!(*drop_kind, 1 | 2 | ISLAND_ITEM) {
                        ledger =
                            grant(snapshot, inventory, &ledger, *drop_kind, *drop_id, quantity)?;
                        if *drop_kind == ISLAND_ITEM {
                            let book = &mut snapshot.island.private_data.as_mut()?.view_book;
                            if let Some(item) =
                                super::book::record_item(book, config, *drop_id, quantity)
                            {
                                add(&mut book_items, item.id, item.num)?;
                            }
                        }
                        drops.push(drop);
                    } else if *drop_kind == 8 && kind == ISLAND_ITEM {
                        let item = data.world_config("item_virtual_data_statistics", *drop_id)?;
                        if item.get("virtual_type")?.as_u64()? != 101 || quantity == 0 {
                            return None;
                        }
                        let activity = u32::try_from(item.get("link_id")?.as_u64()?).ok()?;
                        if activity == 0 {
                            return None;
                        }
                        let points = activity_points.entry(activity).or_default();
                        *points = points.checked_add(quantity)?;
                        drops.push(drop);
                    } else {
                        grant_island_goods(snapshot, config, drop, now, region, &mut drops)?;
                    }
                }
                let private = snapshot.island.private_data.as_mut()?;
                private.season.pt = private
                    .season
                    .pt
                    .checked_add(goods_config.pt_award.checked_mul(count)?)?;
            }
            Some(((drops, book_items), ledger))
        },
    )?;
    Some(match result {
        Ok((drop_list, item_list)) => {
            let reply = Reply::from(Sc21019 {
                result: 0,
                drop_list,
            });
            if item_list.is_empty() {
                reply
            } else {
                reply.with_push(21342, &Sc21342 { item_list })
            }
        }
        Err(()) => Reply::from(Sc21019 {
            result: 1,
            drop_list: Vec::new(),
        }),
    })
}

pub fn refresh(ctx: &Ctx<'_>, commander: Commander, request: Cs21020) -> Option<Sc21021> {
    let config = &ctx.gamedata?.island;
    let result = transaction(
        ctx,
        commander,
        |snapshot, inventory, ledger, region, now, _| {
            let normal = config.normal_shops.get(&request.shop_id)?;
            let shop_config = config.shops.get(&request.shop_id)?;
            if shop_config.shop_type != 1
                || !timed(
                    config,
                    request.shop_id,
                    now,
                    crate::island::shop::anchor(region),
                )
            {
                return None;
            }
            let private = snapshot.island.private_data.as_mut()?;
            let shop = private
                .shop_list
                .iter_mut()
                .find(|shop| shop.id == request.shop_id)?;
            if shop.refresh_count >= normal.refresh_set {
                return None;
            }
            let mut ledger = ledger;
            if normal.refresh_free != 1 || shop.refresh_count > 0 {
                let cost = parse_cost(&normal.refresh_player)?;
                ledger = apply_cost(snapshot, inventory, &ledger, cost)?;
            }
            let shop = snapshot
                .island
                .private_data
                .as_mut()?
                .shop_list
                .iter_mut()
                .find(|shop| shop.id == request.shop_id)?;
            shop.refresh_count += 1;
            shop.goods_list.clear();
            for id in &shop_config.goods_id {
                if config.goods.contains_key(id) {
                    shop.goods_list.push(PbGoods { id: *id, num: 0 });
                }
            }
            Some((shop.clone(), ledger))
        },
    )?;
    Some(match result {
        Ok(shop_info) => Sc21021 {
            result: 0,
            shop_info: Some(shop_info),
        },
        Err(()) => Sc21021 {
            result: 1,
            shop_info: None,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_conversion_consumes_the_selected_inventory_source() {
        let mut regular = vec![PbIslandItem { id: 5, num: 8 }];
        let mut overflow = vec![PbIslandItem { id: 5, num: 4 }];
        take(&mut regular, 5, 3).unwrap();
        take(&mut overflow, 5, 2).unwrap();
        assert_eq!(regular, vec![PbIslandItem { id: 5, num: 5 }]);
        assert_eq!(overflow, vec![PbIslandItem { id: 5, num: 2 }]);
        assert!(take(&mut regular, 5, 6).is_none());
    }
}
