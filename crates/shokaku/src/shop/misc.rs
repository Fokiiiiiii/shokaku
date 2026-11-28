use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MonthShopState {
    pub counts: BTreeMap<u32, BTreeMap<u32, u32>>,
}

impl MonthShopState {
    pub fn valid(&self) -> bool {
        self.counts.len() <= 256 && self.counts.values().all(|rows| rows.len() <= 4096)
    }
}

const SAFE_PURCHASE_FAILURE: u32 = 1;
const MEDAL_SHOP_REFRESH_TIME: u32 = 0;

pub struct MedalShop;
impl Packet for MedalShop {
    const REQUEST: u16 = 16106;
    const RESPONSE: u16 = 16107;
    type Request = proto::Cs16106;
    type Response = proto::Sc16107;
}

pub struct Purchase;
impl Packet for Purchase {
    const REQUEST: u16 = 16001;
    const RESPONSE: u16 = 16002;
    type Request = proto::Cs16001;
    type Response = proto::Sc16002;
}

pub struct ActivityPurchase;
impl Packet for ActivityPurchase {
    const REQUEST: u16 = 16201;
    const RESPONSE: u16 = 16202;
    type Request = proto::Cs16201;
    type Response = proto::Sc16202;
}

pub fn medal_shop(
    ctx: &Ctx<'_>,
    _commander: Commander,
    req: proto::Cs16106,
) -> Option<proto::Sc16107> {
    if req.r#type != 0 {
        return None;
    }
    let data = ctx.gamedata?;
    medal_shop_response(req, data.medal_goods().map(|(id, _)| *id))
}

fn medal_shop_response(
    req: proto::Cs16106,
    ids: impl Iterator<Item = u32>,
) -> Option<proto::Sc16107> {
    if req.r#type != 0 {
        return None;
    }
    let good_list = ids
        .enumerate()
        .map(|(index, id)| proto::GoodsInfo {
            id,
            count: 0,
            index: index as u32 + 1,
        })
        .collect::<Vec<_>>();
    if good_list.is_empty() || good_list.iter().any(|good| good.id == 0) {
        return None;
    }
    Some(proto::Sc16107 {
        result: 0,
        item_flash_time: MEDAL_SHOP_REFRESH_TIME,
        good_list,
    })
}

pub fn purchase(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: proto::Cs16001,
) -> Option<proto::Sc16002> {
    if req.id == 0 || req.number == 0 {
        return None;
    }
    Some(match buy_dorm_food(ctx, commander, req) {
        Some(drop) => proto::Sc16002 {
            result: 0,
            drop_list: vec![drop],
        },
        None => proto::Sc16002 {
            result: SAFE_PURCHASE_FAILURE,
            drop_list: Vec::new(),
        },
    })
}

fn buy_dorm_food(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: proto::Cs16001,
) -> Option<proto::Dropinfo> {
    let data = ctx.gamedata?;
    let goods = data.shop_template(req.id)?;
    let id = crate::player::gamedata::list_entry(goods.get("effect_args")?, 0)?.as_u64()? as u32;
    let currency = number(goods, "resource_type");
    if number(goods, "type") != 2
        || data.item(id)?.usage.as_deref()? != "usage_food"
        || !matches!(currency, 1 | 2 | 14)
    {
        return None;
    }
    let count = number(goods, "num").checked_mul(req.number)?;
    let amount = number(goods, "resource_num").checked_mul(req.number)?;
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    ctx.player_state?
        .write(Some(commander.0), |doc| {
            let ledger = inventory
                .spend(
                    &doc.inventory.clone().unwrap_or_default(),
                    &[Cost {
                        kind: DropKind::Resource,
                        id: currency,
                        count: u64::from(amount),
                    }],
                )
                .map_err(|_| ())?;
            doc.inventory = Some(
                inventory
                    .grant(
                        &ledger,
                        &[Drop {
                            kind: DropKind::Item,
                            id,
                            count: u64::from(count),
                        }],
                    )
                    .map_err(|_| ())?,
            );
            Ok::<_, ()>(())
        })?
        .ok()?;
    Some(proto::Dropinfo {
        r#type: 2,
        id,
        number: count,
    })
}

