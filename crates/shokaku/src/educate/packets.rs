use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::store::StoreError,
    proto::{
        ChildDrop, ChildInfo, ChildItem, ChildPolaroid, ChildShopData, ChildShopGoods,
        ChildSiteOption, Cs27031, Cs27033, Cs27035, Cs27037, Cs27039, Cs27041, Cs27043, Cs27045,
        Cs27047, Cs27049, Sc27032, Sc27034, Sc27036, Sc27038, Sc27040, Sc27042, Sc27044, Sc27046,
        Sc27048, Sc27050,
    },
};
use prost::Message;

const INVALID: u32 = 1;
const MIN_NAME_WIDTH: usize = 4;
const MAX_NAME_WIDTH: usize = 14;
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
const EXTRA_ATTR_AMOUNT: u32 = 5;
const COLLECTION_ENDING: u32 = 1;
const COLLECTION_MEMORY: u32 = 2;
const COLLECTION_POLAROID: u32 = 3;
const ENDING_IDS: &[u32] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
const MEMORY_IDS: &[u32] = &[
    101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119,
    120, 121, 122, 123, 124, 125,
];
const COLLECTION_PRICE_RULES: &[(u32, u32, u32, u32)] = &[
    (COLLECTION_ENDING, 2000, 0, 2000),
    (COLLECTION_MEMORY, 2000, 0, 2000),
    (COLLECTION_POLAROID, 1000, 0, 1000),
];
const POLAROID_GROUPS: &[(u32, &[u32])] = &[
    (101, &[1, 2]),
    (102, &[3, 4]),
    (103, &[5, 6, 7]),
    (104, &[8, 9, 10]),
    (105, &[11, 12, 13]),
    (106, &[14]),
    (107, &[15]),
    (108, &[16, 17, 18]),
    (109, &[19, 20]),
    (110, &[21, 22]),
    (111, &[23, 24, 25]),
    (112, &[26, 27]),
    (113, &[28, 29, 30]),
    (114, &[31, 32, 33]),
    (115, &[34, 35, 36]),
    (116, &[37, 38]),
    (117, &[39, 40, 41, 42, 43]),
    (118, &[44]),
    (119, &[45]),
    (120, &[46]),
    (121, &[47, 48, 49]),
    (122, &[50]),
    (123, &[51, 52, 53]),
    (124, &[54, 55, 56]),
    (125, &[57, 58, 59]),
    (126, &[60, 61, 62]),
    (127, &[63, 64]),
    (128, &[65, 66, 67, 68, 69]),
    (129, &[70, 71, 72, 73, 74, 75]),
    (130, &[76, 77, 78, 79, 80]),
    (131, &[81, 82, 83, 84, 85]),
    (132, &[86, 87]),
    (133, &[88, 89, 90]),
    (134, &[91, 92, 93]),
    (135, &[94, 95, 96]),
    (136, &[97]),
    (137, &[98, 99, 100]),
    (138, &[101, 102, 103]),
    (139, &[104]),
    (140, &[105]),
    (141, &[106]),
    (142, &[107]),
    (143, &[108, 109, 110]),
    (144, &[111, 112, 113, 114, 115]),
    (145, &[116, 117]),
    (146, &[118, 119]),
    (147, &[120, 121, 122]),
    (148, &[123]),
    (149, &[124, 125]),
    (150, &[126, 127, 128]),
    (151, &[129]),
    (152, &[130]),
    (153, &[131]),
    (154, &[132]),
    (155, &[133]),
    (156, &[134]),
    (157, &[135]),
    (158, &[136]),
    (159, &[137, 138, 139]),
    (160, &[140, 141, 142, 143]),
    (161, &[144, 145, 146]),
    (162, &[147, 148, 149]),
    (163, &[150, 151, 152]),
    (164, &[153, 154, 155]),
    (165, &[156]),
    (166, &[157, 158, 159]),
    (167, &[160]),
    (168, &[161]),
    (169, &[162, 163, 164]),
    (170, &[165, 166, 167]),
];
const RANDOM_SITE_OPTION_GROUPS: &[(u32, &[&[u32]])] = &[
    (
        131,
        &[
            &[1314, 1315, 1316, 1317, 1318, 1319, 1320],
            &[13142, 13152, 13162, 13172, 13182, 13192, 13202],
        ],
    ),
    (
        141,
        &[
            &[1414, 1415, 1416, 1417, 1418, 1419, 1420],
            &[14142, 14152, 14162, 14172, 14182, 14192, 14202],
        ],
    ),
];
const TARGET_DROPS: &[(u32, u32)] = &[
    (1, 201),
    (2, 202),
    (3, 203),
    (4, 204),
    (11, 205),
    (12, 206),
    (13, 207),
    (14, 208),
    (21, 209),
    (22, 210),
    (23, 211),
    (24, 212),
    (31, 213),
    (32, 214),
    (33, 215),
    (34, 216),
    (35, 217),
    (36, 218),
    (41, 213),
    (42, 214),
    (43, 215),
    (44, 216),
    (45, 217),
    (46, 218),
    (51, 213),
    (52, 214),
    (53, 215),
    (54, 216),
    (55, 217),
    (56, 218),
];

