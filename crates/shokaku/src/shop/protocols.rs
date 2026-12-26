use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory, Ledger},
    network::router::{Commander, Ctx, Reply},
    packet::{Packet, Required},
    player::document::SupportShopState,
    proto::Shipinfo,
};
use prost::Message;
use serde_json::Value;
use std::collections::BTreeMap;

const HONOR_MEDAL: u32 = 15001;
const REQUISITION_COST: u32 = 6;
const REQUISITION_MONTHLY_LIMIT: u32 = 999;
const REQUISITION_RESULT_LIMIT: u32 = 30;
const INVALID: u32 = 1;

#[derive(Clone, PartialEq, Message)]
pub struct RequisitionRequest {
    #[prost(uint32, optional, tag = "1")]
    pub cnt: Option<u32>,
}
impl Required for RequisitionRequest {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, Message)]
pub struct RequisitionResponse {
    #[prost(uint32, optional, tag = "1")]
    pub result: Option<u32>,
    #[prost(message, repeated, tag = "2")]
    pub ship_list: Vec<Shipinfo>,
}

#[derive(Clone, PartialEq, Message, serde::Serialize)]
pub struct SkinPreviewRequest {
    #[prost(uint32, optional, tag = "1")]
    pub flag: Option<u32>,
}
impl Required for SkinPreviewRequest {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, Message)]
pub struct SkinPreviewResponse {
    #[prost(uint32, optional, tag = "1")]
    pub ret: Option<u32>,
}

pub struct Requisition;
impl Packet for Requisition {
    const REQUEST: u16 = 16100;
    const RESPONSE: u16 = 16101;
    type Request = RequisitionRequest;
    type Response = RequisitionResponse;
    fn failure_response() -> Option<Self::Response> {
        Some(RequisitionResponse {
            result: Some(1),
            ..Default::default()
        })
    }
}

pub struct SkinPreview;
impl Packet for SkinPreview {
    const REQUEST: u16 = 16203;
    const RESPONSE: u16 = 16204;
    type Request = SkinPreviewRequest;
    type Response = SkinPreviewResponse;
}

pub fn skin_preview(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: SkinPreviewRequest,
) -> Option<SkinPreviewResponse> {
    let valid = matches!(req.flag, Some(0 | 1));
    let recorded = valid
        && (ctx.player_state.is_none()
            || crate::network::tracking_packets::record(
                ctx,
                commander,
                SkinPreview::REQUEST,
                &req,
            ));
    Some(SkinPreviewResponse {
        ret: Some(u32::from(!recorded)),
    })
}

