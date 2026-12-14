#[cfg(test)]
use super::normal::purchase;
use super::shop_config::sequence;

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    calendar: Option<Calendar>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Calendar {
    month: u32,
    monthly: [Vec<(u32, u32)>; 2],
    normal_order: Vec<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    extra: BTreeMap<usize, u32>,
}

impl MonthShopState {
    pub(crate) fn import(&mut self, payload: &[u8]) -> Option<()> {
        let packet = proto::Sc16200::decode(payload).ok()?;
        let pairs = |v: Vec<proto::Shopinfo>| {
            v.into_iter()
                .map(|r| (r.shop_id, r.pay_count))
                .collect::<Vec<_>>()
        };
        let normal = pairs(packet.normal_shop_list);
        let mut seen = std::collections::BTreeSet::new();
        let calendar = Calendar {
            month: packet.month,
            monthly: [pairs(packet.core_shop_list), pairs(packet.blue_shop_list)],
            normal_order: normal.iter().map(|(id, _)| *id).collect(),
            extra: normal
                .iter()
                .enumerate()
                .filter_map(|(i, (id, n))| (!seen.insert(*id)).then_some((i, *n)))
                .collect(),
        };
        let mut counts = self.counts.clone();
        for (key, group) in &mut counts {
            let kind = key % 10;
            if *key >= 10 && matches!(kind, 1 | 2) && (key / 10 - 1) % 12 + 1 == calendar.month {
                let mut distinct = std::collections::BTreeSet::new();
                for &(id, count) in &calendar.monthly[(kind - 1) as usize] {
                    if !distinct.insert(id) {
                        continue;
                    }
                    let n = group.entry(id).or_default();
                    *n = n.checked_add(count)?;
                }
            }
        }
        let group = counts.entry(3).or_default();
        let mut distinct = std::collections::BTreeSet::new();
        for (id, count) in normal {
            if !distinct.insert(id) {
                continue;
            }
            let n = group.entry(id).or_default();
            *n = n.checked_add(count)?;
        }
        self.counts = counts;
        self.calendar = Some(calendar);
        Some(())
    }

    pub(crate) fn current(&self) -> bool {
        self.calendar.is_some()
    }

    pub(crate) fn login_month(&self, month: u32, captured: Option<u32>) -> u32 {
        captured
            .filter(|captured| {
                self.calendar.as_ref().is_some_and(|calendar| {
                    calendar.month == captured % 12 + 1
                        && calendar.monthly.iter().any(|list| !list.is_empty())
                }) && [1, 2]
                    .iter()
                    .all(|kind| !self.counts.contains_key(&((month + 1) * 10 + kind)))
            })
            .unwrap_or(month)
    }

    fn seed_month(&mut self, month: u32, kind: u32, key: u32) {
        if let Some(calendar) = &self.calendar
            && calendar.month == month % 12 + 1
            && matches!(kind, 1 | 2)
        {
            self.counts.entry(key).or_insert_with(|| {
                calendar.monthly[(kind - 1) as usize]
                    .iter()
                    .rev()
                    .copied()
                    .collect()
            });
        }
    }

    pub(crate) fn packet(&self, month: u32) -> Option<proto::Sc16200> {
        let calendar = self.calendar.as_ref()?;
        let monthly = |kind: u32| {
            let initial = if calendar.month == month % 12 + 1 {
                &calendar.monthly[(kind - 1) as usize][..]
            } else {
                &[]
            };
            let key = (month + 1) * 10 + kind;
            let Some(rows) = self.counts.get(&key) else {
                return initial
                    .iter()
                    .map(|&(shop_id, pay_count)| proto::Shopinfo { shop_id, pay_count })
                    .collect();
            };
            shop_list(initial.iter().copied(), rows)
        };
        Some(proto::Sc16200 {
            month: month % 12 + 1,
            core_shop_list: monthly(1),
            blue_shop_list: monthly(2),
            normal_shop_list: shop_list(
                calendar
                    .normal_order
                    .iter()
                    .enumerate()
                    .map(|(i, &id)| (id, calendar.extra.get(&i).copied().unwrap_or(0))),
                self.counts.get(&3)?,
            ),
        })
    }
    pub fn valid(&self) -> bool {
        self.counts.len() <= 256 + usize::from(self.calendar.is_some())
            && self.counts.iter().all(|(&key, rows)| {
                let initial = self.calendar.as_ref().map_or(0, |calendar| {
                    if key == 3 {
                        calendar.normal_order.len()
                    } else if key >= 10
                        && matches!(key % 10, 1 | 2)
                        && (key / 10 - 1) % 12 + 1 == calendar.month
                    {
                        calendar.monthly[(key % 10 - 1) as usize].len()
                    } else {
                        0
                    }
                });
                rows.len().saturating_sub(initial) <= 4096
            })
    }
}

