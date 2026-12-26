use super::number;
use crate::{
    activity::permanent::timer_timestamp,
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::Ctx,
    player::{document::PlayerDocument, gamedata::GameData},
    proto::{Activityinfo, Cs11202, Dropinfo, Sc11200},
};
use serde_json::Value;
use std::collections::BTreeMap;

pub(super) const COUPON: u32 = 68;
pub(super) const SELECTABLE_SHOP: u32 = 119;
const META_SHOP: u32 = 7104;

pub(super) fn is_meta_shop(template: &Value) -> bool {
    template["type"].as_u64() == Some(u64::from(SELECTABLE_SHOP))
        && template["config_id"].as_u64() == Some(1)
}

pub(super) fn default_meta_activity(data: &GameData, id: u32) -> Option<Activityinfo> {
    let template = data.activity_template(id)?;
    (id == META_SHOP && is_meta_shop(template) && template["time"].as_str() == Some("always"))
        .then_some(Activityinfo {
            id,
            stop_time: 0,
            ..Default::default()
        })
}

pub(crate) fn add_meta_activity(packet: &mut Sc11200, data: &GameData) {
    if !packet.activity_list.iter().any(|info| info.id == META_SHOP)
        && let Some(info) = default_meta_activity(data, META_SHOP)
    {
        packet.activity_list.push(info);
    }
}

fn list(value: &Value) -> Vec<&Value> {
    crate::shop::shop_config::sequence(value)
}

pub(super) fn coupon(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    inv: &Inventory,
    info: &mut Activityinfo,
    req: &Cs11202,
) -> Result<Vec<Dropinfo>, ()> {
    let shop_id = req.arg1.ok_or(())?;
    let row = ctx
        .gamedata
        .ok_or(())?
        .world_config("activity_event_shop_discount", info.id)
        .ok_or(())?;
    let next = info.data2.unwrap_or_default().checked_add(1).ok_or(())?;
    if req.cmd != 1
        || req.arg2.unwrap_or(1) != 1
        || next > info.data1.unwrap_or_default()
        || !list(&row["shop_list"])
            .into_iter()
            .any(|id| number(id) == Some(shop_id))
    {
        return Err(());
    }
    let award = crate::shop::skin_coupon::buy_discounted(
        ctx,
        doc,
        inv,
        shop_id,
        number(&row["discount_price"]).ok_or(())?,
        None,
    )?;
    info.data2 = Some(next);
    Ok(vec![award])
}

pub(super) fn meta(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    inv: &Inventory,
    info: &mut Activityinfo,
    req: &Cs11202,
) -> Result<Vec<Dropinfo>, ()> {
    let data = ctx.gamedata.ok_or(())?;
    let id = req.arg1.ok_or(())?;
    let quantity = req.arg2.filter(|&n| n != 0).ok_or(())?;
    let goods = data.world_config("activity_shop_template", id).ok_or(())?;
    if req.cmd != 1 || number(&goods["activity"]) != Some(info.id) {
        return Err(());
    }
    let roster = crate::login::roster::Roster::new(ctx.snapshot.ok_or(())?, ctx.grant, doc);
    let groups = roster
        .owned_ship_templates()
        .into_iter()
        .filter_map(|id| data.ship_template(id).map(|ship| ship.group_type))
        .collect::<std::collections::BTreeSet<_>>();
    for rule in list(&goods["limit_args"]) {
        let first = rule.get(0).ok_or(())?;
        let arg = rule.get(1).ok_or(())?;
        let allowed = match (first.as_u64(), first.as_str()) {
            (Some(1), _) => number(arg).is_some_and(|group| groups.contains(&group)),
            (Some(2), _) => timer_timestamp(arg, &doc.region)
                .is_some_and(|start| start <= ctx.clock.unix_seconds()),
            (_, Some("uniqueship")) => {
                quantity == 1 && number(arg).is_some_and(|group| !groups.contains(&group))
            }
            _ => false,
        };
        if !allowed {
            return Err(());
        }
    }
    let awards = meta_awards(goods, req, quantity)?;
    record_meta_purchase(info, id, quantity, number(&goods["num_limit"]).ok_or(())?)?;
    let price = u64::from(number(&goods["resource_num"]).ok_or(())?) * u64::from(quantity);
    let cost = Cost {
        kind: DropKind::from_lua(number(&goods["resource_category"]).ok_or(())?),
        id: number(&goods["resource_type"]).ok_or(())?,
        count: price,
    };
    let costs = if price == 0 {
        &[][..]
    } else {
        std::slice::from_ref(&cost)
    };
    doc.inventory = Some(
        inv.spend(&doc.inventory.clone().unwrap_or_default(), costs)
            .map_err(|_| ())?,
    );
    Ok(awards)
}