pub fn requisition(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: RequisitionRequest,
) -> Option<RequisitionResponse> {
    let count = req.cnt.unwrap_or_default();
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let now = ctx.clock.unix_seconds();
    let month = server_month(now);
    let requisition_config = data
        .gameset("supports_config")
        .and_then(|entry| entry.description.as_ref())
        .and_then(Value::as_array);
    let cost = requisition_config
        .and_then(|values| values.first())
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(REQUISITION_COST);
    let monthly_limit = requisition_config
        .and_then(|values| values.get(2))
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(REQUISITION_MONTHLY_LIMIT);
    let base = Inventory::starting(snapshot)?;
    let commander_info = crate::proto::Sc11003::decode(snapshot.payload(11003)?).ok()?;
    if count == 0 || count > 10 {
        return Some(RequisitionResponse {
            result: Some(INVALID),
            ship_list: Vec::new(),
        });
    }
    let mut candidates: Vec<u32> = data.requisition_ship_templates().collect();
    candidates.sort_unstable();
    if candidates.is_empty() {
        candidates = data
            .ship_templates()
            .filter(|ship| ship.star.is_some())
            .map(|ship| ship.id)
            .collect();
        candidates.sort_unstable();
    }
    if candidates.is_empty() {
        return Some(RequisitionResponse {
            result: Some(INVALID),
            ship_list: Vec::new(),
        });
    }
    let highest_id = snapshot
        .owned_ship_ids()
        .iter()
        .copied()
        .chain(
            ctx.grant
                .into_iter()
                .flat_map(|grant| grant.ships.iter().map(|ship| ship.id)),
        )
        .max()
        .unwrap_or(0);
    let mut owned_ship_ids = snapshot.owned_ship_ids().clone();
    owned_ship_ids.extend(
        ctx.grant
            .into_iter()
            .flat_map(|grant| grant.ships.iter().map(|ship| ship.id)),
    );
    let ship_bag_max = commander_info.ship_bag_max;
    let response = state.write(Some(commander.0), |doc| {
        let reward_ids: Vec<_> = doc.reward_ships().map(|(id, _)| *id).collect();
        let support = doc
            .support_shop
            .get_or_insert_with(SupportShopState::default);
        let highest_id = highest_id.max(reward_ids.iter().copied().max().unwrap_or(0));
        if support.month != month {
            support.month = month;
            support.requisition_count = 0;
        }
        if support.requisition_count.saturating_add(count) > monthly_limit {
            return Err(REQUISITION_RESULT_LIMIT);
        }
        let mut owned_ship_ids = owned_ship_ids.clone();
        owned_ship_ids.extend(reward_ids.iter().copied());
        if !requisition_fits_dock(owned_ship_ids.len(), count, ship_bag_max) {
            return Err(INVALID);
        }
        let ledger = doc.inventory.get_or_insert_with(Ledger::default);
        let inventory = base.effective(ledger);
        if inventory.balance(DropKind::Item, HONOR_MEDAL) < u64::from(cost) * u64::from(count) {
            return Err(INVALID);
        }
        let spent = base
            .spend(
                ledger,
                &[Cost {
                    kind: DropKind::Item,
                    id: HONOR_MEDAL,
                    count: u64::from(cost) * u64::from(count),
                }],
            )
            .map_err(|_| INVALID)?;
        let mut ships = Vec::new();
        for index in 0..count {
            let candidate = weighted_requisition_candidate(
                data,
                &candidates,
                now.wrapping_add(commander.0).wrapping_add(index),
            );
            let id = highest_id.checked_add(index + 1).ok_or(INVALID)?;
            ships.push(build_ship(data, candidate, id, now).ok_or(INVALID)?);
        }
        *ledger = spent;
        support.requisition_count += count;
        for ship in &ships {
            doc.insert_reward_ship(ship.id, ship.encode_to_vec());
        }
        Ok(ships)
    })?;
    match response {
        Ok(ships) => Some(RequisitionResponse {
            result: Some(0),
            ship_list: ships,
        }),
        Err(crate::player::store::StoreError::Rejected(code)) => Some(RequisitionResponse {
            result: Some(code),
            ship_list: Vec::new(),
        }),
        Err(crate::player::store::StoreError::Persist(_)) => Some(RequisitionResponse {
            result: Some(INVALID),
            ship_list: Vec::new(),
        }),
    }
}

pub fn medal_goods_row(raw: &Value) -> Option<MedalGoods> {
    serde_json::from_value(raw.clone()).ok()
}

