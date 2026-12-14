use super::active_activity::activity;

use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    login::roster::Roster,
    network::router::{Commander, Ctx, Reply},
    player::document::PlayerDocument,
    proto::{self, Activityinfo},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
const TYPE_NEW_SERVER_SHOP: u64 = 83;
const TYPE_BUILD_FREE: u64 = 85;
const TYPE_BLACK_FRIDAY_SHOP: u64 = 120;
const SHOP_FAILURE: u32 = 1;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShopState {
    #[serde(default)]
    bought: BTreeMap<u32, BTreeMap<u32, u32>>,
    #[serde(default)]
    selected: BTreeMap<u32, BTreeMap<u32, Vec<u32>>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) build_tickets: BTreeMap<u32, i64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) virtual_items: BTreeMap<u32, u32>,
}

impl ShopState {
    pub(crate) fn project_tickets(&self, payload: &[u8]) -> Option<Vec<u8>> {
        if self.build_tickets.is_empty() && self.virtual_items.is_empty() {
            return Some(payload.to_vec());
        }
        let mut activities = proto::Sc11200::decode(payload).ok()?;
        for info in &mut activities.activity_list {
            let delta = self
                .build_tickets
                .get(&info.id)
                .copied()
                .unwrap_or_default()
                .checked_add(i64::from(
                    self.virtual_items
                        .get(&info.id)
                        .copied()
                        .unwrap_or_default(),
                ))?;
            if delta != 0 {
                let count = i64::from(info.data1.unwrap_or(0)).saturating_add(delta);
                info.data1 = Some(count.clamp(0, i64::from(u32::MAX)) as u32);
            }
        }
        Some(activities.encode_to_vec())
    }

    fn adjust_tickets(&mut self, info: &Activityinfo, delta: i64) -> Option<()> {
        let next = self
            .build_tickets
            .get(&info.id)
            .copied()
            .unwrap_or(0)
            .checked_add(delta)?;
        let effective = i64::from(info.data1.unwrap_or(0))
            .checked_add(next)?
            .checked_add(i64::from(
                self.virtual_items
                    .get(&info.id)
                    .copied()
                    .unwrap_or_default(),
            ))?;
        u32::try_from(effective).ok()?;
        if next == 0 {
            self.build_tickets.remove(&info.id);
        } else {
            self.build_tickets.insert(info.id, next);
        }
        Some(())
    }

    fn add_virtual_item(&mut self, info: &Activityinfo, count: u32) -> Option<()> {
        let next = self
            .virtual_items
            .get(&info.id)
            .copied()
            .unwrap_or_default()
            .checked_add(count)?;
        let effective = i64::from(info.data1.unwrap_or_default())
            .checked_add(
                self.build_tickets
                    .get(&info.id)
                    .copied()
                    .unwrap_or_default(),
            )?
            .checked_add(i64::from(next))?;
        u32::try_from(effective).ok()?;
        self.virtual_items.insert(info.id, next);
        Some(())
    }
}

pub(crate) fn grant_island_virtual_item(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    item_id: u32,
    count: u32,
) -> Option<()> {
    let data = ctx.gamedata?;
    let item = data.world_config("item_virtual_data_statistics", item_id)?;
    if val(item, "virtual_type") != 101 || count == 0 {
        return None;
    }
    let activity_id = val(item, "link_id");
    if let Some((_, info, _)) = activity(ctx, activity_id) {
        if doc.activity_rows.contains_key(&info.id) {
            return doc.change_activity_amount(info.id, i64::from(count));
        }
        doc.activity_shop_purchases
            .get_or_insert_with(ShopState::default)
            .add_virtual_item(&info, count)?;
    }
    Some(())
}

pub(crate) fn build_ticket_activity(ctx: &Ctx<'_>, pool_id: u32) -> Option<Activityinfo> {
    let data = ctx.gamedata?;
    let activities = proto::Sc11200::decode(ctx.snapshot?.payload(11200)?).ok()?;
    activities.activity_list.into_iter().find(|info| {
        info.stop_time > ctx.clock.unix_seconds()
            && data
                .world_config("activity_template", info.id)
                .is_some_and(|template| {
                    template.get("type").and_then(Value::as_u64) == Some(TYPE_BUILD_FREE)
                        && goods_ids(template).contains(&pool_id)
                })
    })
}