fn meta_awards(goods: &Value, req: &Cs11202, quantity: u32) -> Result<Vec<Dropinfo>, ()> {
    let allowed = list(&goods["commodity_id_list"]);
    let fixed = number(&goods["commodity_id"]).ok_or(())?;
    let kind = number(&goods["commodity_type"]).ok_or(())?;
    let unit = number(&goods["num"]).ok_or(())?;
    let mut picked = BTreeMap::<u32, u32>::new();
    if allowed.is_empty() && req.kvargs1.is_empty() && fixed != 0 {
        picked.insert(fixed, quantity);
    } else {
        let mut remaining = quantity;
        for pair in &req.kvargs1 {
            if pair.value == 0
                || !(if allowed.is_empty() {
                    fixed != 0 && fixed == pair.key
                } else {
                    allowed.iter().any(|id| number(id) == Some(pair.key))
                })
            {
                return Err(());
            }
            remaining = remaining.checked_sub(pair.value).ok_or(())?;
            *picked.entry(pair.key).or_default() += pair.value;
        }
        if remaining != 0 {
            return Err(());
        }
    }
    picked
        .into_iter()
        .map(|(id, count)| {
            Ok(Dropinfo {
                r#type: kind,
                id,
                number: unit.checked_mul(count).ok_or(())?,
            })
        })
        .collect()
}