fn medal_goods_choices(goods: &MedalGoods) -> &[u32] {
    if goods.goods_type == 2 {
        &goods.goods
    } else {
        &goods.goods[..goods.goods.len().min(1)]
    }
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct MedalGoods {
    #[serde(default)]
    pub group: u32,
    #[serde(default)]
    pub order: u32,
    #[serde(default)]
    pub goods_type: u32,
    #[serde(default)]
    pub goods: Vec<u32>,
    #[serde(default, rename = "type")]
    pub kind: u32,
    #[serde(default)]
    pub num: u32,
    #[serde(default)]
    pub price: u32,
    #[serde(default)]
    pub goods_purchase_limit: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct Selected {
    #[prost(uint32, optional, tag = "1")]
    pub id: Option<u32>,
    #[prost(uint32, optional, tag = "2")]
    pub count: Option<u32>,
}

#[derive(Clone, PartialEq, Message)]
pub struct MedalPurchaseRequest {
    #[prost(uint32, optional, tag = "1")]
    pub flash_time: Option<u32>,
    #[prost(uint32, optional, tag = "2")]
    pub shopid: Option<u32>,
    #[prost(message, repeated, tag = "3")]
    pub selected: Vec<Selected>,
}
impl Required for MedalPurchaseRequest {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, Message)]
pub struct MedalPurchaseResponse {
    #[prost(uint32, optional, tag = "1")]
    pub result: Option<u32>,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<crate::proto::Dropinfo>,
}

pub struct MedalPurchase;
impl Packet for MedalPurchase {
    const REQUEST: u16 = 16108;
    const RESPONSE: u16 = 16109;
    type Request = MedalPurchaseRequest;
    type Response = MedalPurchaseResponse;
    fn failure_response() -> Option<Self::Response> {
        Some(MedalPurchaseResponse {
            result: Some(1),
            ..Default::default()
        })
    }
}

pub fn medal_shop_response(
    ctx: &Ctx<'_>,
    _commander: Commander,
    req: crate::proto::Cs16106,
) -> Option<crate::proto::Sc16107> {
    if req.r#type != 0 {
        return None;
    }
    let data = ctx.gamedata?;
    let goods = data
        .medal_goods()
        .filter_map(|(id, raw)| medal_goods_row(raw).map(|row| (*id, row)))
        .collect::<BTreeMap<_, _>>();
    let purchases = ctx.player_state?.read(Some(_commander.0), |doc| {
        doc.support_shop
            .as_ref()
            .filter(|state| state.month == server_month(ctx.clock.unix_seconds()))
            .map(|state| state.medal_purchases.clone())
            .unwrap_or_default()
    })?;
    let next = next_month(ctx.clock.unix_seconds());
    let good_list = medal_stock(&goods, _commander.0, next)
        .iter()
        .enumerate()
        .map(|(index, id)| crate::proto::GoodsInfo {
            id: *id,
            count: goods[id]
                .goods_purchase_limit
                .saturating_sub(purchases.get(id).copied().unwrap_or_default()),
            index: index as u32 + 1,
        })
        .collect();
    Some(crate::proto::Sc16107 {
        result: 0,
        item_flash_time: next,
        good_list,
    })
}