pub(crate) fn spend_build_tickets(
    doc: &mut crate::player::document::PlayerDocument,
    info: &Activityinfo,
    count: u32,
) -> Option<()> {
    if doc.activity_rows.contains_key(&info.id) {
        return doc.change_activity_amount(info.id, -i64::from(count));
    }
    doc.activity_shop_purchases
        .get_or_insert_with(ShopState::default)
        .adjust_tickets(info, -i64::from(count))
}
fn shop_table(kind: u64) -> Option<&'static str> {
    match kind {
        TYPE_NEW_SERVER_SHOP => Some("newserver_shop_template"),
        TYPE_BLACK_FRIDAY_SHOP => Some("blackfriday_shop_template"),
        _ => None,
    }
}

fn array_u32(value: Option<&Value>) -> Vec<u32> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64)
        .filter_map(|n| u32::try_from(n).ok())
        .collect()
}

fn goods_ids(template: &Value) -> Vec<u32> {
    match template.get("config_data") {
        Some(Value::String(value)) => serde_json::from_str::<Value>(value)
            .ok()
            .as_ref()
            .map(|value| array_u32(Some(value)))
            .unwrap_or_default(),
        value => array_u32(value),
    }
}

pub fn shop(ctx: &Ctx<'_>, commander: Commander, req: proto::Cs26041) -> Option<proto::Sc26042> {
    let Some((kind, info, template)) = activity(ctx, req.act_id) else {
        return Some(proto::Sc26042 {
            result: 1,
            start_time: 0,
            stop_time: 0,
            goods: Vec::new(),
        });
    };
    let Some(table_name) = shop_table(kind) else {
        return Some(proto::Sc26042 {
            result: 1,
            start_time: 0,
            stop_time: 0,
            goods: Vec::new(),
        });
    };
    let state = ctx.player_state?;
    let document = state.read(Some(commander.0), Clone::clone)?;
    let start = shop_start_time(template, info.stop_time, &document.region);
    if ctx.clock.unix_seconds() < start {
        return Some(proto::Sc26042 {
            result: SHOP_FAILURE,
            start_time: 0,
            stop_time: 0,
            goods: Vec::new(),
        });
    }
    let purchased = document.activity_shop_purchases.unwrap_or_default();
    let ids = goods_ids(template);
    let mut goods = Vec::new();
    for id in ids {
        if let Some(config) = ctx.gamedata?.world_config(table_name, id) {
            let limit = val(config, "goods_purchase_limit");
            let used = purchased
                .bought
                .get(&req.act_id)
                .and_then(|v| v.get(&id))
                .copied()
                .unwrap_or_default();
            goods.push(proto::ActGoodsInfo {
                id,
                count: limit.saturating_sub(used),
                bought_record: purchased
                    .selected
                    .get(&req.act_id)
                    .and_then(|v| v.get(&id))
                    .cloned()
                    .unwrap_or_default(),
            });
        }
    }
    Some(proto::Sc26042 {
        result: 0,
        start_time: start,
        stop_time: info.stop_time,
        goods,
    })
}

fn val(value: &Value, field: &str) -> u32 {
    value
        .get(field)
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or_default()
}

