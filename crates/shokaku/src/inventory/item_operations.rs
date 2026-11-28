use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{
        Cs15006, Cs15008, Cs15010, Cs15012, Dropinfo, Sc15003, Sc15007, Sc15009, Sc15011, Sc15013,
    },
};
use serde_json::Value;
use std::collections::BTreeMap;

const INVALID: u32 = 1;
const ITEM_DROP: u32 = 2;
const RESOURCE_DROP: u32 = 1;

pub struct Compose;
impl Packet for Compose {
    const REQUEST: u16 = 15006;
    const RESPONSE: u16 = 15007;
    type Request = Cs15006;
    type Response = Sc15007;
}

pub struct Sell;
impl Packet for Sell {
    const REQUEST: u16 = 15008;
    const RESPONSE: u16 = 15009;
    type Request = Cs15008;
    type Response = Sc15009;
}

pub struct ExchangeRing;
impl Packet for ExchangeRing {
    const REQUEST: u16 = 15010;
    const RESPONSE: u16 = 15011;
    type Request = Cs15010;
    type Response = Sc15011;
}

pub struct QuickExchangeBlueprint;
impl Packet for QuickExchangeBlueprint {
    const REQUEST: u16 = 15012;
    const RESPONSE: u16 = 15013;
    type Request = Cs15012;
    type Response = Sc15013;
}

fn inventory(ctx: &Ctx<'_>) -> Option<Inventory> {
    let snapshot = ctx.snapshot?;
    Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)
}

pub fn compose(ctx: &Ctx<'_>, commander: Commander, req: Cs15006) -> Option<Sc15007> {
    let result = (|| {
        let inventory = inventory(ctx)?;
        let item = ctx.gamedata?.item(req.id)?;
        let compose_number = item.compose_number?;
        let target_id = item.target_id?;
        if req.num == 0
            || compose_number == 0
            || target_id == 0
            || ctx.gamedata?.item(target_id).is_none()
        {
            return None;
        }
        let count = u64::from(compose_number).checked_mul(u64::from(req.num))?;
        let state = ctx.player_state?;
        Some(
            state
                .write(Some(commander.0), |doc| {
                    let ledger = doc.inventory.get_or_insert_with(Default::default);
                    let spent = inventory
                        .spend(
                            ledger,
                            &[Cost {
                                kind: DropKind::Item,
                                id: req.id,
                                count,
                            }],
                        )
                        .map_err(|_| ())?;
                    *ledger = inventory
                        .grant(
                            &spent,
                            &[Drop {
                                kind: DropKind::Item,
                                id: target_id,
                                count: u64::from(req.num),
                            }],
                        )
                        .map_err(|_| ())?;
                    Ok::<_, ()>(())
                })
                .is_some_and(|result| result.is_ok()),
        )
    })()
    .unwrap_or(false);
    Some(Sc15007 {
        result: u32::from(!result),
    })
}

pub fn sell(ctx: &Ctx<'_>, commander: Commander, req: Cs15008) -> Option<Sc15009> {
    if req.item_list.is_empty() {
        return Some(Sc15009 { result: 0 });
    }
    let result = (|| {
        let inventory = inventory(ctx)?;
        let mut counts = BTreeMap::<u32, u64>::new();
        let mut resources = BTreeMap::<u32, u64>::new();
        for item in req.item_list {
            if item.count == 0 {
                return Some(false);
            }
            let row = ctx.gamedata?.item(item.id)?;
            let price = row.price.as_ref()?.as_array()?;
            let resource = u32::try_from(price.first()?.as_u64()?).ok()?;
            let unit_price = price.get(1)?.as_u64()?;
            let count = counts.entry(item.id).or_default();
            *count = count.checked_add(u64::from(item.count))?;
            let gain = resources.entry(resource).or_default();
            *gain = gain.checked_add(unit_price.checked_mul(u64::from(item.count))?)?;
        }
        let costs = counts
            .into_iter()
            .map(|(id, count)| Cost {
                kind: DropKind::Item,
                id,
                count,
            })
            .collect::<Vec<_>>();
        let gains = resources
            .into_iter()
            .map(|(id, count)| Drop {
                kind: DropKind::Resource,
                id,
                count,
            })
            .collect::<Vec<_>>();
        Some(
            ctx.player_state?
                .write(Some(commander.0), |doc| {
                    let ledger = doc.inventory.get_or_insert_with(Default::default);
                    let spent = inventory.spend(ledger, &costs).map_err(|_| ())?;
                    *ledger = inventory.grant(&spent, &gains).map_err(|_| ())?;
                    Ok::<_, ()>(())
                })
                .is_some_and(|result| result.is_ok()),
        )
    })()
    .unwrap_or(false);
    Some(Sc15009 {
        result: u32::from(!result),
    })
}