fn record_meta_purchase(
    info: &mut Activityinfo,
    id: u32,
    quantity: u32,
    limit: u32,
) -> Result<(), ()> {
    let index = info.data1_list.iter().position(|&shop_id| shop_id == id);
    let previous = index
        .and_then(|i| info.data2_list.get(i))
        .copied()
        .unwrap_or_default();
    let next = previous.checked_add(quantity).ok_or(())?;
    if limit != 0 && next > limit {
        return Err(());
    }
    let index = index.unwrap_or_else(|| {
        let index = info.data1_list.len();
        info.data1_list.push(id);
        index
    });
    if info.data2_list.len() <= index {
        info.data2_list.resize(index + 1, 0);
    }
    info.data2_list[index] = next;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::Kvdata;
    use prost::Message;
    use serde_json::json;

    #[test]
    #[ignore = "needs SHOKAKU_TEST_GAMEDATA"]
    fn jp_shop_exchanges_persist_costs_rewards_and_activity_counters() {
        use crate::{
            inventory::{item_transform_packets::use_item, ledger::Drop},
            login::{
                Region,
                new_account::{NewAccount, generate_created_without_data},
            },
            network::router::{Commander, FixedClock},
            player::state::PlayerState,
            proto::Cs15002,
        };
        let data_path =
            std::env::var_os("SHOKAKU_TEST_GAMEDATA").expect("SHOKAKU_TEST_GAMEDATA is not set");
        let data = GameData::load(data_path).unwrap();
        let account_id = 71;
        let now = 1_795_854_300;
        let snapshot = generate_created_without_data(
            NewAccount {
                name: "ShopTest".into(),
                ship_id: 101171,
                account_id,
                now,
            },
            Region::Jp,
        )
        .unwrap();
        let profile = snapshot.authenticated_profile(account_id).unwrap();
        let inv = Inventory::starting(&snapshot).unwrap();
        let ledger = inv
            .grant(
                &Default::default(),
                &[
                    Drop {
                        kind: DropKind::Item,
                        id: 21000,
                        count: 10,
                    },
                    Drop {
                        kind: DropKind::Item,
                        id: 59551,
                        count: 1,
                    },
                    Drop {
                        kind: DropKind::Item,
                        id: 81212,
                        count: 1,
                    },
                    Drop {
                        kind: DropKind::Resource,
                        id: 14,
                        count: 520,
                    },
                    Drop {
                        kind: DropKind::Resource,
                        id: 3,
                        count: 6000,
                    },
                ],
            )
            .unwrap();
        let starting = inv.effective(&ledger);
        let dir =
            std::env::temp_dir().join(format!("shokaku-shop-exchange-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("player.json");
        let coupon = Activityinfo {
            id: 50500,
            data1: Some(1),
            data2: Some(0),
            ..Default::default()
        };
        let doc = PlayerDocument {
            account_id,
            commander_id: profile.commander_id,
            region: "JP".into(),
            inventory: Some(ledger),
            activity_permanent: Some(super::super::PermanentState {
                running: [coupon.id].into(),
                fleets: [(coupon.id, coupon.encode_to_vec())].into(),
                ..Default::default()
            }),
            ..Default::default()
        };
        std::fs::write(&path, serde_json::to_vec(&doc).unwrap()).unwrap();
        let clock = FixedClock(now);
        {
            let state =
                PlayerState::load(&path, Region::Jp, profile, snapshot.owned_ship_ids()).unwrap();
            let ctx = Ctx {
                player_state: Some(&state),
                grant: None,
                snapshot: Some(&snapshot),
                gamedata: Some(&data),
                clock: &clock,
            };
            let commander = Commander(account_id);
            let meta = super::super::route(
                &ctx,
                commander,
                Cs11202 {
                    activity_id: META_SHOP,
                    cmd: 1,
                    arg1: Some(12011),
                    arg2: Some(2),
                    kvargs1: vec![
                        Kvdata {
                            key: 21101,
                            value: 1,
                        },
                        Kvdata {
                            key: 21111,
                            value: 1,
                        },
                    ],
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(meta.response.result, 0);
            assert_eq!(
                meta.response
                    .award_list
                    .iter()
                    .map(|award| (award.id, award.number))
                    .collect::<Vec<_>>(),
                [(21101, 5), (21111, 5)]
            );

            let coupon_request = Cs11202 {
                activity_id: coupon.id,
                cmd: 1,
                arg1: Some(70601),
                arg2: Some(1),
                ..Default::default()
            };
            let response = super::super::route(&ctx, commander, coupon_request.clone())
                .unwrap()
                .response;
            assert_eq!(response.result, 0);
            assert_eq!(
                response.award_list,
                [Dropinfo {
                    r#type: 7,
                    id: 102221,
                    number: 1
                }]
            );
            assert_ne!(
                super::super::route(&ctx, commander, coupon_request)
                    .unwrap()
                    .response
                    .result,
                0
            );

            let voucher = use_item(
                &ctx,
                commander,
                Cs15002 {
                    id: 59551,
                    count: 1,
                    arg: vec![70170],
                },
            )
            .unwrap();
            assert_eq!(voucher.result, 0);
            assert_eq!(
                voucher.drop_list,
                [Dropinfo {
                    r#type: 7,
                    id: 207033,
                    number: 1
                }]
            );

            use crate::shop::{arena, arena_refresh, normal};
            let purchase = || {
                normal::purchase(
                    &ctx,
                    commander,
                    crate::proto::Cs16001 {
                        id: 43003,
                        number: 1,
                    },
                )
                .unwrap()
                .response
                .result
            };
            let stock = || {
                arena::route(
                    &ctx,
                    commander,
                    arena::MilitaryShopRequest { r#type: Some(0) },
                )
                .unwrap()
                .arena_shop_list
            };
            assert_eq!(purchase(), 0);
            assert_ne!(purchase(), 0);
            assert_eq!(
                stock()
                    .iter()
                    .find(|row| row.shop_id == Some(43003))
                    .unwrap()
                    .count,
                Some(1)
            );
            let refresh =
                arena_refresh::route(&ctx, commander, crate::proto::Cs18102 { r#type: 0 }).unwrap();
            assert_eq!(refresh.result, 0);
            assert_eq!(
                refresh
                    .arena_shop_list
                    .iter()
                    .map(|row| (row.shop_id, row.count))
                    .collect::<Vec<_>>(),
                stock()
                    .iter()
                    .map(|row| (row.shop_id.unwrap(), row.count.unwrap()))
                    .collect::<Vec<_>>()
            );
            assert_eq!(purchase(), 0);
            assert_eq!(
                stock()
                    .iter()
                    .find(|row| row.shop_id == Some(43003))
                    .unwrap()
                    .count,
                Some(1)
            );

            let pack = use_item(
                &ctx,
                commander,
                Cs15002 {
                    id: 81212,
                    count: 1,
                    arg: Vec::new(),
                },
            )
            .unwrap();
            assert_eq!(pack.result, 0);
            assert_eq!(
                pack.drop_list
                    .iter()
                    .filter(|award| award.r#type == 7)
                    .count(),
                1
            );
            assert!(pack.drop_list.contains(&Dropinfo {
                r#type: 2,
                id: 15008,
                number: 20
            }));
            assert!(!pack.drop_list.iter().any(|award| award.id == 86212));
        }

        let saved: PlayerDocument = serde_json::from_value(serde_json::Value::Object(
            crate::player::database::inspect(&path).unwrap().unwrap(),
        ))
        .unwrap();
        let balance = inv.effective(saved.inventory.as_ref().unwrap());
        assert_eq!(
            balance.balance(DropKind::Item, 21000),
            starting.balance(DropKind::Item, 21000) - 10
        );
        assert_eq!(
            balance.balance(DropKind::Item, 21101),
            starting.balance(DropKind::Item, 21101) + 5
        );
        assert_eq!(
            balance.balance(DropKind::Item, 21111),
            starting.balance(DropKind::Item, 21111) + 5
        );
        assert_eq!(balance.balance(DropKind::Item, 59551), 0);
        assert_eq!(balance.balance(DropKind::Item, 81212), 0);
        assert_eq!(
            balance.balance(DropKind::Resource, 14),
            starting.balance(DropKind::Resource, 14) - 520
        );
        assert!(
            saved
                .gm
                .unwrap()
                .skins
                .is_superset(&[102221, 207033].into())
        );
        let mut login = Sc11200 {
            activity_list: vec![coupon],
            ..Default::default()
        };
        add_meta_activity(&mut login, &data);
        saved
            .activity_permanent
            .unwrap()
            .project_operations(&mut login.activity_list);
        assert_eq!(login.activity_list[0].data2, Some(1));
        assert_eq!(login.activity_list[1].data1_list, [12011]);
        assert_eq!(login.activity_list[1].data2_list, [2]);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(dir.join("player.redb")).unwrap();
        std::fs::remove_file(dir.join("player.redb.lock")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn meta_exchange_validates_selection_and_preserves_purchase_limit_in_login() {
        let goods = json!({"commodity_id": 0, "commodity_id_list": [21101, 21111], "commodity_type": 2, "num": 5});
        let mut req = Cs11202 {
            kvargs1: vec![
                Kvdata {
                    key: 21101,
                    value: 1,
                },
                Kvdata {
                    key: 21111,
                    value: 2,
                },
            ],
            ..Default::default()
        };
        let awards = meta_awards(&goods, &req, 3).unwrap();
        assert_eq!(
            awards
                .iter()
                .map(|award| (award.id, award.number))
                .collect::<Vec<_>>(),
            [(21101, 5), (21111, 10)]
        );
        assert!(meta_awards(&goods, &req, 2).is_err());
        req.kvargs1[1].key = 21102;
        assert!(meta_awards(&goods, &req, 3).is_err());

        let mut info = Activityinfo {
            id: META_SHOP,
            ..Default::default()
        };
        record_meta_purchase(&mut info, 12011, 3, 4).unwrap();
        assert!(record_meta_purchase(&mut info, 12011, 2, 4).is_err());
        let mut state = super::super::PermanentState::default();
        state
            .operation_activities
            .insert(info.id, info.encode_to_vec());
        let mut login = [Activityinfo {
            id: META_SHOP,
            ..Default::default()
        }];
        state.project_operations(&mut login);
        assert_eq!(
            (
                login[0].data1_list.as_slice(),
                login[0].data2_list.as_slice()
            ),
            (&[12011][..], &[3][..])
        );
    }
}