fn number(row: &serde_json::Value, field: &str) -> u32 {
    row.get(field)
        .and_then(serde_json::Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(0)
}

fn sequence(value: &serde_json::Value) -> Vec<&serde_json::Value> {
    match value {
        serde_json::Value::Array(values) => values.iter().collect(),
        serde_json::Value::Object(values) => values.values().collect(),
        _ => Vec::new(),
    }
}

pub fn activity_purchase(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: proto::Cs16201,
) -> Option<proto::Sc16202> {
    let fail = || proto::Sc16202 {
        result: 1,
        drop_list: Vec::new(),
    };
    let data = ctx.gamedata?;
    let Some(goods) = data.world_config("activity_shop_template", req.id) else {
        return Some(fail());
    };
    let now = ctx.clock.unix_seconds();
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let original = <proto::Sc16200 as prost::Message>::decode(snapshot.payload(16200)?).ok()?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let month = crate::minigame::game_room_settlement::month(now, &doc.region);
        let (table, id, field) = match req.r#type {
            1 => ("month_shop_template", month % 12 + 1, "core_shop_goods"),
            2 => (
                "month_shop_template",
                month % 12 + 1,
                "blueprint_shop_goods",
            ),
            3 => (
                "month_shop_template",
                month % 12 + 1,
                "blueprint_shop_limit_goods",
            ),
            4 => ("quota_shop_template", 1, "shop_goods"),
            _ => return Err(()),
        };
        let stock = data
            .world_config(table, id)
            .and_then(|row| row.get(field))
            .map(sequence)
            .ok_or(())?;
        if req.count == 0
            || !stock
                .iter()
                .any(|value| value.as_u64() == Some(u64::from(req.id)))
        {
            return Err(());
        }
        let key = if req.r#type == 3 {
            3
        } else {
            (month + 1) * 10 + req.r#type
        };
        let mut state = doc.month_shop.clone().unwrap_or_default();
        let bought = state
            .counts
            .entry(key)
            .or_default()
            .entry(req.id)
            .or_default();
        let baseline_rows: &[proto::Shopinfo] = match req.r#type {
            1 if original.month == month % 12 + 1 => &original.core_shop_list,
            2 if original.month == month % 12 + 1 => &original.blue_shop_list,
            3 => &original.normal_shop_list,
            _ => &[],
        };
        let baseline = baseline_rows
            .iter()
            .find(|row| row.shop_id == req.id)
            .map_or(0, |row| row.pay_count);
        let limit = number(goods, "num_limit");
        if req.r#type != 4
            && limit != 0
            && baseline.saturating_add(*bought).saturating_add(req.count) > limit
        {
            return Err(());
        }
        let cost_kind = DropKind::from_lua(number(goods, "resource_category"));
        let reward_kind = DropKind::from_lua(number(goods, "commodity_type"));
        let reward_id = number(goods, "commodity_id");
        let reward_count = number(goods, "num").checked_mul(req.count).ok_or(())?;
        let cost = number(goods, "resource_num")
            .checked_mul(req.count)
            .ok_or(())?;
        if req.r#type == 4 {
            let quota = goods
                .get("limit_args")
                .and_then(|args| {
                    sequence(args).into_iter().find_map(|arg| {
                        let name = arg.get(0).or_else(|| arg.get("1"))?.as_str()?;
                        (name == "quota")
                            .then(|| arg.get(1).or_else(|| arg.get("2"))?.as_u64())
                            .flatten()
                    })
                })
                .ok_or(())?;
            let owned = inventory
                .effective(&doc.inventory.clone().unwrap_or_default())
                .balance(reward_kind.clone(), reward_id);
            if owned + u64::from(reward_count) > quota {
                return Err(());
            }
        }
        let ledger = inventory
            .spend(
                &doc.inventory.clone().unwrap_or_default(),
                &[Cost {
                    kind: cost_kind,
                    id: number(goods, "resource_type"),
                    count: u64::from(cost),
                }],
            )
            .map_err(|_| ())?;
        let ledger = inventory
            .grant(
                &ledger,
                &[Drop {
                    kind: reward_kind,
                    id: reward_id,
                    count: u64::from(reward_count),
                }],
            )
            .map_err(|_| ())?;
        if req.r#type != 4 {
            *bought += req.count;
        }
        if !state.valid() {
            return Err(());
        }
        doc.inventory = Some(ledger);
        doc.month_shop = Some(state);
        Ok(proto::Dropinfo {
            r#type: number(goods, "commodity_type"),
            id: reward_id,
            number: reward_count,
        })
    })?;
    Some(match result {
        Ok(drop) => proto::Sc16202 {
            result: 0,
            drop_list: vec![drop],
        },
        Err(_) => fail(),
    })
}

