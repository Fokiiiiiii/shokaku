use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    network::router::{Commander, Ctx, Router},
    packet::Packet,
    proto::*,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default, Deserialize, Serialize)]
pub struct Purchases {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub counts: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub selections: BTreeMap<u32, BTreeSet<u32>>,
}

impl Purchases {
    pub fn valid(&self) -> bool {
        self.counts.len() <= 2048
            && self.selections.len() <= 2048
            && self.counts.iter().all(|(id, count)| *id > 0 && *count > 0)
            && self
                .selections
                .iter()
                .all(|(id, items)| *id > 0 && items.len() <= 256)
    }
}

pub struct Buy;
impl Packet for Buy {
    const REQUEST: u16 = 26043;
    const RESPONSE: u16 = 26044;
    type Request = Cs26043;
    type Response = Sc26044;
}

pub fn router(router: Router) -> Router {
    router.authed::<Buy, _>(buy)
}

fn number(row: &serde_json::Value, key: &str) -> Option<u32> {
    row.get(key)
        .and_then(|value| value.as_u64().or_else(|| value.as_str()?.parse().ok()))
        .and_then(|value| u32::try_from(value).ok())
}

fn numbers(row: &serde_json::Value, key: &str) -> Option<Vec<u32>> {
    row.get(key)?
        .as_array()?
        .iter()
        .map(|value| value.as_u64().and_then(|n| u32::try_from(n).ok()))
        .collect()
}

fn buy(ctx: &Ctx<'_>, commander: Commander, req: Cs26043) -> Option<Sc26044> {
    let fail = || Sc26044 {
        result: 1,
        drop_list: Vec::new(),
    };
    let Some(data) = ctx.gamedata else {
        return Some(fail());
    };
    let Some(goods) = data.newserver_shop_goods(req.goodsid) else {
        return Some(fail());
    };
    let Some(items) = numbers(goods, "goods") else {
        return Some(fail());
    };
    let Some(price) = number(goods, "resource_num") else {
        return Some(fail());
    };
    let Some(currency) = number(goods, "resource_type") else {
        return Some(fail());
    };
    let Some(reward_type) = number(goods, "type") else {
        return Some(fail());
    };
    let Some(per_item) = number(goods, "num") else {
        return Some(fail());
    };
    if items.is_empty() || number(goods, "resource_category") != Some(1) {
        return Some(fail());
    }
    let goods_type = number(goods, "goods_type").unwrap_or(0);
    let limit = number(goods, "goods_purchase_limit").unwrap_or(0);
    let mut count = 0u32;
    let mut rewards = Vec::<Dropinfo>::new();
    let mut picked = BTreeSet::new();
    if matches!(goods_type, 2 | 4) {
        for selection in &req.selected {
            if !items.contains(&selection.itemid) || selection.count == 0 || selection.count > limit
            {
                return Some(fail());
            }
            if goods_type == 4 && (selection.count != 1 || !picked.insert(selection.itemid)) {
                return Some(fail());
            }
            count = match count.checked_add(selection.count) {
                Some(value) => value,
                None => return Some(fail()),
            };
            let Some(reward) = per_item.checked_mul(selection.count) else {
                return Some(fail());
            };
            rewards.push(Dropinfo {
                r#type: reward_type,
                id: selection.itemid,
                number: reward,
            });
        }
    } else {
        if req.selected.len() != 1
            || req.selected[0].itemid != items[0]
            || req.selected[0].count == 0
        {
            return Some(fail());
        }
        count = req.selected[0].count;
        let Some(reward) = per_item.checked_mul(count) else {
            return Some(fail());
        };
        rewards.push(Dropinfo {
            r#type: reward_type,
            id: items[0],
            number: reward,
        });
    }
    if count == 0 || limit == 0 {
        return Some(fail());
    }
    let base = Inventory::from_login(ctx.snapshot?.payload(11003)?, ctx.snapshot?.payload(15001)?)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut purchases = doc.new_server_shop.clone().unwrap_or_default();
        let previous = purchases.counts.get(&req.goodsid).copied().unwrap_or(0);
        if previous
            .checked_add(count)
            .is_none_or(|total| total > limit)
        {
            return Err(());
        }
        if goods_type == 4 {
            let selected = purchases.selections.entry(req.goodsid).or_default();
            if picked.iter().any(|id| selected.contains(id)) {
                return Err(());
            }
            selected.extend(picked.iter().copied());
        }
        let total_cost = u64::from(price).checked_mul(u64::from(count)).ok_or(())?;
        let mut ledger = doc.inventory.clone().unwrap_or_default();
        ledger = base
            .spend(
                &ledger,
                &[Cost {
                    kind: DropKind::Resource,
                    id: currency,
                    count: total_cost,
                }],
            )
            .map_err(|_| ())?;
        let drops: Vec<_> = rewards
            .iter()
            .filter(|drop| matches!(drop.r#type, 1 | 2))
            .map(|drop| Drop {
                kind: DropKind::from_lua(drop.r#type),
                id: drop.id,
                count: u64::from(drop.number),
            })
            .collect();
        ledger = base.grant(&ledger, &drops).map_err(|_| ())?;
        purchases.counts.insert(req.goodsid, previous + count);
        if !purchases.valid() {
            return Err(());
        }
        doc.inventory = Some(ledger);
        doc.new_server_shop = Some(purchases);
        Ok::<_, ()>(())
    })?;
    if result.is_err() {
        return Some(fail());
    }
    Some(Sc26044 {
        result: 0,
        drop_list: rewards,
    })
}