pub struct SetCallName;
impl Packet for SetCallName {
    const REQUEST: u16 = 27031;
    const RESPONSE: u16 = 27032;
    type Request = Cs27031;
    type Response = Sc27032;
}

pub struct Shopping;
impl Packet for Shopping {
    const REQUEST: u16 = 27033;
    const RESPONSE: u16 = 27034;
    type Request = Cs27033;
    type Response = Sc27034;
}

pub struct GetTargetAward;
impl Packet for GetTargetAward {
    const REQUEST: u16 = 27035;
    const RESPONSE: u16 = 27036;
    type Request = Cs27035;
    type Response = Sc27036;
}

pub struct AddTaskProgress;
impl Packet for AddTaskProgress {
    const REQUEST: u16 = 27037;
    const RESPONSE: u16 = 27038;
    type Request = Cs27037;
    type Response = Sc27038;
}

pub struct AddExtraAttr;
impl Packet for AddExtraAttr {
    const REQUEST: u16 = 27039;
    const RESPONSE: u16 = 27040;
    type Request = Cs27039;
    type Response = Sc27040;
}

pub struct ChangeCharacter;
impl Packet for ChangeCharacter {
    const REQUEST: u16 = 27041;
    const RESPONSE: u16 = 27042;
    type Request = Cs27041;
    type Response = Sc27042;
}

pub struct GetShopData;
impl Packet for GetShopData {
    const REQUEST: u16 = 27043;
    const RESPONSE: u16 = 27044;
    type Request = Cs27043;
    type Response = Sc27044;
}

pub struct GetRandomOptions;
impl Packet for GetRandomOptions {
    const REQUEST: u16 = 27045;
    const RESPONSE: u16 = 27046;
    type Request = Cs27045;
    type Response = Sc27046;
}

pub struct Refresh;
impl Packet for Refresh {
    const REQUEST: u16 = 27047;
    const RESPONSE: u16 = 27048;
    type Request = Cs27047;
    type Response = Sc27048;
}

pub struct BuyCollect;
impl Packet for BuyCollect {
    const REQUEST: u16 = 27049;
    const RESPONSE: u16 = 27050;
    type Request = Cs27049;
    type Response = Sc27050;
}

pub fn refresh(ctx: &Ctx<'_>, commander: Commander, request: Cs27047) -> Option<Sc27048> {
    if request.r#type != 1 {
        return Some(Sc27048 { result: INVALID });
    }
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        super::lifecycle::restart_run(document, false)
    })?;
    Some(Sc27048 {
        result: store_result(result),
    })
}