pub fn project_month_shop(
    payload: &[u8],
    state: &MonthShopState,
    now: u32,
    region: &str,
) -> Option<Vec<u8>> {
    use prost::Message;
    let mut message = proto::Sc16200::decode(payload).ok()?;
    let month = crate::minigame::game_room_settlement::month(now, region);
    if message.month != month % 12 + 1 {
        message.core_shop_list.clear();
        message.blue_shop_list.clear();
    }
    message.month = month % 12 + 1;
    for (key, list) in [
        ((month + 1) * 10 + 1, &mut message.core_shop_list),
        ((month + 1) * 10 + 2, &mut message.blue_shop_list),
        (3, &mut message.normal_shop_list),
    ] {
        if let Some(rows) = state.counts.get(&key) {
            for (&id, &count) in rows {
                if let Some(row) = list.iter_mut().find(|row| row.shop_id == id) {
                    row.pay_count += count;
                } else {
                    list.push(proto::Shopinfo {
                        shop_id: id,
                        pay_count: count,
                    });
                }
            }
        }
    }
    Some(message.encode_to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    static CLOCK: crate::network::router::FixedClock = crate::network::router::FixedClock(0);

    #[test]
    fn medal_shop_returns_configured_goods_in_order_with_zero_purchase_counts() {
        assert_eq!(
            medal_shop_response(proto::Cs16106 { r#type: 0 }, [4, 9].into_iter()),
            Some(proto::Sc16107 {
                result: 0,
                item_flash_time: MEDAL_SHOP_REFRESH_TIME,
                good_list: vec![
                    proto::GoodsInfo {
                        id: 4,
                        count: 0,
                        index: 1,
                    },
                    proto::GoodsInfo {
                        id: 9,
                        count: 0,
                        index: 2,
                    },
                ],
            })
        );
        assert!(medal_shop_response(proto::Cs16106 { r#type: 1 }, [4].into_iter()).is_none());
    }

    #[test]
    fn purchase_endpoints_never_grant_items() {
        assert_eq!(
            purchase(
                &test_ctx(),
                Commander(1),
                proto::Cs16001 { id: 12, number: 1 }
            ),
            Some(proto::Sc16002 {
                result: SAFE_PURCHASE_FAILURE,
                drop_list: Vec::new(),
            })
        );
        assert_eq!(
            activity_purchase(
                &test_ctx(),
                Commander(1),
                proto::Cs16201 {
                    r#type: 1,
                    id: 12,
                    count: 1,
                }
            ),
            None
        );
    }

    #[test]
    fn month_shop_purchase_spends_grants_and_restores_counts() {
        use crate::{
            login::{Region, snapshot::Snapshot},
            network::router::FixedClock,
            player::gamedata::GameData,
            player::{commander_lookup::AuthenticatedProfile, state::PlayerState},
        };
        use prost::Message;
        let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") else {
            return;
        };
        let snapshot = Snapshot::load(path, Region::Jp, 190001).unwrap();
        let player = proto::Sc11003::decode(snapshot.payload(11003).unwrap()).unwrap();
        let resource = 1;
        let root = std::env::temp_dir().join(format!("month-shop-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        for name in [
            "gameset",
            "ship_data_statistics",
            "ship_skin_template",
            "item_data_statistics",
        ] {
            std::fs::write(root.join(format!("{name}.json")), "{}").unwrap();
        }
        std::fs::write(
            root.join("month_shop_template.json"),
            r#"{"1":{"core_shop_goods":{"1":103}}}"#,
        )
        .unwrap();
        std::fs::write(root.join("activity_shop_template.json"), serde_json::json!({"103":{"commodity_type":2,"commodity_id":50004,"num":3,"num_limit":2,"resource_category":1,"resource_type":resource,"resource_num":1}}).to_string()).unwrap();
        let data = GameData::load(&root).unwrap();
        let state_path = root.join("state.json");
        std::fs::write(&state_path, r#"{"region":"JP","account_id":190001,"commander_id":190001,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
        let state = PlayerState::load(
            &state_path,
            Region::Jp,
            AuthenticatedProfile {
                account_id: 190001,
                commander_id: 190001,
                level: player.level,
            },
            snapshot.owned_ship_ids(),
        )
        .unwrap();
        let base = Inventory::from_login(
            snapshot.payload(11003).unwrap(),
            snapshot.payload(15001).unwrap(),
        )
        .unwrap();
        assert!(
            state
                .write(Some(190001), |doc| {
                    doc.inventory = Some(
                        base.grant(
                            &Default::default(),
                            &[Drop {
                                kind: DropKind::Resource,
                                id: resource,
                                count: 10,
                            }],
                        )
                        .unwrap(),
                    );
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );
        let clock = FixedClock(0);
        let ctx = Ctx {
            player_state: Some(&state),
            grant: None,
            snapshot: Some(&snapshot),
            gamedata: Some(&data),
            clock: &clock,
        };
        let request = proto::Cs16201 {
            r#type: 1,
            id: 103,
            count: 2,
        };
        let response = activity_purchase(&ctx, Commander(190001), request.clone()).unwrap();
        assert_eq!(response.result, 0);
        assert_eq!(response.drop_list[0].number, 6);
        assert_eq!(
            activity_purchase(&ctx, Commander(190001), request)
                .unwrap()
                .result,
            1
        );
        let saved = state.read(Some(190001), |doc| doc.clone()).unwrap();
        let base = Inventory::from_login(
            snapshot.payload(11003).unwrap(),
            snapshot.payload(15001).unwrap(),
        )
        .unwrap();
        let effective = base.effective(saved.inventory.as_ref().unwrap());
        assert_eq!(
            effective.balance(DropKind::Resource, resource),
            base.balance(DropKind::Resource, resource) + 8
        );
        assert_eq!(
            effective.balance(DropKind::Item, 50004),
            base.balance(DropKind::Item, 50004) + 6
        );
        let payload = proto::Sc16200::default().encode_to_vec();
        let projected =
            project_month_shop(&payload, saved.month_shop.as_ref().unwrap(), 0, "JP").unwrap();
        assert_eq!(
            proto::Sc16200::decode(projected.as_slice())
                .unwrap()
                .core_shop_list[0]
                .pay_count,
            2
        );
        drop(state);
        std::fs::remove_dir_all(root).unwrap();
    }

    fn test_ctx() -> Ctx<'static> {
        Ctx {
            player_state: None,
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &CLOCK,
        }
    }
}
