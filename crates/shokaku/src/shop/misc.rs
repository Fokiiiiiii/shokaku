use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    proto,
};
use prost::Message;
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

pub use super::normal::purchase;

fn number(row: &serde_json::Value, field: &str) -> u32 {
    row.get(field)
        .and_then(serde_json::Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(0)
}

fn with_ship_updates(
    mut reply: Reply<proto::Sc16202>,
    ships: &[proto::Shipinfo],
) -> Reply<proto::Sc16202> {
    for batch in ships.chunks(20) {
        reply = reply.with_push(
            12042,
            &proto::Sc12042 {
                ship_list: batch.to_vec(),
            },
        );
    }
    reply
}

pub(crate) fn sequence(value: &serde_json::Value) -> Vec<&serde_json::Value> {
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
) -> Option<Reply<proto::Sc16202>> {
    let fail = || {
        Reply::from(proto::Sc16202 {
            result: 1,
            drop_list: Vec::new(),
        })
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
            let owned = super::normal::quota_owned_count(
                ctx,
                doc,
                &inventory,
                number(goods, "commodity_type"),
                reward_id,
            )
            .ok_or(())?;
            if owned.saturating_add(u64::from(reward_count)) > quota {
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
        let drop = proto::Dropinfo {
            r#type: number(goods, "commodity_type"),
            id: reward_id,
            number: reward_count,
        };
        let existing_ship_ids = doc
            .support_shop
            .as_ref()
            .map(|shop| {
                shop.ships
                    .keys()
                    .copied()
                    .collect::<std::collections::BTreeSet<_>>()
            })
            .unwrap_or_default();
        let ledger = super::normal::grant_rewards(
            ctx,
            doc,
            &inventory,
            &ledger,
            std::slice::from_ref(&drop),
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
        let ships = doc
            .support_shop
            .as_ref()
            .into_iter()
            .flat_map(|shop| shop.ships.values())
            .map(|bytes| proto::Shipinfo::decode(bytes.as_slice()).map_err(|_| ()))
            .collect::<Result<Vec<_>, _>>()?;
        let ships: Vec<proto::Shipinfo> = ships
            .into_iter()
            .filter(|ship| !existing_ship_ids.contains(&ship.id))
            .collect();
        Ok((drop, ships))
    })?;
    Some(match result {
        Ok((drop, ships)) => {
            let reply = Reply::from(proto::Sc16202 {
                result: 0,
                drop_list: vec![drop],
            });
            with_ship_updates(reply, &ships)
        }
        Err(_) => fail(),
    })
}

pub fn project_month_shop(
    payload: &[u8],
    state: Option<&MonthShopState>,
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
        if let Some(rows) = state.and_then(|state| state.counts.get(&key)) {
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
    use crate::inventory::ledger::Drop;

    #[test]
    fn new_month_shop_without_purchase_history_lists_current_month() {
        use prost::Message;
        let frame = proto::Sc16200::default().encode_to_vec();
        let projected = project_month_shop(&frame, None, 1_708_354_800, "JP").unwrap();
        let shop = proto::Sc16200::decode(projected.as_slice()).unwrap();
        assert_eq!(shop.month, 2);
        assert!(shop.core_shop_list.is_empty());
        assert!(shop.blue_shop_list.is_empty());
    }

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
    fn activity_ship_purchase_sends_shipinfo_push() {
        use prost::Message;
        let ship = proto::Shipinfo {
            id: 77,
            template_id: 301091,
            ..Default::default()
        };
        let reply = with_ship_updates(
            Reply::from(proto::Sc16202 {
                result: 0,
                drop_list: vec![proto::Dropinfo {
                    r#type: 4,
                    id: 301091,
                    number: 1,
                }],
            }),
            &[ship],
        );
        assert_eq!(reply.pushes.len(), 1);
        assert_eq!(reply.pushes[0].packet_id, 12042);
        let ships = proto::Sc12042::decode(reply.pushes[0].payload.as_slice()).unwrap();
        assert_eq!(ships.ship_list[0].id, 77);
        assert_eq!(ships.ship_list[0].template_id, 301091);
    }

    #[test]
    fn purchase_endpoints_never_grant_items() {
        assert_eq!(
            purchase(
                &test_ctx(),
                Commander(1),
                proto::Cs16001 { id: 12, number: 1 }
            )
            .map(|reply| reply.response),
            Some(proto::Sc16002 {
                result: 1,
                drop_list: Vec::new(),
            })
        );
        assert!(
            activity_purchase(
                &test_ctx(),
                Commander(1),
                proto::Cs16201 {
                    r#type: 1,
                    id: 12,
                    count: 1,
                }
            )
            .is_none()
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
        assert_eq!(response.response.result, 0);
        assert_eq!(response.response.drop_list[0].number, 6);
        assert_eq!(
            activity_purchase(&ctx, Commander(190001), request)
                .unwrap()
                .response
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
        let projected = project_month_shop(&payload, saved.month_shop.as_ref(), 0, "JP").unwrap();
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

    #[test]
    fn regular_shop_expands_food_storage_and_grants_weekly_pack_once() {
        use crate::login::{Region, snapshot::Snapshot};
        use crate::player::{
            commander_lookup::AuthenticatedProfile, gamedata::GameData, state::PlayerState,
        };
        use prost::Message;
        let (Some(snapshot_path), Some(data_path)) = (
            std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE"),
            std::env::var_os("SHOKAKU_TEST_GAMEDATA"),
        ) else {
            return;
        };
        let snapshot = Snapshot::load(snapshot_path, Region::Jp, 190001).unwrap();
        let data = GameData::load(std::path::PathBuf::from(data_path)).unwrap();
        let root = std::env::temp_dir().join(format!("normal-shop-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("state.json");
        let profile = AuthenticatedProfile {
            account_id: 190001,
            commander_id: 190001,
            level: 10,
        };
        let open =
            || PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
        std::fs::write(&path, r#"{"region":"JP","account_id":190001,"commander_id":190001,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
        let state = open();
        let commander = Commander(190001);
        let inventory = Inventory::from_login(
            snapshot.payload(11003).unwrap(),
            snapshot.payload(15001).unwrap(),
        )
        .unwrap();
        let before = proto::Sc19001::decode(snapshot.payload(19001).unwrap()).unwrap();
        let starting_ledger = inventory
            .grant(
                &Default::default(),
                &[Drop {
                    kind: DropKind::Resource,
                    id: 14,
                    count: 1_000,
                }],
            )
            .unwrap();
        assert!(
            state
                .write(Some(commander.0), |doc| {
                    doc.backyard = Some(crate::backyard::ops::BackyardState {
                        snapshot: proto::Sc19001 {
                            lv: 3,
                            floor_num: 1,
                            food_max_increase: 0,
                            food_max_increase_count: 0,
                            ..before.clone()
                        }
                        .encode_to_vec(),
                        ..Default::default()
                    });
                    doc.gm.get_or_insert_with(Default::default).commander_level = Some(10);
                    doc.inventory = Some(starting_ledger.clone());
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );
        let clock = crate::network::router::FixedClock(1_795_824_000);
        let ctx = Ctx {
            player_state: Some(&state),
            grant: None,
            snapshot: Some(&snapshot),
            gamedata: Some(&data),
            clock: &clock,
        };
        let buy = |id| {
            purchase(&ctx, commander, proto::Cs16001 { id, number: 1 })
                .unwrap()
                .response
        };
        assert_eq!(buy(5).result, 0);
        assert_eq!(buy(19).result, 0);
        assert_ne!(buy(19).result, 0);
        let pack = buy(60000);
        assert_eq!(pack.result, 0);
        assert!(
            pack.drop_list
                .iter()
                .any(|drop| drop.r#type == 1 && drop.id == 2 && drop.number == 4000)
        );
        assert_ne!(buy(60000).result, 0);
        drop(state);
        let state = open();
        state
            .read(Some(commander.0), |doc| {
                let saved =
                    proto::Sc19001::decode(doc.backyard.as_ref().unwrap().snapshot.as_slice())
                        .unwrap();
                assert_eq!(saved.floor_num, 2);
                assert_eq!(saved.food_max_increase, 2_000);
                assert_eq!(saved.food_max_increase_count, 1);
                let old = inventory.effective(&starting_ledger);
                let new = inventory.effective(doc.inventory.as_ref().unwrap());
                assert_eq!(
                    old.balance(DropKind::Resource, 14) - new.balance(DropKind::Resource, 14),
                    600
                );
                assert_eq!(
                    new.balance(DropKind::Resource, 2) - old.balance(DropKind::Resource, 2),
                    4_000
                );
            })
            .unwrap();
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
