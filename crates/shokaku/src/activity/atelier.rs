use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::*,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const ATELIER_SLOTS: u32 = 5;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AtelierState {
    pub act_id: u32,
    pub materials: BTreeMap<u32, u32>,
    pub recipes: BTreeMap<u32, u32>,
    pub slots: BTreeMap<u32, (u32, u32)>,
}

impl AtelierState {
    pub fn valid(&self) -> bool {
        self.act_id != 0
            && self.materials.len() <= 4096
            && self.recipes.len() <= 4096
            && self.slots.len() <= ATELIER_SLOTS as usize
            && self
                .materials
                .iter()
                .all(|(id, count)| *id != 0 && *count != 0)
            && self
                .recipes
                .iter()
                .all(|(id, count)| *id != 0 && *count != 0)
            && self.slots.iter().all(|(pos, (id, count))| {
                (1..=ATELIER_SLOTS).contains(pos) && *id != 0 && *count != 0
            })
    }
}

pub struct Request;
impl Packet for Request {
    const REQUEST: u16 = 26051;
    const RESPONSE: u16 = 26052;
    type Request = Cs26051;
    type Response = Sc26052;
}
pub struct Composite;
impl Packet for Composite {
    const REQUEST: u16 = 26053;
    const RESPONSE: u16 = 26054;
    type Request = Cs26053;
    type Response = Sc26054;
}
pub struct RefreshBuff;
impl Packet for RefreshBuff {
    const REQUEST: u16 = 26055;
    const RESPONSE: u16 = 26056;
    type Request = Cs26055;
    type Response = Sc26056;
}
pub struct CityData;
impl Packet for CityData {
    const REQUEST: u16 = 26060;
    const RESPONSE: u16 = 26061;
    type Request = Cs26060;
    type Response = Sc26061;
}

fn activity_is(ctx: &Ctx<'_>, id: u32, kind: u32) -> bool {
    ctx.gamedata
        .and_then(|data| data.world_config("activity_template", id))
        .is_some_and(|row| number(row, "type") == kind)
}

pub fn request(ctx: &Ctx<'_>, commander: Commander, req: Cs26051) -> Option<Sc26052> {
    if !activity_is(ctx, req.act_id, 88) {
        return Some(Sc26052 {
            result: 1,
            ..Default::default()
        });
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.atelier.get_or_insert_with(AtelierState::default);
        if state.act_id != 0 && state.act_id != req.act_id {
            *state = AtelierState {
                act_id: req.act_id,
                ..Default::default()
            };
        } else {
            state.act_id = req.act_id;
        }
        Ok::<_, ()>(state.clone())
    })?;
    let Ok(state) = result else {
        return Some(Sc26052 {
            result: 1,
            ..Default::default()
        });
    };
    let recipes = ctx
        .gamedata
        .map(|data| {
            data.world_configs("activity_ryza_recipe")
                .filter_map(|(key, row)| {
                    let version = row
                        .get("version")
                        .and_then(serde_json::Value::as_u64)
                        .unwrap_or(1) as u32;
                    (version <= 2).then_some(Kvdata {
                        key,
                        value: state.recipes.get(&key).copied().unwrap_or(0),
                    })
                })
                .collect()
        })
        .unwrap_or_else(|| {
            state
                .recipes
                .iter()
                .map(|(&key, &value)| Kvdata { key, value })
                .collect()
        });
    Some(Sc26052 {
        result: 0,
        items: state
            .materials
            .into_iter()
            .map(|(key, value)| Kvdata { key, value })
            .collect(),
        recipes,
        slots: state
            .slots
            .into_iter()
            .map(|(pos, (itemid, itemnum))| BuffSlot {
                pos,
                itemid,
                itemnum,
            })
            .collect(),
    })
}