fn shop_start_time(template: &Value, stop_time: u32, region: &str) -> u32 {
    fn find_new_user_days(value: &Value) -> Option<u32> {
        match value {
            Value::Array(values) => {
                if values.first().and_then(Value::as_str) == Some("newuser") {
                    return values
                        .get(2)
                        .and_then(Value::as_u64)
                        .and_then(|v| u32::try_from(v).ok());
                }
                values.iter().find_map(find_new_user_days)
            }
            Value::Object(values) => values.values().find_map(find_new_user_days),
            _ => None,
        }
    }
    let time = template.get("time").and_then(|value| match value {
        Value::String(encoded) => serde_json::from_str(encoded).ok(),
        value => Some(value.clone()),
    });
    fn find_timer_start(value: &Value, region: &str) -> Option<u32> {
        match value {
            Value::Array(values) if values.first().and_then(Value::as_str) == Some("timer") => {
                crate::activity::permanent::timer_timestamp(values.get(1)?, region)
            }
            Value::Array(values) => values
                .iter()
                .find_map(|value| find_timer_start(value, region)),
            Value::Object(values) => values
                .values()
                .find_map(|value| find_timer_start(value, region)),
            _ => None,
        }
    }
    let new_user_start = time
        .as_ref()
        .and_then(find_new_user_days)
        .map(|days| stop_time.saturating_sub(days.saturating_mul(86_400)));
    let timer_start = time
        .as_ref()
        .and_then(|value| find_timer_start(value, region));
    new_user_start.unwrap_or(0).max(timer_start.unwrap_or(0))
}

fn already_selected(
    shop: &ShopState,
    activity: u32,
    goods: u32,
    selected: &[proto::ActGoodsBuy],
) -> bool {
    let bought = shop
        .selected
        .get(&activity)
        .and_then(|rows| rows.get(&goods));
    selected
        .iter()
        .any(|item| bought.is_some_and(|ids| ids.contains(&item.itemid)))
}

fn pay_shop_price(
    inventory: &Inventory,
    ledger: &crate::inventory::ledger::Ledger,
    currency: u32,
    price: u32,
) -> Result<crate::inventory::ledger::Ledger, crate::inventory::ledger::InventoryError> {
    if price == 0 {
        return Ok(ledger.clone());
    }
    inventory.spend(
        ledger,
        &[Cost {
            kind: DropKind::Resource,
            id: currency,
            count: u64::from(price),
        }],
    )
}

