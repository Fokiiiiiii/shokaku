use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    login::roster::Roster,
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::PlayerDocument,
    proto,
};
use prost::Message;
use serde_json::Value;

const RESULT_OK: u32 = 0;
const RESULT_FAILED: u32 = 1;
const CURRENCY_GEMS: u32 = 4;
const RESOURCE_DORM_MONEY: u32 = 6;
const SETTLEMENT_SECONDS: u32 = 15 * 60;
const EXP_PER_SETTLEMENT: u32 = 100;
const FOOD_PER_SHIP_SETTLEMENT: u32 = 1;

pub struct BuyFurniture;
impl Packet for BuyFurniture {
    const REQUEST: u16 = 19006;
    const RESPONSE: u16 = 19007;
    type Request = proto::Cs19006;
    type Response = proto::Sc19007;
}

pub struct ShipExp;
impl Packet for ShipExp {
    const REQUEST: u16 = 19026;
    const RESPONSE: u16 = 19027;
    type Request = proto::Cs19026;
    type Response = proto::Sc19027;
}

pub struct Visit;
impl Packet for Visit {
    const REQUEST: u16 = 19101;
    const RESPONSE: u16 = 19102;
    type Request = proto::Cs19101;
    type Response = proto::Sc19102;
}

pub fn rank_self(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs18203,
) -> Option<proto::Sc18204> {
    const COLLECTION_RANK_TYPE: u32 = 2;
    if request.r#type != COLLECTION_RANK_TYPE {
        return Some(proto::Sc18204 { point: 0, rank: 0 });
    }
    let (Some(snapshot), Some(state), Some(gamedata)) =
        (ctx.snapshot, ctx.player_state, ctx.gamedata)
    else {
        return Some(proto::Sc18204 { point: 0, rank: 0 });
    };
    let document = state.read(Some(commander.0), |doc| doc.clone())?;
    let roster = Roster::new(snapshot, ctx.grant, &document);
    let groups: std::collections::BTreeSet<_> = roster
        .owned_ids()
        .iter()
        .filter_map(|id| roster.ship(*id))
        .filter_map(|ship| gamedata.ship_template(ship.template_id))
        .map(|template| template.group_type)
        .filter(|group| *group != 0)
        .collect();
    Some(proto::Sc18204 {
        point: u32::try_from(groups.len()).unwrap_or(u32::MAX),
        rank: 1,
    })
}

pub fn buy_furniture(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19006,
) -> Option<proto::Sc19007> {
    let Some(snapshot) = ctx.snapshot else {
        return Some(proto::Sc19007 {
            result: RESULT_FAILED,
        });
    };
    let Some(state) = ctx.player_state else {
        return Some(proto::Sc19007 {
            result: RESULT_FAILED,
        });
    };
    let Some(gamedata) = ctx.gamedata else {
        return Some(proto::Sc19007 {
            result: RESULT_FAILED,
        });
    };
    let result = state.write(Some(commander.0), |doc| {
        if request.furniture_id.is_empty()
            || !matches!(request.currency, CURRENCY_GEMS | RESOURCE_DORM_MONEY)
        {
            return Ok::<u32, ()>(RESULT_FAILED);
        }
        let Some(mut dorm) = read_dorm(ctx, doc) else {
            return Ok(RESULT_FAILED);
        };
        let mut total = 0u64;
        let mut additions = std::collections::BTreeMap::<u32, u32>::new();
        for &id in &request.furniture_id {
            let Some(shop) = gamedata.backyard_config("furniture_shop_template", id) else {
                return Ok(RESULT_FAILED);
            };
            let Some(furniture) = gamedata.backyard_config("furniture_data_template", id) else {
                return Ok(RESULT_FAILED);
            };
            if furniture.get("not_for_sale").and_then(Value::as_u64) == Some(1) {
                return Ok(RESULT_FAILED);
            }
            let price_key = if request.currency == CURRENCY_GEMS {
                "gem_price"
            } else {
                "dorm_icon_price"
            };
            let Some(price) = shop
                .get(price_key)
                .and_then(Value::as_u64)
                .filter(|p| *p > 0)
            else {
                return Ok(RESULT_FAILED);
            };
            total = match total.checked_add(price) {
                Some(value) => value,
                None => return Ok(RESULT_FAILED),
            };
            let count = additions.entry(id).or_default();
            *count = match count.checked_add(1) {
                Some(value) => value,
                None => return Ok(RESULT_FAILED),
            };
        }
        let Some(resources) = snapshot.payload(11003) else {
            return Ok(RESULT_FAILED);
        };
        let Some(items) = snapshot.payload(15001) else {
            return Ok(RESULT_FAILED);
        };
        let Some(base) = Inventory::from_login(resources, items) else {
            return Ok(RESULT_FAILED);
        };
        let ledger = doc.inventory.clone().unwrap_or_default();
        let Ok(next_ledger) = base.spend(
            &ledger,
            &[Cost {
                kind: DropKind::Resource,
                id: request.currency,
                count: total,
            }],
        ) else {
            return Ok(RESULT_FAILED);
        };
        for (id, amount) in additions {
            if let Some(furniture) = dorm
                .furniture_id_list
                .iter_mut()
                .find(|furniture| furniture.id == id)
            {
                let Some(count) = furniture.count.checked_add(amount) else {
                    return Ok(RESULT_FAILED);
                };
                furniture.count = count;
            } else {
                dorm.furniture_id_list.push(proto::Furnitureinfo {
                    id,
                    count: amount,
                    get_time: Some(ctx.clock.unix_seconds()),
                });
            }
        }
        dorm.furniture_id_list.sort_by_key(|furniture| furniture.id);
        doc.inventory = (!next_ledger.deltas.is_empty()).then_some(next_ledger);
        save_dorm(doc, &dorm);
        Ok(RESULT_OK)
    });
    Some(proto::Sc19007 {
        result: result
            .map(|value| value.unwrap_or(RESULT_FAILED))
            .unwrap_or(RESULT_FAILED),
    })
}