fn number(value: &serde_json::Value, key: &str) -> u32 {
    value
        .get(key)
        .and_then(serde_json::Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(0)
}

fn material_fits(
    data: &crate::player::gamedata::GameData,
    recipe_id: u32,
    circle_id: u32,
    item_id: u32,
) -> bool {
    let Some(recipe) = data.world_config("activity_ryza_recipe", recipe_id) else {
        return false;
    };
    let Some(circle) = data.world_config("activity_ryza_recipe_circle", circle_id) else {
        return false;
    };
    let Some(item) = data.world_config("activity_ryza_item", item_id) else {
        return false;
    };
    if number(item, "version").max(1) != number(recipe, "version").max(1) {
        return false;
    }
    let circle_type = number(circle, "type");
    let item_type = number(item, "type");
    let level = number(circle, "prop_level");
    let props = item.get("prop").and_then(serde_json::Value::as_array);
    let has_element = |element: u32| {
        props.is_some_and(|list| {
            list.iter()
                .any(|value| value.as_u64() == Some(u64::from(element)))
        })
    };
    let element = if circle_type == 3 {
        5
    } else if circle_type == 4 {
        0
    } else {
        number(circle, "prop")
    };
    let product = recipe.get("item_id").and_then(serde_json::Value::as_array);
    let own_product = product.is_some_and(|ids| {
        ids.len() > 1
            && ids[0].as_u64() == Some(1001)
            && ids[1].as_u64() == Some(u64::from(item_id))
    });
    let neutralizer_product = product
        .and_then(|ids| ids.get(1))
        .and_then(serde_json::Value::as_u64)
        .and_then(|id| u32::try_from(id).ok())
        .and_then(|id| data.world_config("activity_ryza_item", id));
    let own_neutralizer = neutralizer_product.is_some_and(|value| {
        number(value, "type") == 2
            && item_type == 2
            && number(value, "prop_level") == number(item, "prop_level")
    });
    match number(circle, "ryza_item_id") {
        id if id != 0 => id == item_id,
        _ => match circle_type {
            2 => {
                matches!(item_type, 1 | 2)
                    && has_element(element)
                    && !own_product
                    && !own_neutralizer
                    && number(item, "prop_level") == level
            }
            4 => {
                matches!(item_type, 1 | 2 | 4)
                    && !own_product
                    && !own_neutralizer
                    && number(item, "prop_level") == level
            }
            5 => number(item, "prop_type") != 0,
            6 => has_element(element) && number(item, "prop_type") != 0,
            7 => number(item, "prop_type") == number(circle, "prop_type"),
            8 => has_element(element) && number(item, "prop_type") == number(circle, "prop_type"),
            _ => false,
        },
    }
}

pub fn composite(ctx: &Ctx<'_>, commander: Commander, req: Cs26053) -> Option<Sc26054> {
    let Some(gamedata) = ctx.gamedata else {
        return Some(Sc26054 {
            result: 1,
            ..Default::default()
        });
    };
    let recipe = gamedata.world_config("activity_ryza_recipe", req.recipe_id);
    let Some(recipe) = recipe else {
        return Some(Sc26054 {
            result: 1,
            ..Default::default()
        });
    };
    let circles = recipe
        .get("recipe_circle")
        .and_then(serde_json::Value::as_array)?;
    let product = recipe
        .get("item_id")
        .and_then(serde_json::Value::as_array)?;
    if !activity_is(ctx, req.act_id, 88)
        || req.times == 0
        || product.len() < 2
        || req.items.len() != circles.len()
    {
        return Some(Sc26054 {
            result: 1,
            ..Default::default()
        });
    }
    let mut used = BTreeMap::<u32, u32>::new();
    let mut circle_ids = std::collections::BTreeSet::new();
    for entry in &req.items {
        if !circles
            .iter()
            .any(|id| id.as_u64() == Some(u64::from(entry.key)))
            || !circle_ids.insert(entry.key)
            || !material_fits(gamedata, req.recipe_id, entry.key, entry.value)
        {
            return Some(Sc26054 {
                result: 1,
                ..Default::default()
            });
        }
        let Some(count) = req.times.checked_add(*used.get(&entry.value).unwrap_or(&0)) else {
            return Some(Sc26054 {
                result: 1,
                ..Default::default()
            });
        };
        used.insert(entry.value, count);
    }
    let product_type = product[0].as_u64().and_then(|v| u32::try_from(v).ok())?;
    let product_id = product[1].as_u64().and_then(|v| u32::try_from(v).ok())?;
    let snapshot = ctx.snapshot;
    let inventory = snapshot.and_then(|s| {
        crate::inventory::ledger::Inventory::from_login(s.payload(11003)?, s.payload(15001)?)
    });
    let equipment = snapshot.and_then(|s| Sc14001::decode(s.payload(14001)?).ok());
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.atelier.get_or_insert_with(AtelierState::default);
        if state.act_id != req.act_id || !state.valid() {
            return Err(());
        }
        for (id, count) in &used {
            if state.materials.get(id).copied().unwrap_or(0) < *count {
                return Err(());
            }
        }
        for (id, count) in &used {
            let remaining = state.materials[id] - count;
            if remaining == 0 {
                state.materials.remove(id);
            } else {
                state.materials.insert(*id, remaining);
            }
        }
        let current = state.recipes.get(&req.recipe_id).copied().unwrap_or(0);
        let uses = current.checked_add(req.times).ok_or(())?;
        let limit = recipe
            .get("item_num")
            .and_then(serde_json::Value::as_i64)
            .unwrap_or(-1);
        if limit >= 0 && u64::from(uses) > limit as u64 {
            return Err(());
        }
        state.recipes.insert(req.recipe_id, uses);
        match product_type {
            1001 => {
                let count = state.materials.get(&product_id).copied().unwrap_or(0);
                state
                    .materials
                    .insert(product_id, count.checked_add(req.times).ok_or(())?);
            }
            1 | 2 => {
                let inv = inventory.as_ref().ok_or(())?;
                let drop = crate::inventory::ledger::Drop {
                    kind: crate::inventory::ledger::DropKind::from_lua(product_type),
                    id: product_id,
                    count: u64::from(req.times),
                };
                doc.inventory = Some(
                    inv.grant(&doc.inventory.clone().unwrap_or_default(), &[drop])
                        .map_err(|_| ())?,
                );
            }
            3 => {
                let bag = equipment.as_ref().ok_or(())?;
                let base = bag
                    .equip_list
                    .iter()
                    .filter(|item| item.id == product_id)
                    .map(|item| item.count)
                    .sum::<u32>();
                let equips = doc.equipment.get_or_insert_with(Default::default);
                let count = equips.counts.get(&product_id).copied().unwrap_or(base);
                equips
                    .counts
                    .insert(product_id, count.checked_add(req.times).ok_or(())?);
            }
            _ => return Err(()),
        }
        Ok::<_, ()>(())
    })?;
    if !matches!(result, Ok(())) {
        return Some(Sc26054 {
            result: 1,
            ..Default::default()
        });
    }
    Some(Sc26054 {
        result: 0,
        award_list: vec![Dropinfo {
            r#type: product_type,
            id: product_id,
            number: req.times,
        }],
    })
}