pub fn medal_purchase(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: MedalPurchaseRequest,
) -> Option<Reply<MedalPurchaseResponse>> {
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let now = ctx.clock.unix_seconds();
    let next = next_month(now);
    let goods_id = req.shopid.unwrap_or_default();
    let flash_time = req.flash_time.unwrap_or_default();
    let Some(raw) = data
        .medal_goods()
        .find_map(|(id, value)| (*id == goods_id).then_some(value))
    else {
        return Some(
            MedalPurchaseResponse {
                result: Some(INVALID),
                drop_list: Vec::new(),
            }
            .into(),
        );
    };
    let Some(goods) = medal_goods_row(raw) else {
        return Some(
            MedalPurchaseResponse {
                result: Some(INVALID),
                drop_list: Vec::new(),
            }
            .into(),
        );
    };
    let all_goods = data
        .medal_goods()
        .filter_map(|(id, value)| medal_goods_row(value).map(|row| (*id, row)))
        .collect::<BTreeMap<_, _>>();
    if !medal_stock(&all_goods, commander.0, next).contains(&goods_id) {
        return Some(
            MedalPurchaseResponse {
                result: Some(INVALID),
                drop_list: Vec::new(),
            }
            .into(),
        );
    }
    let base = Inventory::starting(snapshot)?;
    let highest_ship_id = snapshot
        .owned_ship_ids()
        .iter()
        .copied()
        .chain(
            ctx.grant
                .into_iter()
                .flat_map(|grant| grant.ships.iter().map(|ship| ship.id)),
        )
        .max()
        .unwrap_or(0);
    let result = state.write(Some(commander.0), |doc| {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        let highest_ship_id = roster
            .owned_ids()
            .iter()
            .chain(&doc.retired_ships)
            .chain(&doc.ship_advancement_removed)
            .copied()
            .max()
            .unwrap_or_default()
            .max(highest_ship_id);
        let reward_ids: Vec<_> = doc.reward_ships().map(|(id, _)| *id).collect();
        let support = doc
            .support_shop
            .get_or_insert_with(SupportShopState::default);
        if support.month != server_month(now) {
            support.month = server_month(now);
            support.medal_purchases.clear();
        }
        if flash_time != next || req.selected.is_empty() {
            return Err(INVALID);
        }
        let purchased = support
            .medal_purchases
            .get(&goods_id)
            .copied()
            .unwrap_or_default();
        let remaining = goods.goods_purchase_limit.saturating_sub(purchased);
        let allowed = medal_goods_choices(&goods);
        let mut total = 0u32;
        let mut inventory_drops = Vec::new();
        let mut response_drops = BTreeMap::<(u32, u32), u64>::new();
        let mut new_ships = Vec::new();
        let mut next_ship_id = highest_ship_id.max(reward_ids.iter().copied().max().unwrap_or(0));
        for pick in &req.selected {
            let id = pick.id.unwrap_or_default();
            let count = pick.count.unwrap_or_default();
            if count == 0 || !allowed.contains(&id) {
                return Err(INVALID);
            }
            total = total.checked_add(count).ok_or(INVALID)?;
            if total > remaining {
                return Err(INVALID);
            }
            let reward_count = u64::from(goods.num) * u64::from(count);
            *response_drops.entry((goods.kind, id)).or_default() += reward_count;
            match DropKind::from_lua(goods.kind) {
                DropKind::Resource | DropKind::Item => inventory_drops.push(Drop {
                    kind: DropKind::from_lua(goods.kind),
                    id,
                    count: reward_count,
                }),
                DropKind::Unsupported(4) => {
                    let quantity = u32::try_from(reward_count).map_err(|_| INVALID)?;
                    for _ in 0..quantity {
                        next_ship_id = next_ship_id.checked_add(1).ok_or(INVALID)?;
                        new_ships.push(build_ship(data, id, next_ship_id, now).ok_or(INVALID)?);
                    }
                }
                DropKind::Unsupported(_) => return Err(INVALID),
            }
        }
        let ledger = doc.inventory.get_or_insert_with(Ledger::default);
        let spent = base
            .spend(
                ledger,
                &[Cost {
                    kind: DropKind::Item,
                    id: HONOR_MEDAL,
                    count: u64::from(goods.price) * u64::from(total),
                }],
            )
            .map_err(|_| INVALID)?;
        let granted = base.grant(&spent, &inventory_drops).map_err(|_| INVALID)?;
        *ledger = granted;
        support.medal_purchases.insert(goods_id, purchased + total);
        for ship in &new_ships {
            doc.insert_reward_ship(ship.id, ship.encode_to_vec());
        }
        Ok((
            response_drops
                .into_iter()
                .map(|((kind, id), number)| crate::proto::Dropinfo {
                    r#type: kind,
                    id,
                    number: number as u32,
                })
                .collect::<Vec<_>>(),
            new_ships,
        ))
    })?;
    match result {
        Ok((drop_list, ships)) => Some(medal_purchase_reply(drop_list, ships)),
        Err(crate::player::store::StoreError::Rejected(code)) => Some(
            MedalPurchaseResponse {
                result: Some(code),
                drop_list: Vec::new(),
            }
            .into(),
        ),
        Err(crate::player::store::StoreError::Persist(_)) => Some(
            MedalPurchaseResponse {
                result: Some(INVALID),
                drop_list: Vec::new(),
            }
            .into(),
        ),
    }
}

fn medal_purchase_reply(
    drop_list: Vec<crate::proto::Dropinfo>,
    ships: Vec<Shipinfo>,
) -> Reply<MedalPurchaseResponse> {
    let reply = Reply::from(MedalPurchaseResponse {
        result: Some(0),
        drop_list,
    });
    if ships.is_empty() {
        reply
    } else {
        reply.with_push(12042, &crate::proto::Sc12042 { ship_list: ships })
    }
}

pub fn next_month(unix: u32) -> u32 {
    let shifted = unix.saturating_add(9 * 3600);
    let days = (shifted / 86400) as i64;
    let (year, month, _) = civil_from_days(days);
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    days_from_civil(next_year, next_month, 1)
        .saturating_mul(86400)
        .saturating_sub(9 * 3600) as u32
}

fn medal_stock(goods: &BTreeMap<u32, MedalGoods>, commander: u32, next: u32) -> Vec<u32> {
    let mut newest = BTreeMap::<u32, u32>::new();
    for row in goods.values() {
        newest
            .entry(row.order)
            .and_modify(|group| *group = (*group).max(row.group))
            .or_insert(row.group);
    }
    let mut rows = BTreeMap::<u32, Vec<u32>>::new();
    for (&id, row) in goods {
        if newest.get(&row.order) == Some(&row.group) {
            rows.entry(row.group).or_default().push(id);
        }
    }
    let mut groups = rows.into_iter().collect::<Vec<_>>();
    groups.sort_by_key(|(group, _)| std::cmp::Reverse(*group));
    let mut seed = commander ^ next.rotate_left(13);
    groups
        .into_iter()
        .filter_map(|(_, mut ids)| {
            ids.sort_unstable();
            if ids.is_empty() {
                return None;
            }
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            Some(ids[(seed as usize) % ids.len()])
        })
        .collect()
}