pub fn buy_collect(ctx: &Ctx<'_>, commander: Commander, request: Cs27049) -> Option<Sc27050> {
    let snapshot = ctx.snapshot?;
    let inventory = crate::inventory::ledger::Inventory::from_login(
        snapshot.payload(11003)?,
        snapshot.payload(15001)?,
    )?;
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let mut child = decode_child(document.educate.as_deref())?;
        if child.new_game_plus_count <= 1 {
            return Err(INVALID);
        }
        let Some((_, base_price, add_price, max_price)) = COLLECTION_PRICE_RULES
            .iter()
            .find(|(collection_type, _, _, _)| *collection_type == request.r#type)
        else {
            return Err(INVALID);
        };
        let (count, price) = match request.r#type {
            COLLECTION_ENDING if ENDING_IDS.contains(&request.ids) => {
                if child.realized_wish.contains(&request.ids)
                    || document
                        .educate_endings
                        .as_ref()
                        .is_some_and(|endings| endings.unlocked.contains(&request.ids))
                {
                    return Err(INVALID);
                }
                let count = child.ending_buy_count;
                (count, *base_price)
            }
            COLLECTION_MEMORY if MEMORY_IDS.contains(&request.ids) => {
                if child.memorys.contains(&request.ids) {
                    return Err(INVALID);
                }
                let count = child.memory_buy_count;
                (count, *base_price)
            }
            COLLECTION_POLAROID => {
                if !POLAROID_GROUPS
                    .iter()
                    .any(|(_, ids)| ids.contains(&request.ids))
                {
                    return Err(INVALID);
                }
                if child
                    .polaroids
                    .iter()
                    .any(|polaroid| polaroid.id == request.ids)
                {
                    return Err(INVALID);
                }
                let count = child.polaroid_buy_count;
                (count, *base_price)
            }
            _ => return Err(INVALID),
        };
        let price = price
            .saturating_add(count.saturating_mul(*add_price))
            .min(*max_price);
        let ledger = document.inventory.clone().unwrap_or_default();
        let ledger = inventory
            .spend(
                &ledger,
                &[crate::inventory::ledger::Cost {
                    kind: crate::inventory::ledger::DropKind::Resource,
                    id: 1,
                    count: u64::from(price),
                }],
            )
            .map_err(|_| INVALID)?;
        match request.r#type {
            COLLECTION_ENDING => {
                super::preserve_legacy_endings(document, std::mem::take(&mut child.realized_wish));
                document
                    .educate_endings
                    .get_or_insert_with(Default::default)
                    .unlocked
                    .insert(request.ids);
                child.ending_buy_count = child.ending_buy_count.saturating_add(1);
            }
            COLLECTION_MEMORY => {
                child.memorys.push(request.ids);
                child.memory_buy_count = child.memory_buy_count.saturating_add(1);
            }
            COLLECTION_POLAROID => {
                let ids = POLAROID_GROUPS
                    .iter()
                    .find(|(_, ids)| ids.contains(&request.ids))
                    .map(|(_, ids)| *ids)
                    .ok_or(INVALID)?;
                let existing_ids = child
                    .polaroids
                    .iter()
                    .map(|polaroid| polaroid.id)
                    .collect::<Vec<_>>();
                child
                    .polaroids
                    .extend(
                        ids.iter()
                            .filter(|id| !existing_ids.contains(id))
                            .map(|id| ChildPolaroid {
                                id: *id,
                                time: child.cur_time.clone(),
                            }),
                    );
                child.polaroid_buy_count = child.polaroid_buy_count.saturating_add(1);
            }
            _ => return Err(INVALID),
        }
        document.educate = Some(child.encode_to_vec());
        document.inventory = Some(ledger);
        Ok(())
    })?;
    Some(Sc27050 {
        result: store_result(result),
    })
}

pub fn set_call_name(ctx: &Ctx<'_>, commander: Commander, request: Cs27031) -> Option<Sc27032> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let mut child = decode_child(document.educate.as_deref())?;
        let width: usize = request
            .name
            .chars()
            .map(|c| if c.is_ascii() { 1 } else { 2 })
            .sum();
        if !(MIN_NAME_WIDTH..=MAX_NAME_WIDTH).contains(&width)
            || request.name.chars().any(char::is_control)
        {
            return Err(INVALID);
        }
        child.user_name = request.name;
        document.educate = Some(child.encode_to_vec());
        Ok(())
    })?;
    Some(Sc27032 {
        result: store_result(result),
    })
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

pub fn get_target_award(ctx: &Ctx<'_>, commander: Commander, request: Cs27035) -> Option<Sc27036> {
    let mut response = Sc27036 {
        result: INVALID,
        drops: Vec::new(),
    };
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.r#type != 0 {
            return Err(INVALID);
        }
        let mut child = decode_child(document.educate.as_deref())?;
        let Some((_, item_id)) = TARGET_DROPS.iter().find(|(id, _)| *id == child.target) else {
            return Err(INVALID);
        };
        if child.had_target_stage_award != 0 {
            return Err(INVALID);
        }
        child.had_target_stage_award = 1;
        let drop = ChildDrop {
            r#type: 3,
            id: *item_id,
            number: 1,
        };
        if let Some(item) = ctx
            .gamedata
            .and_then(|data| data.world_config("child_item", *item_id))
        {
            for effect in super::actions::configured_drops(&item["display"]).ok_or(INVALID)? {
                super::actions::apply_drop(&mut child, &effect);
            }
        }
        add_item(&mut child, *item_id, 1);
        response.drops.push(drop);
        document.educate = Some(child.encode_to_vec());
        Ok(())
    })?;
    response.result = store_result(result);
    if response.result != 0 {
        response.drops.clear();
    }
    Some(response)
}