pub fn shop_buy(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: proto::Cs26043,
) -> Option<Reply<proto::Sc26044>> {
    let fail = || {
        proto::Sc26044 {
            result: SHOP_FAILURE,
            drop_list: Vec::new(),
        }
        .into()
    };
    let Some((kind, info, template)) = activity(ctx, req.act_id) else {
        return Some(fail());
    };
    let Some(table_name) = shop_table(kind) else {
        return Some(fail());
    };
    if !goods_ids(template).contains(&req.goodsid) {
        return Some(fail());
    }
    let data = ctx.gamedata?;
    let config = data.world_config(table_name, req.goodsid)?;
    let region = ctx
        .player_state?
        .read(Some(commander.0), |doc| doc.region.clone())?;
    let start = shop_start_time(template, info.stop_time, &region);
    let unlock = if kind == TYPE_NEW_SERVER_SHOP {
        val(config, "unlock_time")
    } else {
        0
    };
    if ctx.clock.unix_seconds() < start.saturating_add(unlock) {
        return Some(fail());
    }
    let goods = array_u32(config.get("goods"));
    if goods.is_empty() || val(config, "resource_category") != 1 {
        return Some(fail());
    }
    let goods_type = val(config, "goods_type");
    let times = if goods_type == 2 || goods_type == 4 {
        if req.selected.is_empty()
            || req
                .selected
                .iter()
                .any(|s| !goods.contains(&s.itemid) || s.count == 0)
        {
            return Some(fail());
        }
        if goods_type == 4 {
            let mut seen = std::collections::BTreeSet::new();
            if req
                .selected
                .iter()
                .any(|selected| selected.count != 1 || !seen.insert(selected.itemid))
            {
                return Some(fail());
            }
        }
        req.selected.iter().map(|s| s.count).sum::<u32>()
    } else {
        if req.selected.len() != 1 || req.selected[0].itemid != goods[0] {
            return Some(fail());
        }
        req.selected[0].count
    };
    if times == 0 {
        return Some(fail());
    }
    let limit = val(config, "goods_purchase_limit");
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::starting(snapshot)?;
    let wrote = state.write(Some(commander.0), |doc| {
        let mut shop = doc.activity_shop_purchases.clone().unwrap_or_default();
        if goods_type == 4 && already_selected(&shop, req.act_id, req.goodsid, &req.selected) {
            return Err(());
        }
        let bought = shop
            .bought
            .entry(req.act_id)
            .or_default()
            .entry(req.goodsid)
            .or_default();
        if bought.saturating_add(times) > limit {
            return Err(());
        }
        *bought += times;
        let price = val(config, "resource_num")
            .saturating_sub(val(config, "discount"))
            .saturating_mul(times);
        let mut ledger = pay_shop_price(
            &inventory,
            &doc.inventory.clone().unwrap_or_default(),
            val(config, "resource_type"),
            price,
        )
        .map_err(|_| ())?;
        let mut drops = Vec::new();
        let item_type = val(config, "type");
        let count_each = val(config, "num");
        if goods_type == 2 || goods_type == 4 {
            for selection in &req.selected {
                let count = selection.count.saturating_mul(count_each);
                drops.push(Drop {
                    kind: DropKind::from_lua(item_type),
                    id: selection.itemid,
                    count: u64::from(count),
                });
                if goods_type == 4 {
                    shop.selected
                        .entry(req.act_id)
                        .or_default()
                        .entry(req.goodsid)
                        .or_default()
                        .push(selection.itemid);
                }
            }
        } else {
            drops.push(Drop {
                kind: DropKind::from_lua(item_type),
                id: goods[0],
                count: u64::from(count_each.saturating_mul(times)),
            });
        }
        let mut ships = Vec::new();
        for drop in &drops {
            match drop.kind {
                DropKind::Resource | DropKind::Item => {
                    ledger = inventory
                        .grant(&ledger, std::slice::from_ref(drop))
                        .map_err(|_| ())?;
                }
                DropKind::Unsupported(_) if kind != TYPE_NEW_SERVER_SHOP => return Err(()),
                DropKind::Unsupported(3) => {
                    data.world_config("equip_data_statistics", drop.id)
                        .ok_or(())?;
                    crate::ship::dockyard::adjust_equipment(
                        doc,
                        drop.id,
                        i64::try_from(drop.count).map_err(|_| ())?,
                    )
                    .ok_or(())?;
                }
                DropKind::Unsupported(4) => {
                    for _ in 0..drop.count {
                        let id = Roster::new(snapshot, ctx.grant, doc)
                            .owned_ids()
                            .last()
                            .into_iter()
                            .chain(snapshot.owned_ship_ids().last())
                            .chain(doc.retired_ships.last())
                            .chain(doc.ship_advancement_removed.last())
                            .copied()
                            .max()
                            .unwrap_or(0)
                            .checked_add(1)
                            .ok_or(())?;
                        let template = data.ship_template(drop.id).ok_or(())?;
                        let ship = crate::shop::protocols::build_ship(
                            data,
                            drop.id,
                            id.max(template.group_type),
                            ctx.clock.unix_seconds(),
                        )
                        .ok_or(())?;
                        doc.insert_reward_ship(ship.id, ship.encode_to_vec());
                        ships.push(ship);
                    }
                }
                DropKind::Unsupported(8) => {
                    let row = data
                        .world_config("item_virtual_data_statistics", drop.id)
                        .ok_or(())?;
                    let activity_id = val(row, "link_id");
                    let (kind, info, _) = activity(ctx, activity_id).ok_or(())?;
                    if val(row, "virtual_type") != 22 || kind != TYPE_BUILD_FREE {
                        return Err(());
                    }
                    let delta = i64::try_from(drop.count).map_err(|_| ())?;
                    if doc.activity_rows.contains_key(&info.id) {
                        doc.change_activity_amount(info.id, delta)
                    } else {
                        shop.adjust_tickets(&info, delta)
                    }
                    .ok_or(())?;
                }
                DropKind::Unsupported(_) => return Err(()),
            }
        }
        doc.inventory = Some(ledger);
        doc.activity_shop_purchases = Some(shop);
        let response = proto::Sc26044 {
            result: 0,
            drop_list: drops
                .into_iter()
                .map(|drop| proto::Dropinfo {
                    r#type: match drop.kind {
                        DropKind::Resource => 1,
                        DropKind::Item => 2,
                        DropKind::Unsupported(id) => id,
                    },
                    id: drop.id,
                    number: drop.count.min(u64::from(u32::MAX)) as u32,
                })
                .collect(),
        };
        let mut reply = Reply::from(response);
        if !ships.is_empty() {
            reply = reply.with_push(12042, &proto::Sc12042 { ship_list: ships });
        }
        Ok::<_, ()>(reply)
    })?;
    Some(wrote.unwrap_or_else(|_| fail()))
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_shop_goods_from_activity_configuration() {
        let string_config = serde_json::json!({"config_data": "[21,22,23]"});
        let array_config = serde_json::json!({"config_data": [31,32]});
        assert_eq!(goods_ids(&string_config), vec![21, 22, 23]);
        assert_eq!(goods_ids(&array_config), vec![31, 32]);
    }

    #[test]
    fn persists_purchase_counts_and_selectable_history() {
        let mut state = ShopState::default();
        state.bought.entry(10).or_default().insert(20, 2);
        state
            .selected
            .entry(10)
            .or_default()
            .insert(20, vec![31, 32]);
        let encoded = serde_json::to_vec(&state).unwrap();
        let decoded: ShopState = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(decoded.bought[&10][&20], 2);
        assert_eq!(decoded.selected[&10][&20], vec![31, 32]);
    }

    #[test]
    fn virtual_activity_item_persists_and_projects_data1() {
        let info = Activityinfo {
            id: 990031,
            data1: Some(4),
            ..Default::default()
        };
        let mut state = ShopState::default();
        state.add_virtual_item(&info, 2).unwrap();
        let saved: ShopState =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        let payload = proto::Sc11200 {
            activity_list: vec![info],
            hx_list: vec![123],
        }
        .encode_to_vec();
        let projected =
            proto::Sc11200::decode(saved.project_tickets(&payload).unwrap().as_slice()).unwrap();
        assert_eq!(projected.activity_list[0].data1, Some(6));
        assert_eq!(projected.hx_list, vec![123]);
    }

    #[test]
    fn selectable_purchase_history_is_scoped_to_activity_and_goods() {
        let mut state = ShopState::default();
        state.selected.entry(10).or_default().insert(20, vec![30]);
        let selected = vec![proto::ActGoodsBuy {
            itemid: 30,
            count: 1,
        }];
        assert!(already_selected(&state, 10, 20, &selected));
        assert!(!already_selected(&state, 11, 20, &selected));
        assert!(!already_selected(&state, 10, 21, &selected));
    }

    #[test]
    fn new_user_shop_start_uses_the_activity_window() {
        let template = serde_json::json!({"time": "[[\"newuser\",0,7,0],[\"timer\",0,30]]"});
        assert_eq!(shop_start_time(&template, 2_000_000, "JP"), 1_395_200);
    }

    #[test]
    fn timed_shop_start_respects_server_timezone_and_new_user_window() {
        let timer = serde_json::json!({"time": ["timer", [[2024, 1, 1], [0, 0, 0]], [[2024, 2, 1], [0, 0, 0]]]});
        assert_eq!(shop_start_time(&timer, 1_706_745_600, "JP"), 1_704_034_800);
        let combined = serde_json::json!({"time": [["newuser", 0, 7, 0], ["timer", [[2024, 1, 1], [0, 0, 0]], [[2024, 2, 1], [0, 0, 0]]]]});
        assert_eq!(
            shop_start_time(&combined, 1_704_124_800, "JP"),
            1_704_034_800
        );
    }

    #[test]
    fn free_shop_goods_can_be_granted_without_spending() {
        let inventory = Inventory::default();
        let ledger = crate::inventory::ledger::Ledger::default();
        let paid = pay_shop_price(&inventory, &ledger, 1, 0).unwrap();
        let granted = inventory
            .grant(
                &paid,
                &[Drop {
                    kind: DropKind::Item,
                    id: 42,
                    count: 2,
                }],
            )
            .unwrap();
        assert_eq!(inventory.effective(&granted).balance(DropKind::Item, 42), 2);
        assert!(pay_shop_price(&inventory, &ledger, 1, 1).is_err());
    }
}
