use crate::packet::Required;
use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    network::router::{Commander, Ctx, Router},
    packet::Packet,
    player::store::StoreError,
    proto::*,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const GAME_TICKET: u32 = 12;
const SELECTABLE: u32 = 2;
const MAX_RECORDS: usize = 512;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MiniGameShopState {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub purchases: BTreeMap<u32, Purchase>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub skin_rewards: BTreeSet<u32>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Purchase {
    pub month_start: u32,
    pub count: u32,
}

impl MiniGameShopState {
    pub fn valid(&self) -> bool {
        self.purchases.len() <= MAX_RECORDS
            && self.skin_rewards.len() <= MAX_RECORDS
            && self
                .purchases
                .iter()
                .all(|(id, purchase)| *id > 0 && purchase.count > 0)
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IslandNodesState {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub activities: BTreeMap<u32, IslandNodeActivity>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IslandNodeActivity {
    pub refreshed_day: u32,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub nodes: BTreeMap<u32, IslandNodeProgress>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IslandNodeProgress {
    pub event_id: u32,
    pub is_new: bool,
}

impl IslandNodesState {
    pub fn valid(&self) -> bool {
        self.activities.len() <= 128
            && self.activities.iter().all(|(id, activity)| {
                *id > 0
                    && activity.nodes.len() <= 4096
                    && activity
                        .nodes
                        .iter()
                        .all(|(node, progress)| *node > 0 && progress.event_id > 0)
            })
    }
}

pub struct ActivityItems;
impl Packet for ActivityItems {
    const REQUEST: u16 = 26106;
    const RESPONSE: u16 = 26107;
    type Request = Cs26106;
    type Response = Sc26107;
}

pub struct IslandNodes;
impl Packet for IslandNodes {
    const REQUEST: u16 = 26108;
    const RESPONSE: u16 = 26109;
    type Request = Cs26108;
    type Response = Sc26109;
}

pub struct Shop;
impl Packet for Shop {
    const REQUEST: u16 = 26150;
    const RESPONSE: u16 = 26151;
    type Request = Cs26150;
    type Response = Sc26151;
}

pub struct ShopBuy;
impl Packet for ShopBuy {
    const REQUEST: u16 = 26152;
    const RESPONSE: u16 = 26153;
    type Request = Cs26152;
    type Response = Sc26153;
    fn valid_payload(payload: &[u8]) -> bool {
        let Some(wire) = crate::wire::WireMessage::parse(payload) else {
            return false;
        };
        wire.repeated(2).all(|value| {
            value
                .as_bytes()
                .is_some_and(|bytes| crate::wire::has_fields(bytes, SelectInfo::REQUIRED))
        })
    }
}

pub struct ShopFlush;
impl Packet for ShopFlush {
    const REQUEST: u16 = 26154;
    const RESPONSE: u16 = 26155;
    type Request = Cs26154;
    type Response = Sc26155;
}

pub fn router(router: Router) -> Router {
    router
        .authed::<ActivityItems, _>(activity_items)
        .authed::<IslandNodes, _>(island_nodes)
        .authed::<Shop, _>(shop)
        .authed::<ShopBuy, _>(shop_buy)
        .authed::<ShopFlush, _>(shop_flush)
}

fn shop_flush(ctx: &Ctx<'_>, commander: Commander, _: Cs26154) -> Option<Sc26155> {
    let now = ctx.clock.unix_seconds();
    let region = ctx
        .player_state?
        .read(Some(commander.0), |doc| doc.region.clone())?;
    Some(Sc26155 {
        result: 0,
        next_flash_time: vec![next_month(now, &region)],
    })
}

fn activity_items(_: &Ctx<'_>, _: Commander, _: Cs26106) -> Option<Sc26107> {
    Some(Sc26107 {
        ret: 0,
        item_list: Vec::new(),
    })
}

fn island_nodes(ctx: &Ctx<'_>, commander: Commander, req: Cs26108) -> Option<Sc26109> {
    let data = ctx.gamedata?;
    let config = data.activity_map_event_list();
    if req.act_id == 0 || config.is_empty() {
        return Some(Sc26109 {
            ret: 1,
            node_list: Vec::new(),
        });
    }
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc
            .island_nodes
            .get_or_insert_with(IslandNodesState::default);
        if state.activities.len() >= 128 && !state.activities.contains_key(&req.act_id) {
            return Err(());
        }
        let activity = state.activities.entry(req.act_id).or_default();
        let day = crate::meowfficer::economy::day(now, &doc.region) as u32;
        for (&id, row) in config {
            let event_id = row
                .get("event_id")
                .ok_or(())?
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or(())?;
            let refresh = row.get("refresh").and_then(Value::as_u64).unwrap_or(0) == 1;
            let reset =
                !activity.nodes.contains_key(&id) || (refresh && activity.refreshed_day != day);
            if reset {
                activity.nodes.insert(
                    id,
                    IslandNodeProgress {
                        event_id,
                        is_new: true,
                    },
                );
            }
        }
        activity.refreshed_day = day;
        Ok::<_, ()>(
            activity
                .nodes
                .iter()
                .map(|(&id, p)| (id, p.event_id, p.is_new))
                .collect::<Vec<_>>(),
        )
    })?;
    match result {
        Ok(rows) => Some(Sc26109 {
            ret: 0,
            node_list: rows
                .into_iter()
                .map(|(id, event_id, is_new)| PbIslandNode {
                    id,
                    event_id,
                    is_new: u32::from(is_new),
                })
                .collect(),
        }),
        Err(StoreError::Rejected(_)) => Some(Sc26109 {
            ret: 1,
            node_list: Vec::new(),
        }),
        Err(StoreError::Persist(_)) => None,
    }
}

fn shop(ctx: &Ctx<'_>, commander: Commander, _: Cs26150) -> Option<Sc26151> {
    let data = ctx.gamedata?;
    let now = ctx.clock.unix_seconds();
    let region = ctx
        .player_state?
        .read(Some(commander.0), |doc| doc.region.clone())?;
    let month = month_start(now, &region);
    let mut goods = Vec::new();
    for (&id, row) in data.game_room_shop_rows() {
        let month_re = number(row, "month_re").unwrap_or(0) != 0;
        let count = ctx.player_state?.read(Some(commander.0), |doc| {
            doc.mini_game_shop
                .as_ref()
                .and_then(|state| state.purchases.get(&id))
                .filter(|purchase| !month_re || purchase.month_start == month)
                .map_or(0, |purchase| purchase.count)
        })?;
        goods.push(GoodsInfo {
            id,
            count,
            index: 0,
        });
    }
    Some(Sc26151 {
        goods,
        next_flash_time: next_month(now, &region),
    })
}

fn shop_buy(ctx: &Ctx<'_>, commander: Commander, req: Cs26152) -> Option<Sc26153> {
    let data = ctx.gamedata?;
    let snapshot = ctx.snapshot?;
    let base = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let row = data.game_room_shop(req.goodsid).ok_or(())?;
        let limit = number(row, "goods_purchase_limit").ok_or(())?;
        let price = number(row, "price").ok_or(())?;
        let drop_kind = number(row, "drop_type").ok_or(())?;
        let drop_num = number(row, "num").ok_or(())?;
        let goods_type = number(row, "goods_type").ok_or(())?;
        if req.selected.is_empty() || !active(row, ctx.clock.unix_seconds(), &doc.region) {
            return Err(());
        }
        let choices = row.get("goods").and_then(Value::as_array).ok_or(())?;
        let mut total = 0u32;
        let mut drops = BTreeMap::<(u32, u32), u32>::new();
        let mut seen = std::collections::BTreeSet::new();
        for selected in &req.selected {
            let count = selected.num;
            let valid_choices = if goods_type == SELECTABLE || limit <= 1 {
                choices
                    .iter()
                    .filter_map(Value::as_u64)
                    .filter_map(|n| u32::try_from(n).ok())
                    .collect::<Vec<_>>()
            } else {
                choices
                    .first()
                    .and_then(Value::as_u64)
                    .and_then(|n| u32::try_from(n).ok())
                    .into_iter()
                    .collect()
            };
            if count == 0
                || count > limit
                || !valid_choices.contains(&selected.id)
                || !seen.insert(selected.id)
            {
                return Err(());
            }
            total = total.checked_add(count).filter(|n| *n <= limit).ok_or(())?;
            let amount = drop_num.checked_mul(count).ok_or(())?;
            let entry = drops.entry((drop_kind, selected.id)).or_default();
            *entry = entry.checked_add(amount).ok_or(())?;
        }
        let mut state = doc.mini_game_shop.clone().unwrap_or_default();
        if state.purchases.len() >= MAX_RECORDS && !state.purchases.contains_key(&req.goodsid) {
            return Err(());
        }
        let month = month_start(ctx.clock.unix_seconds(), &doc.region);
        let purchase = state.purchases.entry(req.goodsid).or_insert(Purchase {
            month_start: month,
            count: 0,
        });
        if number(row, "month_re").unwrap_or(0) != 0 && purchase.month_start != month {
            purchase.month_start = month;
            purchase.count = 0;
        }
        if total > limit.saturating_sub(purchase.count.min(limit)) {
            return Err(());
        }
        let ledger = doc.inventory.clone().unwrap_or_default();
        let next = base
            .spend(
                &ledger,
                &[Cost {
                    kind: DropKind::Resource,
                    id: GAME_TICKET,
                    count: u64::from(price).checked_mul(u64::from(total)).ok_or(())?,
                }],
            )
            .map_err(|_| ())?;
        let mut grant = Vec::new();
        for ((kind, id), count) in drops {
            if kind == 1 || kind == 2 {
                grant.push(Drop {
                    kind: DropKind::from_lua(kind),
                    id,
                    count: u64::from(count),
                });
            } else if kind == 5 {
                let mut dorm = crate::backyard::ops::read_snapshot(ctx, doc).ok_or(())?;
                if let Some(item) = dorm.furniture_id_list.iter_mut().find(|item| item.id == id) {
                    item.count = item.count.checked_add(count).ok_or(())?;
                } else {
                    dorm.furniture_id_list.push(Furnitureinfo {
                        id,
                        count,
                        get_time: Some(ctx.clock.unix_seconds()),
                    });
                }
                crate::backyard::ops::save_snapshot(doc, &dorm);
            } else if kind == 7 {
                state.skin_rewards.insert(id);
            } else if kind == 14 {
                crate::ship::dockyard::adjust_equip_skin(doc, id, i64::from(count)).ok_or(())?;
            } else {
                return Err(());
            }
        }
        let next = base.grant(&next, &grant).map_err(|_| ())?;
        purchase.count = purchase.count.checked_add(total).ok_or(())?;
        doc.inventory = Some(next);
        doc.mini_game_shop = Some(state);
        Ok::<_, ()>(
            req.selected
                .iter()
                .map(|selected| Dropinfo {
                    r#type: drop_kind,
                    id: selected.id,
                    number: drop_num * selected.num,
                })
                .collect::<Vec<_>>(),
        )
    })?;
    match result {
        Ok(drop_list) => Some(Sc26153 {
            result: 0,
            drop_list,
        }),
        Err(StoreError::Rejected(_)) => Some(Sc26153 {
            result: 1,
            drop_list: Vec::new(),
        }),
        Err(StoreError::Persist(_)) => None,
    }
}

fn number(row: &Value, key: &str) -> Option<u32> {
    u32::try_from(row.get(key)?.as_u64()?).ok()
}

fn active(row: &Value, now: u32, region: &str) -> bool {
    let Some(range) = row.get("time").and_then(Value::as_array) else {
        return true;
    };
    if range.len() != 2 {
        return true;
    }
    let start = date_time(&range[0]);
    let end = date_time(&range[1]);
    let local_now = now.saturating_add(timezone_offset(region) as u32);
    start
        .zip(end)
        .is_none_or(|(start, end)| local_now >= start && local_now <= end)
}

fn date_time(value: &Value) -> Option<u32> {
    let pair = value.as_array()?;
    let date = pair.first()?.as_array()?;
    let y = date.first()?.as_u64()? as i32;
    let m = date.get(1)?.as_u64()? as u32;
    let d = date.get(2)?.as_u64()? as u32;
    let time = pair.get(1).and_then(Value::as_array);
    let h = time
        .and_then(|t| t.first())
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;
    let min = time
        .and_then(|t| t.get(1))
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;
    let sec = time
        .and_then(|t| t.get(2))
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;
    let days = days_from_civil(y, m, d)?;
    u32::try_from(
        days.checked_mul(86_400)?
            .checked_add(i64::from(h * 3600 + min * 60 + sec))?,
    )
    .ok()
}

fn days_from_civil(year: i32, month: u32, day: u32) -> Option<i64> {
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let y = year - i32::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (month as i32 + if month > 2 { -3 } else { 9 }) + 2) / 5 + day as i32 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(i64::from(era * 146097 + doe - 719468))
}

