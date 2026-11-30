use super::catalog::{
    numbered_arrays, numbered_entries, numbered_values, present_value, transform_stages,
    unsigned_value, value_entries,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct GameSetEntry {
    pub key_value: i64,
    #[serde(default)]
    pub description: Option<Value>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct MiniGameConfig {
    #[serde(skip)]
    pub id: u32,
    pub hub_id: u32,
    #[serde(rename = "type", default)]
    pub kind: Option<u32>,
    #[serde(default)]
    pub request_data: Option<u32>,
    #[serde(default)]
    pub simple_config_data: Option<Value>,
    #[serde(default)]
    pub config_data: Option<Value>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ArenaShopConfig {
    #[serde(skip)]
    pub id: u32,
    #[serde(default, deserialize_with = "numbered_arrays")]
    pub commodity_list_common: Vec<[u32; 2]>,
    #[serde(default, deserialize_with = "numbered_arrays")]
    pub commodity_list_1: Vec<[u32; 2]>,
    #[serde(default, deserialize_with = "numbered_arrays")]
    pub commodity_list_2: Vec<[u32; 2]>,
    #[serde(default, deserialize_with = "numbered_arrays")]
    pub commodity_list_3: Vec<[u32; 2]>,
    #[serde(default, deserialize_with = "numbered_arrays")]
    pub commodity_list_4: Vec<[u32; 2]>,
    #[serde(default, deserialize_with = "numbered_arrays")]
    pub commodity_list_5: Vec<[u32; 2]>,
    #[serde(default, deserialize_with = "numbered_values")]
    pub refresh_price: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ShipStatistics {
    #[serde(skip)]
    pub id: u32,
    pub name: String,
    pub nationality: u32,
    #[serde(default)]
    pub attrs: Value,
    #[serde(default)]
    pub attrs_growth: Value,
    #[serde(default)]
    pub attrs_growth_extra: Value,
    #[serde(default)]
    pub rarity: Option<u32>,
    #[serde(rename = "type", default)]
    pub kind: Option<u32>,
    #[serde(default)]
    pub star: Option<u32>,
    #[serde(default)]
    pub skin_id: Option<u32>,
    #[serde(default)]
    pub strategy_list: Vec<[u32; 2]>,
    #[serde(default)]
    pub ammo: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ShipTemplate {
    #[serde(skip)]
    pub id: u32,
    pub group_type: u32,
    #[serde(default)]
    pub star: Option<u32>,
    #[serde(default)]
    pub star_max: Option<u32>,
    #[serde(default)]
    pub max_level: Option<u32>,
    #[serde(default)]
    pub can_get_proficency: Option<u32>,
    #[serde(default)]
    pub strengthen_id: Option<u32>,
    #[serde(default)]
    #[serde(deserialize_with = "numbered_values")]
    pub buff_list_display: Vec<u32>,
    #[serde(default)]
    #[serde(deserialize_with = "numbered_values")]
    pub buff_list: Vec<u32>,
    #[serde(default)]
    pub energy: Option<u32>,
    #[serde(default)]
    pub oil_at_start: Option<u32>,
    #[serde(default)]
    pub oil_at_end: Option<u32>,
    #[serde(default)]
    pub equip_id_1: Option<Value>,
    #[serde(default)]
    pub equip_id_2: Option<Value>,
    #[serde(default)]
    pub equip_id_3: Option<Value>,
    #[serde(default, deserialize_with = "numbered_values")]
    pub equip_1: Vec<u32>,
    #[serde(default, deserialize_with = "numbered_values")]
    pub equip_2: Vec<u32>,
    #[serde(default, deserialize_with = "numbered_values")]
    pub equip_3: Vec<u32>,
    #[serde(default, deserialize_with = "numbered_values")]
    pub equip_4: Vec<u32>,
    #[serde(default, deserialize_with = "numbered_values")]
    pub equip_5: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ShipBreakout {
    #[serde(skip)]
    pub id: u32,
    #[serde(default)]
    pub breakout_id: Option<u32>,
    #[serde(default)]
    pub level: Option<u32>,
    #[serde(default)]
    pub use_char_num: Option<u32>,
    #[serde(default)]
    pub use_gold: Option<u32>,
    #[serde(default)]
    pub use_item: Option<Value>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct EquipSkinTemplate {
    #[serde(skip)]
    pub id: u32,
    #[serde(default, deserialize_with = "numbered_values")]
    pub equip_type: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ShipGroup {
    #[serde(skip)]
    pub id: u32,
    #[serde(default)]
    pub group_type: Option<u32>,
    #[serde(default)]
    pub handbook_type: Option<u32>,
    #[serde(default)]
    #[serde(rename = "type")]
    pub type_id: Option<u32>,
    #[serde(default)]
    pub blueprint: Option<Value>,
    #[serde(default)]
    pub share_group_id: Option<Value>,
    #[serde(default)]
    pub hide: Option<u32>,
    #[serde(default, deserialize_with = "present_value")]
    pub description: Option<Value>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SkillTemplate {
    #[serde(skip)]
    pub id: u32,
    pub max_level: u32,
    #[serde(default)]
    #[serde(rename = "type")]
    pub skill_type: Option<u32>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Strengthen {
    #[serde(skip)]
    pub id: u32,
    #[serde(default)]
    #[serde(deserialize_with = "numbered_values")]
    pub durability: Vec<u32>,
    #[serde(default)]
    #[serde(deserialize_with = "numbered_values")]
    pub level_exp: Vec<u32>,
    #[serde(default)]
    #[serde(deserialize_with = "numbered_values")]
    pub attr_exp: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct IntimacyTemplate {
    #[serde(skip)]
    pub id: u32,
    pub upper_bound: u32,
    #[serde(default)]
    pub lower_bound: Option<u32>,
    #[serde(default)]
    pub attr_bonus: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Transform {
    #[serde(skip)]
    pub id: u32,
    #[serde(default)]
    pub ship_id: Option<Value>,
    #[serde(default)]
    #[serde(deserialize_with = "numbered_values")]
    pub transform_list: Vec<u32>,
    #[serde(default)]
    pub level: Option<u32>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct TransformTemplate {
    #[serde(skip)]
    pub id: u32,
    #[serde(default)]
    pub skill_id: u32,
    #[serde(default)]
    pub level: Option<u32>,
    #[serde(default)]
    pub ship_id: Option<Value>,
    #[serde(default)]
    pub max_level: Option<u32>,
    #[serde(default)]
    pub condition: Option<Value>,
    #[serde(default, deserialize_with = "value_entries")]
    pub effect: Vec<Value>,
    #[serde(default, deserialize_with = "numbered_values")]
    pub edit_trans: Vec<u32>,
    #[serde(default)]
    pub skin_id: Option<u32>,
    #[serde(default)]
    pub use_gold: Option<u32>,
    #[serde(default)]
    pub use_ship: Option<u32>,
    #[serde(default, deserialize_with = "numbered_values")]
    pub condition_id: Vec<u32>,
    #[serde(default)]
    pub level_limit: Option<u32>,
    #[serde(default)]
    pub star_limit: Option<u32>,
    #[serde(default)]
    pub use_item: Option<Value>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ShipDataTrans {
    #[serde(skip)]
    pub id: u32,
    #[serde(default)]
    pub skill_id: u32,
    #[serde(default)]
    #[serde(deserialize_with = "transform_stages")]
    pub transform_list: Vec<Vec<(u32, u32)>>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ShipBlueprint {
    #[serde(skip)]
    pub id: u32,
    #[serde(default, deserialize_with = "numbered_values")]
    pub strengthen_effect: Vec<u32>,
    #[serde(default, deserialize_with = "numbered_values")]
    pub fate_strengthen: Vec<u32>,
    #[serde(default)]
    pub strengthen_item: Option<u32>,
    #[serde(default, deserialize_with = "numbered_values")]
    pub gain_item_id: Vec<u32>,
    #[serde(default)]
    pub price: Option<u32>,
    #[serde(default)]
    pub is_pursuing: Option<u32>,
    #[serde(default)]
    pub blueprint_version: Option<u32>,
    #[serde(default)]
    pub unlock_task: Option<Value>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct TaskTemplate {
    #[serde(skip)]
    pub id: u32,
    pub target_num: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct MetaRepair {
    #[serde(skip)]
    pub id: u32,
    pub item_id: u32,
    pub item_num: u32,
    pub repair_exp: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BlueprintStrengthen {
    #[serde(skip)]
    pub id: u32,
    pub lv: u32,
    #[serde(default)]
    pub need_exp: Option<u32>,
    #[serde(default)]
    pub need_lv: Option<u32>,
    #[serde(default)]
    pub effect_attr: Value,
    #[serde(default)]
    pub effect_breakout: u32,
    #[serde(default)]
    pub effect_skill: Value,
    #[serde(default)]
    pub change_skill: Value,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ShipLevel {
    #[serde(skip)]
    pub id: u32,
    #[serde(default)]
    pub level: Option<u32>,
    #[serde(default)]
    pub exp: Option<u32>,
    #[serde(default)]
    pub fight_oil_ratio: Option<u32>,
    #[serde(default)]
    pub exp_ur: Option<u32>,
    #[serde(default)]
    pub level_limit: Option<u32>,
    #[serde(default, deserialize_with = "numbered_arrays")]
    pub need_item_rarity2: Vec<[u32; 3]>,
    #[serde(default, deserialize_with = "numbered_arrays")]
    pub need_item_rarity3: Vec<[u32; 3]>,
    #[serde(default, deserialize_with = "numbered_arrays")]
    pub need_item_rarity4: Vec<[u32; 3]>,
    #[serde(default, deserialize_with = "numbered_arrays")]
    pub need_item_rarity5: Vec<[u32; 3]>,
    #[serde(default, deserialize_with = "numbered_arrays")]
    pub need_item_rarity6: Vec<[u32; 3]>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SkinTemplate {
    #[serde(skip)]
    pub id: u32,
    pub ship_group: u32,
    pub name: String,
    #[serde(default)]
    pub skin_type: Option<i32>,
    #[serde(default)]
    pub no_showing: Option<Value>,
    #[serde(default)]
    pub show_time: Option<Value>,
    #[serde(default)]
    pub time: Option<Value>,
    #[serde(rename = "isHX", default)]
    pub is_hx: Option<Value>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ItemStatistics {
    #[serde(skip)]
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub rarity: Option<u32>,
    #[serde(default)]
    pub usage_arg: Option<Value>,
    #[serde(default)]
    pub display_icon: Option<Value>,
    #[serde(default)]
    pub r#type: Option<u32>,
    #[serde(default)]
    pub compose_number: Option<u32>,
    #[serde(default)]
    pub target_id: Option<u32>,
    #[serde(default)]
    pub price: Option<Value>,
    #[serde(default)]
    pub usage: Option<String>,
    #[serde(default)]
    pub max_num: Option<u32>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub(crate) struct Expedition {
    #[serde(default, deserialize_with = "unsigned_value")]
    pub(super) id: Option<u64>,
    #[serde(default, deserialize_with = "unsigned_value")]
    pub(crate) exp: Option<u64>,
    #[serde(default, deserialize_with = "unsigned_value")]
    pub(crate) exp_commander: Option<u64>,
    #[serde(default, deserialize_with = "unsigned_value")]
    pub(crate) level: Option<u64>,
    #[serde(rename = "type", default, deserialize_with = "unsigned_value")]
    pub(crate) kind: Option<u64>,
    #[serde(default, deserialize_with = "present_value")]
    pub(crate) award_display: Option<Value>,
    #[serde(default, deserialize_with = "unsigned_value")]
    pub(crate) dungeon_id: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct CommanderCreateMaterial {
    pub id: u32,
    pub use_item: u32,
    pub number_1: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct CommanderTemplate {
    pub id: u32,
    pub rarity: u32,
    pub skill_id: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct CommissionConfig {
    #[serde(default, rename = "type")]
    _type: u32,
    #[serde(default, rename = "time")]
    _time: u32,
    #[serde(default, rename = "exp")]
    _exp: u32,
    #[serde(
        default,
        rename = "drop_display",
        deserialize_with = "numbered_entries"
    )]
    _drop_display: Vec<CommissionDisplay>,
    #[serde(default, rename = "special_drop")]
    _special_drop: Option<Value>,
    #[serde(default, rename = "collect_time")]
    _collect_time: u32,
    #[serde(default, rename = "ship_num")]
    _ship_num: u32,
    #[serde(default, rename = "ship_lv")]
    _ship_lv: u32,
    #[serde(default, rename = "ship_type", deserialize_with = "numbered_values")]
    _ship_type: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize)]
struct CommissionDisplay {
    #[serde(rename = "type")]
    _type: u32,
    #[serde(rename = "id")]
    _id: u32,
    #[serde(rename = "nums")]
    _nums: String,
}
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct CommanderTalentTemplate {
    pub id: u32,
    #[serde(default)]
    pub max_level: u32,
    #[serde(default)]
    pub ability_refresh_type: u32,
    #[serde(default, deserialize_with = "numbered_values")]
    pub ability_show: Vec<u32>,
    #[serde(default)]
    pub nationality: u32,
}

#[derive(Clone, Debug)]
pub(super) struct CommanderDataRow {
    pub(super) template: CommanderTemplate,
    pub(super) talent: CommanderTalentTemplate,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct CommanderAbilityTemplate {
    pub id: u32,
    pub group_id: u32,
    pub worth: u32,
    pub next: u32,
    #[serde(default)]
    pub cost: u32,
    #[serde(default, deserialize_with = "value_entries")]
    pub add: Vec<Value>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct CommanderAbilityGroup {
    pub id: u32,
    #[serde(default, deserialize_with = "numbered_values")]
    pub ability_list: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct CommanderSkillTemplate {
    pub id: u32,
    #[serde(default)]
    pub exp: u32,
    #[serde(default)]
    pub next_id: u32,
}