pub fn exchange_ring(ctx: &Ctx<'_>, commander: Commander, req: Cs15010) -> Option<Sc15011> {
    let result = (|| {
        if req.id != 0 {
            return Some(false);
        }
        let description = ctx
            .gamedata?
            .gameset("vow_prop_conversion")?
            .description
            .as_ref()?
            .as_array()?;
        let ring = u32::try_from(description.first()?.as_u64()?).ok()?;
        let tiara = u32::try_from(description.get(1)?.as_u64()?).ok()?;
        let inventory = inventory(ctx)?;
        Some(
            ctx.player_state?
                .write(Some(commander.0), |doc| {
                    let ledger = doc.inventory.get_or_insert_with(Default::default);
                    let spent = inventory
                        .spend(
                            ledger,
                            &[Cost {
                                kind: DropKind::Item,
                                id: ring,
                                count: 1,
                            }],
                        )
                        .map_err(|_| ())?;
                    *ledger = inventory
                        .grant(
                            &spent,
                            &[Drop {
                                kind: DropKind::Item,
                                id: tiara,
                                count: 1,
                            }],
                        )
                        .map_err(|_| ())?;
                    Ok::<_, ()>(())
                })
                .is_some_and(|result| result.is_ok()),
        )
    })()
    .unwrap_or(false);
    Some(Sc15011 {
        result: u32::from(!result),
    })
}

fn values(value: &Value) -> Vec<u32> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()))
        .collect()
}

fn appointed_choices(item: &crate::player::gamedata::ItemStatistics) -> Vec<Vec<u32>> {
    item.usage_arg
        .as_ref()
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(values)
        .filter(|v| v.len() >= 3)
        .collect()
}

fn drops_to_proto(drops: &[Drop]) -> Option<Vec<Dropinfo>> {
    drops
        .iter()
        .map(|drop| {
            Some(Dropinfo {
                r#type: match drop.kind {
                    DropKind::Item => ITEM_DROP,
                    DropKind::Resource => RESOURCE_DROP,
                    DropKind::Unsupported(_) => return None,
                },
                id: drop.id,
                number: u32::try_from(drop.count).ok()?,
            })
        })
        .collect()
}

pub fn quick_exchange_blueprint(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: Cs15012,
) -> Option<Sc15013> {
    let inventory = inventory(ctx)?;
    let general = values(
        ctx.gamedata?
            .gameset("general_blueprint_list")?
            .description
            .as_ref()?,
    );
    let mut ret_list = Vec::with_capacity(req.use_list.len());
    for use_item in req.use_list {
        let mut drops = Vec::<Drop>::new();
        let result = if use_item.count == 0 || !general.contains(&use_item.id) {
            false
        } else if let Some(item) = ctx
            .gamedata?
            .item(use_item.id)
            .filter(|item| item.usage.as_deref() == Some("usage_drop_appointed"))
        {
            let options = appointed_choices(item);
            let chosen = options
                .iter()
                .find(|choice| choice.as_slice() == use_item.arg.as_slice());
            let Some(choice) = chosen else {
                ret_list.push(Sc15003 {
                    result: INVALID,
                    drop_list: Vec::new(),
                });
                continue;
            };
            let Some(count) = u64::from(choice[2]).checked_mul(u64::from(use_item.count)) else {
                ret_list.push(Sc15003 {
                    result: INVALID,
                    drop_list: Vec::new(),
                });
                continue;
            };
            if choice[0] != ITEM_DROP
                || choice[2] == 0
                || u32::try_from(count).is_err()
                || ctx.gamedata?.item(choice[1]).is_none()
            {
                ret_list.push(Sc15003 {
                    result: INVALID,
                    drop_list: Vec::new(),
                });
                continue;
            }
            drops.push(Drop {
                kind: DropKind::Item,
                id: choice[1],
                count,
            });
            ctx.player_state?
                .write(Some(commander.0), |doc| {
                    let ledger = doc.inventory.get_or_insert_with(Default::default);
                    let spent = inventory
                        .spend(
                            ledger,
                            &[Cost {
                                kind: DropKind::Item,
                                id: use_item.id,
                                count: u64::from(use_item.count),
                            }],
                        )
                        .map_err(|_| ())?;
                    *ledger = inventory.grant(&spent, &drops).map_err(|_| ())?;
                    Ok::<_, ()>(())
                })
                .is_some_and(|result| result.is_ok())
        } else {
            false
        };
        let drop_list = if result {
            drops_to_proto(&drops)?
        } else {
            Vec::new()
        };
        ret_list.push(Sc15003 {
            result: u32::from(!result),
            drop_list,
        });
    }
    Some(Sc15013 { ret_list })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appointed_choices_keep_the_full_configured_drop_tuple() {
        let item: crate::player::gamedata::ItemStatistics = serde_json::from_str(
            r#"{"name":"box","usage_arg":[[2,42001,1],[2,42002,1]],"usage":"usage_drop_appointed"}"#,
        ).unwrap();
        assert_eq!(
            appointed_choices(&item),
            vec![vec![2, 42001, 1], vec![2, 42002, 1]]
        );
    }
}