fn server_month(unix: u32) -> u32 {
    let days = ((unix.saturating_add(9 * 3600)) / 86400) as i64;
    let (year, month, _) = civil_from_days(days);
    year as u32 * 12 + month
}

fn weighted_requisition_candidate(
    data: &crate::player::gamedata::GameData,
    candidates: &[u32],
    seed: u32,
) -> u32 {
    let weights = data
        .gameset("supports_config")
        .and_then(|entry| entry.description.as_ref())
        .and_then(Value::as_array)
        .and_then(|values| values.get(1))
        .and_then(Value::as_array);
    let mut rarity = Vec::<(u32, u32)>::new();
    if let Some(weights) = weights {
        for weight in weights {
            if let Some(pair) = weight.as_array()
                && let (Some(r), Some(w)) = (
                    pair.first().and_then(Value::as_u64),
                    pair.get(1).and_then(Value::as_u64),
                )
            {
                rarity.push((r as u32, w as u32));
            }
        }
    }
    let mut pools = BTreeMap::<u32, Vec<u32>>::new();
    for id in candidates {
        if let Some(row) = data.ship_statistics(*id) {
            pools
                .entry(row.rarity.unwrap_or_default())
                .or_default()
                .push(*id);
        }
    }
    let total: u32 = rarity
        .iter()
        .filter(|(r, w)| *w > 0 && pools.get(r).is_some_and(|p| !p.is_empty()))
        .map(|(_, w)| *w)
        .sum();
    if total > 0 {
        let mut pick = seed % total;
        for (rarity, weight) in rarity {
            let Some(ships) = pools.get(&rarity).filter(|ships| !ships.is_empty()) else {
                continue;
            };
            if pick < weight {
                return ships[(seed as usize / total as usize) % ships.len()];
            }
            pick -= weight;
        }
    }
    candidates[(seed as usize) % candidates.len()]
}

pub(crate) fn build_ship(
    data: &crate::player::gamedata::GameData,
    template_id: u32,
    id: u32,
    now: u32,
) -> Option<Shipinfo> {
    if id == 0 {
        return None;
    }
    let template = data.ship_template(template_id)?;
    let mut config = crate::ship::grant::GrantConfig::default();
    config.ships.mode = crate::ship::grant::ShipMode::Groups;
    config.ships.groups = vec![template.group_type];
    config.level = crate::ship::grant::Maximum::Value(1);
    config.intimacy = crate::ship::grant::Maximum::Value(crate::ship::grant::NEW_SHIP_INTIMACY);
    config.oath = false;
    config.retrofit = crate::ship::grant::Retrofit::None;
    config.strength = crate::ship::grant::Retrofit::None;
    config.create_time = now;
    let mut ship = crate::ship::grant::build_one(data, &config, template_id)
        .ok()?
        .ships
        .into_iter()
        .find(|ship| ship.template_id == template_id)?;
    ship.id = id;
    Some(ship)
}

fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let z = days_since_epoch + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    (year, month as u32, day as u32)
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let month = month as i64;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn requisition_fits_dock(owned: usize, requested: u32, capacity: u32) -> bool {
    owned.saturating_add(requested as usize) <= capacity as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn medal_ship_purchase_pushes_the_created_dock_entry() {
        let ship = Shipinfo {
            id: 123,
            template_id: 105011,
            ..Default::default()
        };
        let award = crate::proto::Dropinfo {
            r#type: 4,
            id: 105011,
            number: 1,
        };
        let reply = medal_purchase_reply(vec![award], vec![ship.clone()]);
        assert_eq!(reply.response.result, Some(0));
        assert_eq!(reply.response.drop_list[0].id, ship.template_id);
        assert_eq!(reply.pushes.len(), 1);
        assert_eq!(reply.pushes[0].packet_id, 12042);
        assert_eq!(
            crate::proto::Sc12042::decode(reply.pushes[0].payload.as_slice())
                .unwrap()
                .ship_list,
            [ship]
        );
        assert!(
            medal_purchase_reply(Vec::new(), Vec::new())
                .pushes
                .is_empty()
        );
    }

    #[test]
    fn requisition_and_skin_preview_messages_use_the_lua_wire_fields() {
        let request = RequisitionRequest { cnt: Some(3) };
        assert_eq!(
            RequisitionRequest::decode(request.encode_to_vec().as_slice()).unwrap(),
            request
        );
        let toggle = SkinPreviewRequest { flag: Some(1) };
        assert_eq!(
            SkinPreviewRequest::decode(toggle.encode_to_vec().as_slice()).unwrap(),
            toggle
        );
        assert_eq!(
            skin_preview(
                &crate::network::router::Ctx {
                    player_state: None,
                    grant: None,
                    snapshot: None,
                    gamedata: None,
                    clock: &crate::network::router::FixedClock(0)
                },
                Commander(1),
                toggle
            )
            .unwrap()
            .ret,
            Some(0)
        );
    }

    #[test]
    fn skin_preview_close_toggle_is_acknowledged_without_player_state() {
        let response = skin_preview(
            &crate::network::router::Ctx {
                player_state: None,
                grant: None,
                snapshot: None,
                gamedata: None,
                clock: &crate::network::router::FixedClock(0),
            },
            Commander(1),
            SkinPreviewRequest { flag: Some(0) },
        )
        .unwrap();

        assert_eq!(response.ret, Some(0));
    }

    #[test]
    fn medal_shop_stock_is_stable_and_uses_the_newest_group_for_each_slot() {
        let goods = BTreeMap::from([
            (
                1,
                MedalGoods {
                    group: 10,
                    order: 1,
                    ..MedalGoods::default()
                },
            ),
            (
                2,
                MedalGoods {
                    group: 11,
                    order: 1,
                    ..MedalGoods::default()
                },
            ),
            (
                3,
                MedalGoods {
                    group: 11,
                    order: 1,
                    ..MedalGoods::default()
                },
            ),
            (
                4,
                MedalGoods {
                    group: 20,
                    order: 2,
                    ..MedalGoods::default()
                },
            ),
        ]);
        let stock = medal_stock(&goods, 22, 1_800_000_000);
        assert_eq!(stock.len(), 2);
        assert!(!stock.contains(&1));
        assert_eq!(stock, medal_stock(&goods, 22, 1_800_000_000));
    }

    #[test]
    fn medal_goods_selection_matches_the_client_purchase_panel() {
        let selectable = MedalGoods {
            goods_type: 2,
            goods: vec![101, 102, 103],
            ..MedalGoods::default()
        };
        assert_eq!(medal_goods_choices(&selectable), &[101, 102, 103]);

        let fixed = MedalGoods {
            goods_type: 1,
            goods: vec![201, 202],
            ..MedalGoods::default()
        };
        assert_eq!(medal_goods_choices(&fixed), &[201]);
        assert_eq!(medal_goods_choices(&MedalGoods::default()), &[] as &[u32]);
    }

    #[test]
    fn monthly_refresh_uses_the_japanese_server_calendar() {
        let now = days_from_civil(2026, 1, 31) as u32 * 86400 + 10 * 3600;
        let next = next_month(now);
        assert_eq!(server_month(next), server_month(now) + 1);
        assert_eq!(civil_from_days(((next + 9 * 3600) / 86400) as i64).1, 2);
    }

    #[test]
    fn requisition_respects_the_ship_dock_capacity() {
        assert!(requisition_fits_dock(4, 3, 7));
        assert!(!requisition_fits_dock(5, 3, 7));
    }

    #[test]
    #[ignore = "needs SHOKAKU_TEST_GAMEDATA"]
    fn requisition_can_assign_an_instance_id_below_the_ship_group_id() {
        let path =
            std::env::var_os("SHOKAKU_TEST_GAMEDATA").expect("SHOKAKU_TEST_GAMEDATA is not set");
        let data = crate::player::gamedata::GameData::load(std::path::Path::new(&path)).unwrap();
        let id = 3427;
        let template_id = data
            .requisition_ship_templates()
            .find(|&candidate| data.ship_template(candidate).unwrap().group_type > id)
            .unwrap();
        let ship = build_ship(&data, template_id, id, 1).unwrap();
        assert_eq!((ship.id, ship.template_id), (id, template_id));
    }
}