pub fn settle_ship_exp(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19026,
) -> Option<proto::Sc19027> {
    let (Some(_snapshot), Some(state)) = (ctx.snapshot, ctx.player_state) else {
        return Some(proto::Sc19027 {
            exp: 0,
            food: 0,
            next_timestamp: ctx.clock.unix_seconds().saturating_add(SETTLEMENT_SECONDS),
        });
    };
    let now = ctx.clock.unix_seconds();
    let result = state.write(Some(commander.0), |doc| {
        let Some(mut dorm) = read_dorm(ctx, doc) else {
            return Ok::<proto::Sc19027, ()>(proto::Sc19027 {
                exp: 0,
                food: 0,
                next_timestamp: now.saturating_add(SETTLEMENT_SECONDS),
            });
        };
        if request.r#type != 0 {
            return Ok(no_settlement(&dorm));
        }
        let training = dorm.ship_list.iter().filter(|ship| ship.floor == 1).count();
        let period = ctx
            .gamedata
            .and_then(|data| data.backyard_config("dorm_data_template", dorm.lv))
            .and_then(|row| row.get("time"))
            .and_then(Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| *value > 0)
            .unwrap_or(SETTLEMENT_SECONDS);
        let start = if dorm.load_time == 0 {
            now
        } else {
            dorm.load_time
        };
        let ticks = if training == 0 || now <= start {
            0
        } else {
            u64::from((now - start) / period)
        };
        let (exp, food) = ctx
            .gamedata
            .map(|data| {
                configured_settlement_reward(data, &dorm, ticks, training, snapshot_level(ctx))
            })
            .unwrap_or_else(|| settlement_reward(ticks, dorm.food, training));
        let advanced = ticks.saturating_mul(u64::from(period));
        let loaded = u64::from(start)
            .saturating_add(advanced)
            .min(u64::from(u32::MAX)) as u32;
        dorm.food = dorm.food.saturating_sub(food);
        dorm.load_time = loaded;
        dorm.next_timestamp = loaded.saturating_add(period);
        dorm.load_exp = 0;
        dorm.load_food = 0;
        save_dorm(doc, &dorm);
        Ok(proto::Sc19027 {
            exp,
            food,
            next_timestamp: dorm.next_timestamp,
        })
    });
    Some(result.and_then(Result::ok).unwrap_or(proto::Sc19027 {
        exp: 0,
        food: 0,
        next_timestamp: now.saturating_add(SETTLEMENT_SECONDS),
    }))
}