fn shop_list(
    order: impl Iterator<Item = (u32, u32)>,
    rows: &BTreeMap<u32, u32>,
) -> Vec<proto::Shopinfo> {
    let mut seen = std::collections::BTreeSet::new();
    let mut result = Vec::new();
    for (id, duplicate) in order {
        let n = if seen.insert(id) {
            rows.get(&id).copied()
        } else {
            Some(duplicate)
        };
        if let Some(pay_count) = n {
            result.push(proto::Shopinfo {
                shop_id: id,
                pay_count,
            });
        }
    }
    result.extend(
        rows.iter()
            .filter(|(id, _)| !seen.contains(id))
            .map(|(&shop_id, &pay_count)| proto::Shopinfo { shop_id, pay_count }),
    );
    result
}

pub struct ActivityPurchase;
impl Packet for ActivityPurchase {
    const REQUEST: u16 = 16201;
    const RESPONSE: u16 = 16202;
    type Request = proto::Cs16201;
    type Response = proto::Sc16202;
}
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
    let inventory = Inventory::starting(snapshot)?;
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
        if !state.current() {
            state.import(snapshot.payload(16200).ok_or(())?).ok_or(())?;
        }
        state.seed_month(month, req.r#type, key);
        let bought = state
            .counts
            .entry(key)
            .or_default()
            .entry(req.id)
            .or_default();
        let limit = number(goods, "num_limit");
        if req.r#type != 4 && limit != 0 && bought.saturating_add(req.count) > limit {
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
            .reward_ships()
            .map(|(id, _)| *id)
            .collect::<std::collections::BTreeSet<_>>();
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
            .reward_ships()
            .map(|(_, body)| body)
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
    let month = crate::minigame::game_room_settlement::month(now, region);
    if let Some(state) = state.filter(|state| state.current()) {
        return Some(state.packet(month)?.encode_to_vec());
    }
    let mut message = proto::Sc16200::decode(payload).ok()?;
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

    #[test]
    fn imported_month_retains_purchases_until_current_month_has_its_own() {
        let captured = crate::minigame::game_room_settlement::month(0, "JP");
        let next = captured + 1;
        let mut state = MonthShopState {
            counts: BTreeMap::from([((captured + 1) * 10 + 1, BTreeMap::from([(501, 2)]))]),
            ..Default::default()
        };
        let baseline = proto::Sc16200 {
            month: captured % 12 + 1,
            core_shop_list: vec![proto::Shopinfo {
                shop_id: 501,
                pay_count: 1,
            }],
            ..Default::default()
        };
        state.import(&baseline.encode_to_vec()).unwrap();
        let projected = state
            .packet(state.login_month(next, Some(captured)))
            .unwrap();
        assert_eq!(projected.month, baseline.month);
        assert_eq!(projected.core_shop_list[0].pay_count, 3);
        state
            .counts
            .insert((next + 1) * 10 + 1, BTreeMap::from([(502, 1)]));
        let projected = state
            .packet(state.login_month(next, Some(captured)))
            .unwrap();
        assert_eq!(projected.month, next % 12 + 1);
        assert_eq!(
            projected.core_shop_list,
            [proto::Shopinfo {
                shop_id: 502,
                pay_count: 1
            }]
        );
    }

    static CLOCK: crate::network::router::FixedClock = crate::network::router::FixedClock(0);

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
        let base = Inventory::starting(&snapshot).unwrap();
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
        let base = Inventory::starting(&snapshot).unwrap();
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
