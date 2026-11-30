use super::child_state::{INVALID, decode_child, store_result};
use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{
        ChildDrop, ChildInfo, ChildItem, ChildShopData, ChildShopGoods, Cs27033, Cs27043, Sc27034,
        Sc27044,
    },
};
use prost::Message;

const SHOP_GOODS: &[(u32, u32, u32, u32)] = &[
    (1, 30, 1, 1),
    (2, 15, 2, 1),
    (3, 50, 3, 1),
    (4, 50, 4, 1),
    (5, 50, 5, 1),
    (6, 50, 6, 1),
    (11, 50, 11, 1),
    (12, 50, 12, 1),
    (13, 50, 13, 1),
    (14, 50, 14, 1),
    (15, 80, 15, 1),
    (16, 80, 16, 1),
    (17, 80, 17, 1),
    (21, 20, 21, 1),
    (22, 20, 22, 1),
    (23, 40, 23, 1),
    (24, 40, 24, 1),
    (25, 150, 25, 1),
    (26, 150, 26, 1),
    (31, 20, 31, 1),
    (32, 20, 32, 1),
    (33, 20, 33, 1),
    (34, 40, 34, 1),
    (35, 40, 35, 1),
    (36, 40, 36, 1),
    (41, 90, 41, 1),
    (42, 90, 42, 1),
    (43, 120, 43, 1),
    (44, 150, 44, 1),
    (45, 150, 45, 1),
    (46, 150, 46, 1),
    (47, 150, 47, 1),
    (51, 60, 51, 1),
    (52, 150, 52, 1),
    (53, 60, 53, 1),
    (54, 150, 54, 1),
    (55, 90, 55, 1),
    (56, 90, 56, 1),
];
const SHOP_STOCKS: &[(u32, bool, &[u32])] = &[
    (2, true, &[11, 2, 3, 4, 5]),
    (3, false, &[21, 22, 23, 24, 25, 26]),
    (4, false, &[31, 32, 33]),
    (6, false, &[51, 52, 53, 54, 55, 56]),
    (22, true, &[12, 13, 14, 1]),
    (23, true, &[15, 16, 17, 6]),
    (42, false, &[34, 35, 36, 41, 42]),
    (43, false, &[43, 44, 45, 46, 47]),
];
const SHOP_GOODS_COUNT: u32 = 1;
pub struct Shopping;
impl Packet for Shopping {
    const REQUEST: u16 = 27033;
    const RESPONSE: u16 = 27034;
    type Request = Cs27033;
    type Response = Sc27034;
}
pub struct GetShopData;
impl Packet for GetShopData {
    const REQUEST: u16 = 27043;
    const RESPONSE: u16 = 27044;
    type Request = Cs27043;
    type Response = Sc27044;
}
pub fn shopping(ctx: &Ctx<'_>, commander: Commander, request: Cs27033) -> Option<Sc27034> {
    let mut response = Sc27034 {
        result: INVALID,
        drops: Vec::new(),
    };
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.goods.is_empty() {
            return Err(INVALID);
        }
        let mut child = decode_child(document.educate.as_deref())?;
        let mut stock = shop_stock(&child, request.shop_id).ok_or(INVALID)?;
        let mut purchases = Vec::with_capacity(request.goods.len());
        let mut total_cost = 0u32;
        for requested in &request.goods {
            let Some((_, cost, item_id, buy_num)) =
                SHOP_GOODS.iter().find(|(id, _, _, _)| *id == requested.id)
            else {
                return Err(INVALID);
            };
            if requested.num == 0 {
                return Err(INVALID);
            }
            let remaining = stock
                .goods
                .iter_mut()
                .find(|goods| goods.id == requested.id)
                .ok_or(INVALID)?;
            remaining.num = remaining.num.checked_sub(requested.num).ok_or(INVALID)?;
            total_cost = total_cost.saturating_add(cost.saturating_mul(requested.num));
            purchases.push((
                requested.id,
                requested.num,
                *item_id,
                buy_num.saturating_mul(requested.num),
            ));
        }
        if child.money < total_cost {
            return Err(INVALID);
        }
        child.money -= total_cost;
        for (goods_id, quantity, item_id, amount) in purchases {
            if let Some(item) = child.items.iter_mut().find(|item| item.id == item_id) {
                item.num = item.num.saturating_add(amount);
            } else {
                child.items.push(ChildItem {
                    id: item_id,
                    num: amount,
                });
            }
            response.drops.push(ChildDrop {
                r#type: 3,
                id: item_id,
                number: amount as i32,
            });
            let shop = if let Some(shop) = child
                .shop
                .iter_mut()
                .find(|shop| shop.shop_id == request.shop_id)
            {
                shop
            } else {
                child.shop.push(crate::proto::ChildShopData {
                    shop_id: request.shop_id,
                    goods: Vec::new(),
                });
                child.shop.last_mut().expect("shop inserted")
            };
            if let Some(goods) = shop.goods.iter_mut().find(|goods| goods.id == goods_id) {
                goods.num = goods.num.saturating_add(quantity);
            } else {
                shop.goods.push(crate::proto::ChildShopGoods {
                    id: goods_id,
                    num: quantity,
                });
            }
        }
        document.educate = Some(child.encode_to_vec());
        Ok(())
    })?;
    response.result = store_result(result);
    if response.result != 0 {
        response.drops.clear();
    }
    Some(response)
}
pub fn get_shop_data(ctx: &Ctx<'_>, commander: Commander, request: Cs27043) -> Option<Sc27044> {
    let stock = ctx.player_state?.read(Some(commander.0), |document| {
        let child = decode_child(document.educate.as_deref()).ok()?;
        shop_stock(&child, request.shop_id)
    })?;
    Some(match stock {
        Some(shop_data) => Sc27044 {
            result: 0,
            shop_data,
        },
        None => Sc27044 {
            result: INVALID,
            shop_data: ChildShopData {
                shop_id: request.shop_id,
                goods: Vec::new(),
            },
        },
    })
}

pub(crate) fn shop_stock_for_login(child: &ChildInfo) -> Vec<ChildShopData> {
    SHOP_STOCKS
        .iter()
        .map(|&(id, _, goods)| remaining_stock(child, id, goods))
        .collect()
}

fn shop_stock(child: &ChildInfo, shop_id: u32) -> Option<ChildShopData> {
    let &(_, _, goods) = SHOP_STOCKS.iter().find(|(id, _, _)| *id == shop_id)?;
    Some(remaining_stock(child, shop_id, goods))
}

fn remaining_stock(child: &ChildInfo, shop_id: u32, stock_ids: &[u32]) -> ChildShopData {
    let bought = child.shop.iter().find(|shop| shop.shop_id == shop_id);
    let goods = stock_ids
        .iter()
        .map(|&id| {
            let used = bought
                .and_then(|shop| shop.goods.iter().find(|goods| goods.id == id))
                .map_or(0, |goods| goods.num);
            ChildShopGoods {
                id,
                num: SHOP_GOODS_COUNT.saturating_sub(used),
            }
        })
        .collect();
    ChildShopData { shop_id, goods }
}

pub(super) fn refresh_shop_stock(child: &mut ChildInfo, next: &crate::proto::ChildTime) {
    let week = next
        .month
        .saturating_sub(1)
        .saturating_mul(4)
        .saturating_add(next.week);
    if (9..=60).contains(&week)
        && (child.cur_time.month, child.cur_time.week) != (next.month, next.week)
    {
        child.shop.retain(|shop| {
            !SHOP_STOCKS
                .iter()
                .any(|&(id, weekly, _)| weekly && id == shop.shop_id)
        });
    }
}