fn timezone_offset(region: &str) -> i64 {
    match region {
        "JP" | "KR" => 9 * 3600,
        "CN" | "TW" => 8 * 3600,
        _ => 0,
    }
}

fn month_start(timestamp: u32, region: &str) -> u32 {
    let offset = timezone_offset(region);
    let days = (i64::from(timestamp) + offset) / 86_400;
    let (year, month, _) = civil_from_days(days);
    u32::try_from(days_from_civil(year, month, 1).unwrap_or(0) * 86_400 - offset).unwrap_or(0)
}

fn next_month(timestamp: u32, region: &str) -> u32 {
    let offset = timezone_offset(region);
    let (year, month, _) = civil_from_days((i64::from(timestamp) + offset) / 86_400);
    let (year, month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    u32::try_from(days_from_civil(year, month, 1).unwrap_or(0) * 86_400 - offset).unwrap_or(0)
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    ((y + i64::from(m <= 2)) as i32, m as u32, d as u32)
}

pub fn project_skin_rewards(payload: &[u8], rewards: &BTreeSet<u32>) -> Option<Vec<u8>> {
    let mut message = Sc12201::decode(payload).ok()?;
    for id in rewards {
        if !message.skin_list.iter().any(|skin| skin.id == *id) {
            message.skin_list.push(Idtimeinfo { id: *id, time: 0 });
        }
    }
    Some(message.encode_to_vec())
}

pub fn purchases(ctx: &Ctx<'_>, commander: Commander, id: u32) -> u32 {
    let monthly = ctx
        .gamedata
        .and_then(|data| data.game_room_shop(id))
        .and_then(|row| number(row, "month_re"))
        .is_some_and(|value| value != 0);
    ctx.player_state
        .and_then(|state| {
            state.read(Some(commander.0), |doc| {
                let region = &doc.region;
                doc.mini_game_shop
                    .as_ref()?
                    .purchases
                    .get(&id)
                    .filter(|purchase| {
                        !monthly
                            || purchase.month_start == month_start(ctx.clock.unix_seconds(), region)
                    })
                    .map(|purchase| purchase.count)
            })
        })
        .flatten()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn month_boundaries_use_the_regional_server_calendar() {
        let timestamp = 1_767_225_600;
        assert_eq!(month_start(timestamp, "JP"), 1_767_193_200);
        assert!(next_month(timestamp, "JP") > timestamp);
        assert_eq!(
            date_time(&serde_json::json!([[2026, 1, 1], [0, 0, 0]])),
            Some(1_767_225_600)
        );
    }

    #[test]
    fn purchased_skin_rewards_project_as_permanent_owned_skins() {
        let payload = Sc12201::default().encode_to_vec();
        let projected = project_skin_rewards(&payload, &BTreeSet::from([901, 902])).unwrap();
        let decoded = Sc12201::decode(projected.as_slice()).unwrap();
        assert_eq!(
            decoded.skin_list,
            vec![
                Idtimeinfo { id: 901, time: 0 },
                Idtimeinfo { id: 902, time: 0 }
            ]
        );
    }
}
