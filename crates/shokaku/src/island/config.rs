use crate::player::gamedata::{Catalog, value_entries_from};
use serde::{Deserialize, Deserializer, de::DeserializeOwned};
use serde_json::Value;
use std::{collections::BTreeMap, io};

#[derive(Clone, Debug, Default)]
pub(crate) struct IslandConfig {
    settings: BTreeMap<String, Setting>,
    pub(crate) levels: BTreeMap<u32, Level>,
    pub(crate) prosperity: BTreeMap<u32, Prosperity>,
    pub(crate) characters: BTreeMap<u32, Character>,
    pub(crate) chara_levels: BTreeMap<u32, CharaLevel>,
    pub(crate) chara_skills: BTreeMap<u32, CharaSkill>,
    pub(crate) buffs: BTreeMap<u32, IslandBuff>,
    pub(crate) shops: BTreeMap<u32, Shop>,
    pub(crate) normal_shops: BTreeMap<u32, NormalShop>,
    pub(crate) goods: BTreeMap<u32, Goods>,
    pub(crate) seasons: BTreeMap<u32, Season>,
    pub(crate) dresses: BTreeMap<u32, Dress>,
    pub(crate) dress_colors: BTreeMap<u32, DressColor>,
    pub(crate) skin_colors: BTreeMap<u32, SkinColor>,
    pub(crate) tasks: BTreeMap<u32, Task>,
    pub(crate) targets: BTreeMap<u32, Target>,
    pub(crate) task_tickets: BTreeMap<u32, TaskTicket>,
    pub(crate) task_drop_times: BTreeMap<u32, TaskDropTime>,
    pub(crate) storage: BTreeMap<u32, Storage>,
    pub(crate) items: BTreeMap<u32, IslandItem>,
    pub(crate) abilities: BTreeMap<u32, Ability>,
    pub(crate) achievements: BTreeMap<u32, Achievement>,
    pub(crate) book: BTreeMap<u32, BookEntry>,
    pub(crate) book_rewards: BTreeMap<u32, BookReward>,
    pub(crate) fish: BTreeMap<u32, Fish>,
    pub(crate) exchanges: BTreeMap<u32, Exchange>,
    pub(crate) fish_points: BTreeMap<u32, Value>,
    pub(crate) order_prices: BTreeMap<u32, OrderPrice>,
    pub(crate) order_favors: BTreeMap<u32, OrderFavor>,
    pub(crate) firm_orders: BTreeMap<u32, FirmOrder>,
    pub(crate) firm_order_activities: BTreeMap<u32, Period>,
    pub(crate) order_slots: BTreeMap<u32, OrderSlot>,
    pub(crate) restaurants: BTreeMap<u32, Restaurant>,
    pub(crate) assistants: BTreeMap<u32, Assistant>,
    pub(crate) manage_ranks: BTreeMap<u32, ManageRank>,
    pub(crate) production_slots: BTreeMap<u32, ProductionSlot>,
    pub(crate) production_places: BTreeMap<u32, ProductionPlace>,
    pub(crate) ranch_animals: BTreeMap<u32, RanchAnimal>,
    pub(crate) skins: BTreeMap<u32, IslandSkin>,
    pub(crate) formulas: BTreeMap<u32, Formula>,
    pub(crate) technologies: BTreeMap<u32, Technology>,
    spawns: BTreeMap<u32, Spawn>,
    pub(crate) wild_gathers: BTreeMap<u32, WildGather>,
    pub(crate) wild_activities: BTreeMap<u32, Period>,
    pub(crate) wild_fragments: BTreeMap<u32, WildFragment>,
    pub(crate) wild_objects: BTreeMap<u32, WildObject>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct WildGather {
    pub(crate) ability_id: u32,
    pub(crate) activity_id: u32,
    pub(crate) icon: String,
    #[serde(default, deserialize_with = "list")]
    pub(crate) object_list: Vec<u32>,
    pub(crate) show: u32,
    #[serde(default, deserialize_with = "list")]
    pub(crate) auto_parameters: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct WildFragment {
    pub(crate) collection_id: u32,
    pub(crate) task: u32,
    #[serde(default, deserialize_with = "list")]
    pub(crate) object_list: Vec<u32>,
    pub(crate) show: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct WildObject {
    #[serde(rename = "mapId")]
    pub(crate) map_id: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct ProductionSlot {
    pub(crate) place: u32,
    #[serde(default)]
    pub(crate) r#type: u32,
    #[serde(default)]
    pub(crate) unlock_type: u32,
    #[serde(default, deserialize_with = "list")]
    pub(crate) formula: Vec<u32>,
    #[serde(default)]
    pub(crate) activity_formula: Value,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct ProductionPlace {
    pub(crate) unlock_type: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct RanchAnimal {
    pub(crate) slot_id: u32,
    pub(crate) unlock: u32,
    #[serde(default)]
    pub(crate) efficiency_gains_num: u32,
    #[serde(default)]
    pub(crate) efficiency_cost: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct IslandSkin {
    pub(crate) ship_group: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Technology {
    pub(crate) formula_id: u32,
    pub(crate) island_level: u32,
    pub(crate) auto_finish: u32,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) sys_unlock: Vec<[u32; 2]>,
    #[serde(default, deserialize_with = "list")]
    pub(crate) tech_repeat: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Formula {
    #[serde(default)]
    pub(crate) unlock_type: i64,
    pub(crate) workload: u32,
    pub(crate) stamina_cost: u32,
    pub(crate) production_limit: u32,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) commission_cost: Vec<[u32; 2]>,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) cost: Vec<[u32; 2]>,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) commission_product: Vec<[u32; 2]>,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) drop_display: Vec<[u32; 2]>,
    #[serde(default)]
    pub(crate) ship_exp: u32,
    #[serde(default)]
    pub(crate) pt_award: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct ManageRank {
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) level_up_exp: Vec<[u32; 2]>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Assistant {
    pub(crate) unlock_type: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Restaurant {
    #[serde(default)]
    pub(crate) ability_id: u32,
    #[serde(default, deserialize_with = "list")]
    pub(crate) assistant_slot: Vec<u32>,
    pub(crate) opening_time: u32,
    pub(crate) opening_number: u32,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) item_id: Vec<[u32; 2]>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct OrderFavor {
    pub(crate) exp: u32,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) award_display: Vec<[u32; 3]>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct OrderPrice {
    #[serde(default, deserialize_with = "list")]
    pub(crate) order_award: Vec<u32>,
    #[serde(default, deserialize_with = "list")]
    pub(crate) order_easy_award: Vec<u32>,
    #[serde(default, deserialize_with = "list")]
    pub(crate) order_award_challenge: Vec<u32>,
    #[serde(default, deserialize_with = "list")]
    pub(crate) order_award_special: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct FirmOrder {
    pub(crate) r#type: u32,
    pub(crate) activity_id: u32,
    pub(crate) group_id: u32,
    #[serde(default)]
    pub(crate) is_head: u32,
    pub(crate) next_order: u32,
    pub(crate) season_pt_num: u32,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) request: Vec<[u32; 2]>,
    #[serde(deserialize_with = "array")]
    pub(crate) award: [u32; 2],
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct OrderSlot {
    pub(crate) r#type: u32,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) unlock_cost: Vec<[u32; 2]>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Achievement {
    #[serde(default)]
    pub(crate) group: u32,
    #[serde(default)]
    pub(crate) stage: u32,
    pub(crate) target_type: u32,
    pub(crate) target_value1: u32,
    pub(crate) target_num: u32,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) award: Vec<[u32; 3]>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct BookEntry {
    pub(crate) r#type: u32,
    pub(crate) unlock_id: u32,
    pub(crate) collect_add: u32,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) collect_upgrade: Vec<[u32; 2]>,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) collect_star: Vec<[u32; 2]>,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) award_unlock: Vec<[u32; 3]>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct BookReward {
    pub(crate) r#type: u32,
    pub(crate) need_exp: u32,
    #[serde(deserialize_with = "array")]
    pub(crate) award_display: [u32; 3],
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Fish {
    pub(crate) hard: u32,
    #[serde(default)]
    pub(crate) item_id: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Exchange {
    pub(crate) origin_item: u32,
    pub(crate) target_item: u32,
    pub(crate) target_num: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct IslandBuff {
    #[serde(default)]
    pub(crate) type_use: Value,
    #[serde(default)]
    pub(crate) buff_type: u32,
    #[serde(default)]
    pub(crate) buff_group: u32,
    #[serde(default)]
    pub(crate) buff_time: u32,
    #[serde(default, deserialize_with = "list")]
    pub(crate) type_duel: Vec<u32>,
    #[serde(default, deserialize_with = "list")]
    pub(crate) buff_duel: Vec<u32>,
}

impl IslandBuff {
    pub(crate) fn bonus_for(&self, place: u32) -> u32 {
        if self.type_use[0].as_array().is_some_and(|places| {
            places
                .iter()
                .any(|id| id.as_u64() == Some(u64::from(place)))
        }) {
            self.type_use[1]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(0)
        } else {
            0
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct CharaLevel {
    pub(crate) level_up_exp: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct CharaSkill {
    #[serde(default, deserialize_with = "materials")]
    pub(crate) material: Vec<Vec<[u32; 2]>>,
    #[serde(default, deserialize_with = "list")]
    pub(crate) skill_effect: Vec<Value>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Character {
    #[serde(default)]
    pub(crate) att_item: Value,
    #[serde(default)]
    pub(crate) extra_max: Value,
    #[serde(default, deserialize_with = "list")]
    pub(crate) gift_id: Vec<u32>,
    #[serde(default)]
    pub(crate) skill_id: u32,
    #[serde(default)]
    pub(crate) skill_unlock: u32,
    #[serde(default, deserialize_with = "list")]
    pub(crate) in_task: Vec<u32>,
    pub(crate) power: u32,
    #[serde(deserialize_with = "array")]
    pub(crate) upgrade_level: [u32; 2],
    #[serde(deserialize_with = "materials")]
    pub(crate) upgrade_material: Vec<Vec<[u32; 2]>>,
    #[serde(deserialize_with = "list")]
    pub(crate) upgrade_power: Vec<u32>,
}

fn materials<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<Vec<[u32; 2]>>, D::Error> {
    list::<_, Value>(deserializer)?
        .into_iter()
        .map(|value| {
            list_from::<Value>(value)
                .and_then(|items| items.into_iter().map(array_from).collect())
                .map_err(serde::de::Error::custom)
        })
        .collect()
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Storage {
    pub(crate) capacity: u32,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) upgrade_material: Vec<[u32; 3]>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct IslandItem {
    #[serde(default)]
    pub(crate) order_price: u32,
    #[serde(default)]
    pub(crate) tech_id: u32,
    pub(crate) r#type: u32,
    pub(crate) group_max: u32,
    pub(crate) rarity: u32,
    #[serde(default)]
    pub(crate) convert: u32,
    #[serde(default)]
    pub(crate) pt_num: u32,
    #[serde(default)]
    pub(crate) usage: String,
    #[serde(default)]
    pub(crate) usage_arg: Value,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Ability {
    pub(crate) r#type: u32,
    pub(crate) effect: u32,
}

#[derive(Clone, Debug, Deserialize)]
struct Setting {
    key_value_int: u32,
    key_value_varchar: Value,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Level {
    #[serde(default)]
    pub(crate) island_exp: u32,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) island_level_award: Vec<[u32; 2]>,
    #[serde(default, deserialize_with = "list")]
    pub(crate) ability_drop: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Prosperity {
    pub(crate) prosperity: u32,
    #[serde(deserialize_with = "nested_list")]
    pub(crate) award_display: Vec<[u32; 3]>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Shop {
    pub(crate) shop_type: u32,
    #[serde(default, deserialize_with = "list")]
    pub(crate) goods_id: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct NormalShop {
    pub(crate) exist_time: Period,
    #[serde(default, deserialize_with = "list")]
    pub(crate) unlock: Vec<u32>,
    pub(crate) refresh_time: u32,
    #[serde(default)]
    pub(crate) refresh_player: Value,
    #[serde(default)]
    pub(crate) refresh_free: u32,
    #[serde(default)]
    pub(crate) refresh_set: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Goods {
    #[serde(default, deserialize_with = "list")]
    pub(crate) unlock: Vec<u32>,
    pub(crate) time: Period,
    pub(crate) limited_num: u32,
    #[serde(default)]
    pub(crate) pay_id: u32,
    #[serde(default)]
    pub(crate) resource_consume: Value,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) items: Vec<[u32; 3]>,
    #[serde(default)]
    pub(crate) pt_award: u32,
    #[serde(default)]
    pub(crate) discount: u32,
    #[serde(default)]
    pub(crate) discount_time: Option<Period>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Season {
    #[serde(default, deserialize_with = "list")]
    pub(crate) target: Vec<u32>,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) ptaward_display: Vec<[u32; 3]>,
    pub(crate) time: Period,
    #[serde(deserialize_with = "list")]
    pub(crate) shop_id: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Task {
    #[serde(deserialize_with = "list")]
    pub(crate) target_id: Vec<u32>,
    pub(crate) reward_exp: u32,
    #[serde(default)]
    pub(crate) r#type: u32,
    #[serde(default)]
    pub(crate) count_offset: u32,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) reward_show: Vec<[u32; 3]>,
    #[serde(default)]
    pub(crate) unlock_time: Option<Period>,
    pub(crate) trigger_type: u32,
    #[serde(deserialize_with = "nested_list")]
    pub(crate) unlock_condition: Vec<[Value; 2]>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct TaskDropTime {
    pub(crate) link_id: u32,
    pub(crate) drop_type: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct TaskTicket {
    #[serde(default)]
    pub(crate) speedup_time: u32,
    pub(crate) expiration_type: u32,
    pub(crate) duration: u32,
    pub(crate) expiration_time: Value,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Target {
    pub(crate) target_num: u32,
    #[serde(default)]
    pub(crate) r#type: u32,
    #[serde(default, deserialize_with = "list")]
    pub(crate) target_param: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Dress {
    #[serde(default)]
    pub(crate) belongto: u32,
    pub(crate) r#type: u32,
    pub(crate) related_dress: u32,
    #[serde(default)]
    pub(crate) cloth_related: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct DressColor {
    pub(crate) belongto_dress: u32,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) cost: Vec<[u32; 2]>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct SkinColor {
    pub(crate) skin_group: u32,
    #[serde(default, deserialize_with = "nested_list")]
    pub(crate) cost: Vec<[u32; 2]>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Spawn {
    #[serde(rename = "mapId")]
    pub(crate) map_id: u32,
    pub(crate) param: SpawnTransform,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct SpawnTransform {
    #[serde(deserialize_with = "array")]
    pub(crate) position: [f32; 3],
    #[serde(deserialize_with = "array")]
    pub(crate) rotation: [f32; 3],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(transparent)]
pub(crate) struct Period(Value);

impl Period {
    pub(crate) fn end_timestamp(&self, anchor: u32) -> Option<u32> {
        if self.0 == "always" || self.0.is_null() {
            return Some(0);
        }
        let mut dates = value_entries_from(self.0.clone()).ok()?;
        if dates.first().is_some_and(Value::is_string) {
            dates.remove(0);
        }
        timestamp(dates.get(1)?.clone(), anchor)
    }

    pub(crate) fn window(&self, now: u32, anchor: u32) -> Option<(u32, u32)> {
        if self.0 == "always" || self.0.is_null() {
            return Some((0, 0));
        }
        let mut dates = value_entries_from(self.0.clone()).ok()?;
        if dates.first().is_some_and(Value::is_string) {
            dates.remove(0);
        }
        if dates.len() < 2 {
            return Some((0, 0));
        }
        let mut dates = dates.into_iter();
        let start = timestamp(dates.next()?, anchor)?;
        let end = timestamp(dates.next()?, anchor)?;
        (start <= now && now <= end).then_some((start, end))
    }
}

pub(crate) const DAY: u32 = 86_400;

pub(crate) fn next_boundary(now: u32, anchor: u32, interval: u32) -> u32 {
    let interval = i64::from(interval);
    let anchor = i64::from(anchor);
    let cycle = (i64::from(now) - anchor).div_euclid(interval);
    u32::try_from(anchor + (cycle + 1) * interval).unwrap_or(u32::MAX)
}

pub(crate) fn timestamp(value: Value, anchor: u32) -> Option<u32> {
    let mut values = value_entries_from(value).ok()?.into_iter();
    let [year, month, day] = array_from::<u32, 3>(values.next()?).ok()?;
    let [hour, minute, second] = array_from::<u32, 3>(values.next()?).ok()?;
    if !(1970..=2106).contains(&year) || hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let months = [
        31,
        if leap(year) { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let index = usize::try_from(month.checked_sub(1)?).ok()?;
    if day == 0 || day > *months.get(index)? {
        return None;
    }
    let days = (1970..year)
        .map(|year| if leap(year) { 366 } else { 365 })
        .sum::<u32>()
        + months[..index].iter().sum::<u32>()
        + day
        - 1;
    let utc = i64::from(days) * i64::from(DAY) + i64::from(hour * 3600 + minute * 60 + second);
    let offset = (i64::from(anchor % DAY) + 43_200).rem_euclid(i64::from(DAY)) - 43_200;
    u32::try_from(utc + offset).ok()
}

fn leap(year: u32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

impl IslandConfig {
    pub(crate) fn ship_skill_buffs(
        &self,
        ship: &crate::proto::PbIslandShip,
    ) -> impl Iterator<Item = &IslandBuff> {
        self.characters
            .get(&ship.id)
            .filter(|row| ship.break_lv >= row.skill_unlock)
            .and_then(|row| self.chara_skills.get(&row.skill_id))
            .and_then(|row| {
                row.skill_effect
                    .get(ship.skill_lv.saturating_sub(1) as usize)
            })
            .and_then(|row| crate::player::gamedata::value_entries_from(row.clone()).ok())
            .into_iter()
            .flatten()
            .filter_map(|id| self.buffs.get(&(u32::try_from(id.as_u64()?).ok()?)))
    }

    pub(crate) fn delegation_power(
        &self,
        ship: &crate::proto::PbIslandShip,
        place: u32,
        base: u32,
    ) -> u32 {
        let reduction = self
            .ship_skill_buffs(ship)
            .filter(|buff| buff.buff_type == 103)
            .map(|buff| buff.bonus_for(place))
            .fold(0, u32::saturating_add);
        ((u64::from(base) * u64::from(100u32.saturating_sub(reduction)) / 100) as u32).max(1)
    }

    pub(crate) fn ship_max_power(&self, ship: &crate::proto::PbIslandShip) -> u32 {
        self.characters.get(&ship.id).map_or(100, |row| {
            row.upgrade_power
                .iter()
                .take(ship.break_lv as usize)
                .copied()
                .fold(row.power, u32::saturating_add)
        })
    }

    pub(crate) fn ranch_extra(
        &self,
        area: &crate::proto::PbIslandAppointArea,
    ) -> crate::proto::PbIslandPartEffect {
        let mut effect = crate::proto::PbIslandPartEffect::default();
        for animal in area
            .part_list
            .iter()
            .filter_map(|id| self.ranch_animals.get(id))
            .filter(|row| row.slot_id == area.id)
        {
            effect.main_extra = effect
                .main_extra
                .saturating_add(animal.efficiency_gains_num);
            effect.cost_extra = effect.cost_extra.saturating_add(animal.efficiency_cost);
        }
        effect
    }
    #[cfg(test)]
    pub(crate) fn load(dir: &std::path::Path) -> io::Result<Self> {
        let source = Catalog::new(dir);
        Self::from_catalog(&source, &source.values("activity_template")?)
    }

    pub(crate) fn from_catalog(
        source: &Catalog<'_>,
        activities: &BTreeMap<u32, Value>,
    ) -> io::Result<Self> {
        let settings: BTreeMap<String, Setting> = source.named_rows("island_set")?;
        let firm_orders: BTreeMap<u32, FirmOrder> = source.rows("island_order")?;
        let firm_order_activities = activities
            .iter()
            .filter(|(_, activity)| activity["type"].as_u64() == Some(5002))
            .filter_map(|(&id, activity)| Some((id, Period(activity.get("time")?.clone()))))
            .collect();
        let (spawns, wild_objects) = if source.native {
            let rows = source.values("island_world_objects")?;
            let mut spawns = BTreeMap::new();
            for key in ["initial_spawn_point", "initial_visitor_spawn_point"] {
                let id = settings
                    .get(key)
                    .ok_or_else(|| {
                        io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!("island_set: missing {key}"),
                        )
                    })?
                    .key_value_int;
                let row = rows.get(&id).ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("island_world_objects: missing spawn {id}"),
                    )
                })?;
                let spawn = serde_json::from_value(row.clone()).map_err(|error| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("island_world_objects spawn {id}: {error}"),
                    )
                })?;
                spawns.insert(id, spawn);
            }
            let wild_objects = rows
                .into_iter()
                .map(|(id, row)| serde_json::from_value(row).map(|row| (id, row)))
                .collect::<Result<_, _>>()
                .map_err(|error| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("island_world_objects: {error}"),
                    )
                })?;
            (spawns, wild_objects)
        } else {
            (
                source.rows("island_spawn_points")?,
                source.rows("island_world_objects")?,
            )
        };
        Ok(Self {
            settings,
            levels: source.rows("island_level")?,
            prosperity: source.rows("island_prosperity")?,
            characters: source.rows("island_chara_template")?,
            chara_levels: source.rows("island_chara_level")?,
            chara_skills: source.rows("island_chara_skill")?,
            buffs: source.rows("island_buff_template")?,
            shops: source.rows("island_shop_template")?,
            normal_shops: source.rows("island_shop_normal_template")?,
            goods: source.rows("island_shop_goods")?,
            seasons: source.rows("island_season")?,
            dresses: source.rows("island_dress_template")?,
            dress_colors: source.rows("island_dress_colordiff_template")?,
            skin_colors: source.rows("island_skin_colordiff_template")?,
            tasks: source.rows("island_task")?,
            targets: source.rows("island_task_target")?,
            task_tickets: source.rows("island_speedup_ticket")?,
            task_drop_times: source.rows("island_drop_time_set")?,
            storage: source.rows("island_storage_level")?,
            items: source.rows("island_item_data_template")?,
            abilities: source.rows("island_ability_template")?,
            achievements: source.rows("island_achievement")?,
            book: source.rows("island_illustrated_guide")?,
            book_rewards: source.rows("island_collection_reward")?,
            fish: source.rows("island_fish")?,
            exchanges: source.rows("island_exchange_template")?,
            fish_points: source.values("island_fish_point")?,
            order_prices: source.rows("island_order_price")?,
            order_favors: source.rows("island_order_favor")?,
            firm_orders,
            firm_order_activities,
            order_slots: source.rows("island_order_list")?,
            restaurants: source.rows("island_manage_restaurant")?,
            assistants: source.rows("island_manage_assistant")?,
            manage_ranks: source.rows("island_manage_rank")?,
            production_slots: source.rows("island_production_slot")?,
            production_places: source.rows("island_production_place")?,
            ranch_animals: source.rows("island_ranch_animal")?,
            skins: source.rows("island_skin_template")?,
            formulas: source.rows("island_formula")?,
            technologies: source.rows("island_technology_template")?,
            spawns,
            wild_gathers: source.rows("island_wild_gather")?,
            wild_activities: activities
                .iter()
                .filter(|(_, activity)| activity["type"].as_u64() == Some(5003))
                .filter_map(|(&id, activity)| Some((id, Period(activity.get("time")?.clone()))))
                .collect(),
            wild_fragments: source.rows("island_collect_fragment")?,
            wild_objects,
        })
    }

    pub(crate) fn setting_value(&self, key: &str) -> Option<&Value> {
        self.settings.get(key).map(|row| &row.key_value_varchar)
    }

    pub(crate) fn number(&self, key: &str) -> Option<u32> {
        self.settings.get(key).map(|row| row.key_value_int)
    }

    pub(crate) fn ids(&self, key: &str) -> Vec<u32> {
        self.settings
            .get(key)
            .and_then(|row| list_from(row.key_value_varchar.clone()).ok())
            .unwrap_or_default()
    }

    pub(crate) fn season(&self) -> Option<(u32, &Season)> {
        let id = self.number("season_now")?;
        Some((id, self.seasons.get(&id)?))
    }

    pub(crate) fn spawn(&self) -> Option<&Spawn> {
        let spawn = self.spawns.get(&self.number("initial_spawn_point")?)?;
        (spawn.map_id == self.number("initial_scene")?).then_some(spawn)
    }
}

fn list_from<T: DeserializeOwned>(value: Value) -> Result<Vec<T>, String> {
    if value == "" || value == 0 || value.is_null() {
        return Ok(Vec::new());
    }
    value_entries_from(value)?
        .into_iter()
        .map(|value| serde_json::from_value(value).map_err(|error| error.to_string()))
        .collect()
}

fn array_from<T: DeserializeOwned, const N: usize>(value: Value) -> Result<[T; N], String> {
    list_from(value)?
        .try_into()
        .map_err(|_| format!("expected {N} elements"))
}

fn list<'de, D: Deserializer<'de>, T: DeserializeOwned>(
    deserializer: D,
) -> Result<Vec<T>, D::Error> {
    list_from(Value::deserialize(deserializer)?).map_err(serde::de::Error::custom)
}

fn nested_list<'de, D: Deserializer<'de>, T: DeserializeOwned, const N: usize>(
    deserializer: D,
) -> Result<Vec<[T; N]>, D::Error> {
    list::<_, Value>(deserializer)?
        .into_iter()
        .map(|value| array_from(value).map_err(serde::de::Error::custom))
        .collect()
}

fn array<'de, D: Deserializer<'de>, T: DeserializeOwned, const N: usize>(
    deserializer: D,
) -> Result<[T; N], D::Error> {
    array_from(Value::deserialize(deserializer)?).map_err(serde::de::Error::custom)
}

#[cfg(test)]
mod period_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn task_unlock_condition_accepts_nested_arguments() {
        let task: Task = serde_json::from_value(json!({
            "target_id": {"1": 100},
            "reward_exp": 10,
            "trigger_type": 1,
            "unlock_condition": {"1": {"1": 6, "2": {"1": 5, "2": 6}}}
        }))
        .unwrap();
        assert_eq!(task.unlock_condition[0][0], json!(6));
        assert_eq!(task.unlock_condition[0][1], json!({"1": 5, "2": 6}));
    }

    #[test]
    fn period_matches_client_for_unrestricted_and_closed_windows() {
        for value in [json!(null), json!("always"), json!([]), json!({})] {
            assert_eq!(Period(value).window(10, 0), Some((0, 0)));
        }
        for value in [json!("stop"), json!("")] {
            assert_eq!(Period(value).window(10, 0), None);
        }
        let period = Period(json!([
            [[1970, 1, 2], [0, 0, 0]],
            [[1970, 1, 3], [0, 0, 0]]
        ]));
        assert_eq!(period.window(DAY - 1, 0), None);
        assert_eq!(period.window(DAY, 0), Some((DAY, DAY * 2)));
        assert_eq!(period.window(DAY * 2, 0), Some((DAY, DAY * 2)));
        assert_eq!(period.window(DAY * 2 + 1, 0), None);
    }
}