pub fn add_task_progress(ctx: &Ctx<'_>, commander: Commander, request: Cs27037) -> Option<Sc27038> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if !(1..=3).contains(&request.type_1) {
            return Err(INVALID);
        }
        let mut child = decode_child(document.educate.as_deref())?;
        let mut changed = false;
        for progress in request.progresses {
            if let Some(task) = child
                .tasks
                .iter_mut()
                .find(|task| task.id == progress.task_id)
            {
                task.progress = task.progress.saturating_add(progress.progress);
                changed = true;
            }
        }
        if changed {
            document.educate = Some(child.encode_to_vec());
        }
        Ok(())
    })?;
    Some(Sc27038 {
        result: store_result(result),
    })
}

pub fn add_extra_attr(ctx: &Ctx<'_>, commander: Commander, request: Cs27039) -> Option<Sc27040> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let mut child = decode_child(document.educate.as_deref())?;
        let config = ctx
            .gamedata
            .and_then(|data| data.world_config("child_data", child.tid));
        let allowed = config
            .and_then(|row| row["attr_2_list"].as_array())
            .map_or_else(
                || (201..=203).contains(&request.attr_id),
                |ids| {
                    ids.iter()
                        .any(|id| id.as_u64() == Some(u64::from(request.attr_id)))
                },
            );
        if !allowed {
            return Err(INVALID);
        }
        let amount = config
            .and_then(|row| super::new_rules::field(row, "attr_2_add"))
            .unwrap_or(EXTRA_ATTR_AMOUNT);
        if child.had_adjustment != 0 {
            return Err(INVALID);
        }
        let Some(attr) = child
            .attrs
            .iter_mut()
            .find(|attr| attr.id == request.attr_id)
        else {
            return Err(INVALID);
        };
        attr.val = attr.val.saturating_add(amount);
        child.had_adjustment = 1;
        document.educate = Some(child.encode_to_vec());
        Ok(())
    })?;
    Some(Sc27040 {
        result: store_result(result),
    })
}

pub fn change_character(ctx: &Ctx<'_>, commander: Commander, request: Cs27041) -> Option<Sc27042> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        document.educate_character = Some(request.ending_id);
        Ok(())
    })?;
    Some(Sc27042 {
        result: store_result(result),
    })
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

pub fn get_random_options(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs27045,
) -> Option<Sc27046> {
    let (result, opts) = if request.r#type == 1 {
        let week = ctx
            .player_state
            .and_then(|state| {
                state.read(Some(commander.0), |document| {
                    let bytes = document.educate.as_deref()?;
                    let child = ChildInfo::decode(bytes).ok()?;
                    Some(child.cur_time.month.saturating_mul(53) + child.cur_time.week)
                })
            })
            .flatten()
            .unwrap_or(0);
        (
            0,
            RANDOM_SITE_OPTION_GROUPS
                .iter()
                .map(|(site_id, groups)| ChildSiteOption {
                    site_id: *site_id,
                    option_ids: groups
                        .iter()
                        .enumerate()
                        .map(|(index, group)| {
                            let seed = commander
                                .0
                                .wrapping_add(week.wrapping_mul(31))
                                .wrapping_add(site_id.wrapping_mul(17))
                                .wrapping_add(index as u32);
                            group[(seed as usize) % group.len()]
                        })
                        .collect(),
                })
                .collect(),
        )
    } else {
        (INVALID, Vec::new())
    };
    Some(Sc27046 { result, opts })
}

fn add_item(child: &mut ChildInfo, id: u32, amount: u32) {
    if let Some(item) = child.items.iter_mut().find(|item| item.id == id) {
        item.num = item.num.saturating_add(amount);
    } else {
        child.items.push(ChildItem { id, num: amount });
    }
}

fn decode_child(data: Option<&[u8]>) -> Result<ChildInfo, u32> {
    let bytes = data.ok_or(INVALID)?;
    let child = ChildInfo::decode(bytes).map_err(|_| INVALID)?;
    if !crate::operations::challenge_requests::valid_educate_state(&child.encode_to_vec()) {
        return Err(INVALID);
    }
    Ok(child)
}

fn store_result(result: Result<(), StoreError<u32>>) -> u32 {
    match result {
        Ok(()) => 0,
        Err(StoreError::Rejected(code)) => code,
        Err(StoreError::Persist(_)) => INVALID,
    }
}