pub fn refresh_buff(ctx: &Ctx<'_>, commander: Commander, req: Cs26055) -> Option<Sc26056> {
    if !activity_is(ctx, req.act_id, 88) || req.slots.len() > ATELIER_SLOTS as usize {
        return Some(Sc26056 { result: 1 });
    }
    let mut slots = BTreeMap::new();
    let mut items = std::collections::BTreeSet::new();
    for slot in req.slots {
        let config = ctx
            .gamedata
            .and_then(|data| data.world_config("activity_ryza_item", slot.itemid));
        let buff_levels = config
            .and_then(|row| row.get("benefit_buff"))
            .and_then(serde_json::Value::as_array)
            .map_or(0, Vec::len);
        if !(1..=ATELIER_SLOTS).contains(&slot.pos)
            || slot.itemid == 0
            || slot.itemnum == 0
            || !config.is_some_and(|row| number(row, "type") == 5)
            || slot.itemnum as usize > buff_levels
            || !items.insert(slot.itemid)
            || slots
                .insert(slot.pos, (slot.itemid, slot.itemnum))
                .is_some()
        {
            return Some(Sc26056 { result: 1 });
        }
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.atelier.get_or_insert_with(AtelierState::default);
        if state.act_id != req.act_id
            || slots
                .iter()
                .any(|(_, (id, count))| state.materials.get(id).copied().unwrap_or(0) < *count)
        {
            return Err(());
        }
        state.slots = slots;
        Ok::<_, ()>(())
    })?;
    Some(Sc26056 {
        result: u32::from(!matches!(result, Ok(()))),
    })
}

pub fn city_rebuild_data(ctx: &Ctx<'_>, _commander: Commander, req: Cs26060) -> Option<Sc26061> {
    let zero = NinjaPt { b: 0, m: 0, k: 0 };
    let initial = NinjaPt { b: 0, m: 0, k: 0 };
    let info = (req.act_id != 0).then(|| NinjaInfo {
        pt: zero.clone(),
        builds: Vec::new(),
        roles: Vec::new(),
        recruits: Vec::new(),
        buffs: ctx
            .gamedata
            .map(|data| {
                let mut buffs = data
                    .world_configs("activity_ninja_buff")
                    .filter(|(_, row)| {
                        row.get("level").and_then(serde_json::Value::as_u64) == Some(1)
                    })
                    .map(|(id, _)| id)
                    .collect::<Vec<_>>();
                buffs.sort_unstable();
                buffs
            })
            .unwrap_or_default(),
        max_level: 0,
        cur_level: 1,
        max_display: 1,
        adjust: NinjaAdjust {
            time: 0,
            left_hp: initial,
            max_level: 0,
        },
        summary_pt: zero,
    });
    Some(Sc26061 {
        result: u32::from(info.is_none()),
        info,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::router::FixedClock;

    #[test]
    fn city_data_reply_contains_complete_initial_info() {
        let clock = FixedClock(1_700_000_000);
        let ctx = Ctx {
            player_state: None,
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let response = city_rebuild_data(&ctx, Commander(1), Cs26060 { act_id: 1 }).unwrap();
        assert_eq!(response.result, 0);
        let info = response.info.unwrap();
        assert_eq!(info.cur_level, 1);
        assert_eq!(info.max_level, 0);
        assert_eq!(info.pt, NinjaPt { b: 0, m: 0, k: 0 });
    }
}