pub fn visit(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19101,
) -> Option<proto::Sc19102> {
    let dorm = match (request.user_id, ctx.player_state) {
        (0, _) => None,
        (target, Some(state)) => state
            .read(Some(commander.0), |doc| {
                if target == doc.commander_id {
                    return crate::backyard::ops::read_snapshot(ctx, doc);
                }
                let friend = doc.friend_social.as_ref().is_some_and(|social| {
                    social.friends.iter().any(|bytes| {
                        proto::FriendInfo::decode(bytes.as_slice())
                            .is_ok_and(|profile| profile.id == target)
                    })
                }) || (doc.friend_social.is_none()
                    && ctx
                        .snapshot
                        .and_then(|snapshot| proto::Sc50000::decode(snapshot.payload(50000)?).ok())
                        .is_some_and(|social| {
                            social
                                .friend_list
                                .iter()
                                .any(|profile| profile.id == target)
                        }));
                if !friend {
                    return None;
                }
                proto::Sc19001::decode(
                    doc.local_peers
                        .get(&target)?
                        .backyard
                        .as_ref()?
                        .snapshot
                        .as_slice(),
                )
                .ok()
            })
            .flatten(),
        (target, None) => ctx.snapshot.and_then(|snapshot| {
            let profile = snapshot.authenticated_profile(commander.0)?;
            if target != profile.commander_id {
                return None;
            }
            proto::Sc19001::decode(snapshot.payload(19001)?).ok()
        }),
    };
    let Some(dorm) = dorm.filter(|dorm| dorm.lv > 0) else {
        return Some(proto::Sc19102::default());
    };
    Some(proto::Sc19102 {
        lv: dorm.lv,
        food: dorm.food,
        food_max_increase: dorm.food_max_increase,
        food_max_increase_count: dorm.food_max_increase_count,
        ship_list: dorm.ship_list,
        furniture_id_list: dorm.furniture_id_list,
        floor_num: dorm.floor_num,
        exp_pos: dorm.exp_pos,
        furniture_put_list: dorm.furniture_put_list,
        name: dorm.name,
    })
}

fn read_dorm(ctx: &Ctx<'_>, doc: &PlayerDocument) -> Option<proto::Sc19001> {
    if let Some(state) = &doc.backyard {
        if !state.valid() {
            return None;
        }
        proto::Sc19001::decode(state.snapshot.as_slice()).ok()
    } else {
        proto::Sc19001::decode(ctx.snapshot?.payload(19001)?).ok()
    }
}

fn save_dorm(doc: &mut PlayerDocument, dorm: &proto::Sc19001) {
    doc.backyard = Some(crate::backyard::ops::BackyardState {
        snapshot: dorm.encode_to_vec(),
        ship_intimacy: doc
            .backyard
            .as_ref()
            .map(|state| state.ship_intimacy.clone())
            .unwrap_or_default(),
    });
}

fn no_settlement(dorm: &proto::Sc19001) -> proto::Sc19027 {
    proto::Sc19027 {
        exp: 0,
        food: 0,
        next_timestamp: dorm.next_timestamp,
    }
}

fn settlement_reward(ticks: u64, available_food: u32, training_ships: usize) -> (u32, u32) {
    if training_ships == 0 || ticks == 0 {
        return (0, 0);
    }
    let food_per_tick = (training_ships as u64).saturating_mul(u64::from(FOOD_PER_SHIP_SETTLEMENT));
    let fed_ticks = ticks.min(u64::from(available_food) / food_per_tick);
    let exp = fed_ticks
        .saturating_mul(u64::from(EXP_PER_SETTLEMENT))
        .min(u64::from(u32::MAX)) as u32;
    let food = fed_ticks
        .saturating_mul(food_per_tick)
        .min(u64::from(u32::MAX)) as u32;
    (exp, food)
}

fn snapshot_level(ctx: &Ctx<'_>) -> u32 {
    ctx.snapshot
        .and_then(|snapshot| snapshot.payload(11003))
        .and_then(|payload| proto::Sc11003::decode(payload).ok())
        .map(|profile| profile.level)
        .unwrap_or(1)
}

fn configured_settlement_reward(
    gamedata: &crate::player::gamedata::GameData,
    dorm: &proto::Sc19001,
    ticks: u64,
    training_ships: usize,
    commander_level: u32,
) -> (u32, u32) {
    if training_ships == 0 || ticks == 0 {
        return (0, 0);
    }
    let Some(level) = gamedata.backyard_config("dorm_data_template", dorm.lv) else {
        return settlement_reward(ticks, dorm.food, training_ships);
    };
    let ratio = |name: &str| {
        (1..=6)
            .map(|count| gamedata.gameset_number(&format!("dorm_{name}_ratio_by_{count}")))
            .collect::<Option<Vec<_>>>()
            .and_then(|values| values.get(training_ships.saturating_sub(1).min(5)).copied())
    };
    let (
        Some(exp_ratio),
        Some(food_ratio),
        Some(exp_base),
        Some(comfort_degree),
        Some(limit_base),
        Some(limit_by_level),
        Some(level_exp),
        Some(level_consume),
    ) = (
        ratio("exp"),
        ratio("food"),
        gamedata.gameset_number("dorm_exp_base"),
        gamedata.gameset_number("dorm_exp_ratio_comfort_degree"),
        gamedata.gameset_number("dorm_exp_once_limit_base"),
        gamedata.gameset_number("dorm_exp_once_limit_by_level"),
        level
            .get("exp")
            .and_then(Value::as_u64)
            .and_then(|value| u32::try_from(value).ok()),
        level
            .get("consume")
            .and_then(Value::as_u64)
            .and_then(|value| u32::try_from(value).ok()),
    )
    else {
        return settlement_reward(ticks, dorm.food, training_ships);
    };
    let food_per_tick = u64::from(food_ratio) * u64::from(level_consume) / 100;
    let fed_ticks = u64::from(dorm.food)
        .checked_div(food_per_tick)
        .map(|available_ticks| ticks.min(available_ticks))
        .unwrap_or(ticks);
    let comfort = dorm_comfort(gamedata, dorm, level);
    let scaled_level_exp = f64::from(level_exp) * f64::from(comfort)
        / f64::from(comfort.saturating_add(comfort_degree).max(1));
    let exp_per_tick = f64::from(exp_ratio) / 100.0
        * (f64::from(exp_base) + scaled_level_exp)
        * (1.0 + 0.05 * f64::from(commander_level));
    let cap = limit_base.saturating_add(limit_by_level.saturating_mul(commander_level));
    let exp = (exp_per_tick * fed_ticks as f64)
        .floor()
        .max(0.0)
        .min(f64::from(cap)) as u32;
    let food = fed_ticks
        .saturating_mul(food_per_tick)
        .min(u64::from(dorm.food)) as u32;
    (exp, food)
}

fn dorm_comfort(
    gamedata: &crate::player::gamedata::GameData,
    dorm: &proto::Sc19001,
    level: &Value,
) -> u32 {
    let groups = [1, 2, 3, 4, 5, 6, 7, 2, 2, 6, 2, 2, 2, 2, 2, 2];
    let mut comfort_by_group = std::collections::BTreeMap::<u32, Vec<u32>>::new();
    for owned in &dorm.furniture_id_list {
        let Some(config) = gamedata.backyard_config("furniture_data_template", owned.id) else {
            continue;
        };
        let kind = config.get("type").and_then(Value::as_u64).unwrap_or(2) as usize;
        let group = groups.get(kind.saturating_sub(1)).copied().unwrap_or(2);
        let comfort = config
            .get("comfortable")
            .and_then(Value::as_u64)
            .unwrap_or(0) as u32;
        let values = comfort_by_group.entry(group).or_default();
        values.extend(std::iter::repeat_n(comfort, owned.count.min(512) as usize));
    }
    let mut comfort = level
        .get("comfortable")
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;
    if dorm.floor_num >= 2 {
        comfort = comfort.saturating_add(20);
    }
    if let Some(entries) = level.get("comfortable_count").and_then(Value::as_array) {
        for entry in entries {
            let Some(values) = entry.as_array() else {
                continue;
            };
            let group = values.first().and_then(Value::as_u64).unwrap_or(0) as u32;
            let count = values.get(1).and_then(Value::as_u64).unwrap_or(0) as usize;
            if let Some(values) = comfort_by_group.get_mut(&group) {
                values.sort_unstable_by(|left, right| right.cmp(left));
                comfort = comfort.saturating_add(values.iter().take(count).copied().sum());
            }
        }
    }
    comfort
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settlement_values_are_stable_at_the_tick_boundary() {
        let now = 10_000;
        let start = now - SETTLEMENT_SECONDS * 3;
        let ticks = u64::from((now - start) / SETTLEMENT_SECONDS);
        let training_ships = 2u32;
        assert_eq!(
            settlement_reward(ticks, 4, training_ships as usize),
            (200, 4)
        );
        assert_eq!(settlement_reward(ticks, 0, training_ships as usize), (0, 0));
    }

    #[test]
    fn currency_ids_match_the_client_shop_contract() {
        assert_eq!(CURRENCY_GEMS, 4);
        assert_eq!(RESOURCE_DORM_MONEY, 6);
    }
}
