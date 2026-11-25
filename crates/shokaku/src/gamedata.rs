use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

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
    pub rarity: Option<u32>,
    #[serde(rename = "type", default)]
    pub kind: Option<u32>,
    #[serde(default)]
    pub star: Option<u32>,
    #[serde(default)]
    pub skin_id: Option<u32>,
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
    #[serde(default)]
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
pub(crate) struct CommissionConfig {
    #[serde(default)]
    pub(crate) r#type: u32,
    #[serde(default)]
    pub(crate) time: u32,
    #[serde(default)]
    pub(crate) exp: u32,
    #[serde(default, deserialize_with = "numbered_entries")]
    pub(crate) drop_display: Vec<CommissionDisplay>,
    #[serde(default)]
    pub(crate) special_drop: Option<Value>,
    #[serde(default)]
    pub(crate) collect_time: u32,
    #[serde(default)]
    pub(crate) ship_num: u32,
    #[serde(default)]
    pub(crate) ship_lv: u32,
    #[serde(default, deserialize_with = "numbered_values")]
    pub(crate) ship_type: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct CommissionDisplay {
    pub(crate) r#type: u32,
    pub(crate) id: u32,
    pub(crate) nums: String,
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

#[derive(Clone, Debug)]
pub struct GameData {
    pub(crate) equipment_compositions: BTreeMap<u32, Value>,
    pub(crate) equipment_templates: BTreeMap<u32, Value>,
    breakouts: Option<BTreeMap<u32, ShipBreakout>>,
    equip_skin_templates: Option<BTreeMap<u32, EquipSkinTemplate>>,
    commander_materials: BTreeMap<u32, CommanderCreateMaterial>,
    commander_templates: BTreeMap<u32, CommanderTemplate>,
    commander_talent_templates: BTreeMap<u32, CommanderTalentTemplate>,
    commander_abilities: BTreeMap<u32, CommanderAbilityTemplate>,
    commander_ability_groups: BTreeMap<u32, CommanderAbilityGroup>,
    cartoons: Option<BTreeMap<u32, Value>>,
    pub(crate) gallery_config: BTreeMap<u32, Value>,
    pub(crate) music_collect_config: BTreeMap<u32, Value>,
    pub(crate) furniture_shop: BTreeMap<u32, Value>,
    templates: BTreeMap<u32, ShipTemplate>,
    groups: Option<BTreeMap<u32, ShipGroup>>,
    skills: Option<BTreeMap<u32, SkillTemplate>>,
    strengthens: Option<BTreeMap<u32, Strengthen>>,
    transforms: Option<BTreeMap<u32, Transform>>,
    transform_templates: Option<BTreeMap<u32, TransformTemplate>>,
    intimacies: Option<BTreeMap<u32, IntimacyTemplate>>,
    ship_levels: Option<BTreeMap<u32, ShipLevel>>,
    ship_trans: Option<BTreeMap<u32, ShipDataTrans>>,
    blueprints: Option<BTreeMap<u32, ShipBlueprint>>,
    blueprint_strengthens: Option<BTreeMap<u32, BlueprintStrengthen>>,
    meta_repairs: Option<BTreeMap<u32, MetaRepair>>,
    meta_strengthens: Option<BTreeMap<u32, Value>>,
    task_templates: Option<BTreeMap<u32, TaskTemplate>>,
    meta_breakout: Option<BTreeMap<u32, u32>>,
    meta_breakout_rows: Option<BTreeMap<u32, Value>>,
    meta_skill_tasks: Option<BTreeMap<u32, Value>>,
    gamesets: BTreeMap<String, GameSetEntry>,
    user_levels: BTreeMap<u32, Value>,
    pub(crate) player_resources: BTreeMap<u32, Value>,
    ships: BTreeMap<u32, ShipStatistics>,
    skins: BTreeMap<u32, SkinTemplate>,
    items: BTreeMap<u32, ItemStatistics>,
    pub(crate) tasks: BTreeMap<u32, Value>,
    pub(crate) handbook_pages: BTreeMap<u32, Value>,
    pub(crate) weekly_tasks: BTreeMap<u32, Value>,
    dorm3d: BTreeMap<String, BTreeMap<u32, Value>>,
    dorm3d_settings: BTreeMap<String, Value>,
    world_tasks: BTreeMap<u32, Value>,
    world_tables: BTreeMap<String, BTreeMap<u32, Value>>,
    backyard_tables: BTreeMap<String, BTreeMap<u32, Value>>,
    mini_games: BTreeMap<u32, MiniGameConfig>,
    arena_shops: BTreeMap<u32, ArenaShopConfig>,
    mini_game_hubs: BTreeMap<u32, Value>,
    child2_site_normal: BTreeMap<u32, Value>,
    game_rooms: BTreeMap<u32, Value>,
    game_room_shop: BTreeMap<u32, Value>,
    activity_map_event_list: BTreeMap<u32, Value>,
    activity_task_permanent: BTreeMap<u32, Value>,
    activity_re: BTreeMap<u32, Value>,
    activity_re_timer: BTreeMap<u32, Value>,
    activity_templates: BTreeMap<u32, Value>,
    party_invitations: BTreeMap<u32, Value>,
    shops: BTreeMap<u32, Value>,
    newserver_shop: BTreeMap<u32, Value>,
    atelier_items: BTreeMap<u32, Value>,
    atelier_recipes: BTreeMap<u32, Value>,
    atelier_circles: BTreeMap<u32, Value>,
    city_rebuild_tables: BTreeMap<String, BTreeMap<u32, Value>>,
    shopping_street: BTreeMap<u32, Value>,
    medal_goods: BTreeMap<u32, Value>,
    medal_templates: BTreeMap<u32, Value>,
    pub(crate) instagram: crate::instagram_posts::PostConfig,
    pub(crate) love_letter_rewards: BTreeMap<u32, serde_json::Value>,
    pub(crate) love_letter_content: BTreeMap<u32, crate::love_letter_unlock::Letter>,
    pub(crate) love_letter_characters: BTreeMap<u32, crate::love_letter_data::Character>,
    pub(crate) collection_templates: BTreeMap<u32, Value>,
    pub(crate) chapter_auto_statistics: BTreeMap<u32, Value>,
    pub(crate) chapter_templates: BTreeMap<u32, Value>,
    pub(crate) world_auto_statistics: BTreeMap<u32, Value>,
    pub(crate) commissions: BTreeMap<u32, CommissionConfig>,
    #[allow(dead_code)]
    pub(crate) island: crate::island_config::IslandConfig,
}

fn page_link(value: &Option<Value>, page: u32) -> bool {
    value
        .as_ref()
        .and_then(Value::as_array)
        .is_some_and(|entries| {
            entries.iter().any(|entry| {
                let Some(link) = entry
                    .as_array()
                    .and_then(|items| items.get(1))
                    .and_then(Value::as_array)
                else {
                    return false;
                };
                link.first().and_then(Value::as_str) == Some("GETBOAT")
                    && link
                        .get(1)
                        .and_then(|params| params.get("page"))
                        .and_then(Value::as_u64)
                        == Some(u64::from(page))
                    && link
                        .get(1)
                        .and_then(|params| params.get("projectName"))
                        .is_none_or(|project| project.is_null() || project.as_str() == Some(""))
            })
        })
}

impl GameData {
    pub fn load(dir: impl AsRef<Path>) -> io::Result<GameData> {
        let dir = dir.as_ref();
        let gamesets = read_json(dir.join("gameset.json"))?;
        let game_rooms = read_optional(dir.join("game_room_template.json"))?.unwrap_or_default();
        let game_room_shop =
            read_optional(dir.join("gameroom_shop_template.json"))?.unwrap_or_default();
        let activity_map_event_list =
            read_optional(dir.join("activity_map_event_list.json"))?.unwrap_or_default();
        let shops = read_optional(dir.join("shop_template.json"))?.unwrap_or_default();
        let shopping_street = read_optional(dir.join("navalacademy_shoppingstreet_template.json"))?
            .unwrap_or_default();
        let medal_goods =
            read_optional(dir.join("honormedal_goods_list.json"))?.unwrap_or_default();
        let medal_templates = read_optional(dir.join("medal_template.json"))?.unwrap_or_default();
        let mut mini_games = read_optional(dir.join("mini_game.json"))?.unwrap_or_default();
        let mut arena_shops: BTreeMap<u32, ArenaShopConfig> =
            read_optional(dir.join("arena_data_shop.json"))?.unwrap_or_default();
        let mut city_rebuild_tables = BTreeMap::new();
        for name in [
            "activity_ninja_building",
            "activity_ninja_city",
            "activity_ninja_buff",
            "activity_ninja_enemy",
            "extraenemy_series_template",
            "extraenemy_template",
        ] {
            city_rebuild_tables.insert(
                name.to_string(),
                read_optional(dir.join(format!("{name}.json")))?.unwrap_or_default(),
            );
        }
        let mini_game_hubs = read_optional(dir.join("mini_game_hub.json"))?.unwrap_or_default();
        let activity_task_permanent =
            read_optional(dir.join("activity_task_permanent.json"))?.unwrap_or_default();
        let activity_templates =
            read_optional(dir.join("activity_template.json"))?.unwrap_or_default();
        let activity_re = read_optional(dir.join("activity_re.json"))?.unwrap_or_default();
        let activity_re_timer =
            read_optional(dir.join("activity_re_timer.json"))?.unwrap_or_default();
        let party_invitations =
            read_optional(dir.join("activity_partyinvitation_template.json"))?.unwrap_or_default();
        let mut ships: BTreeMap<u32, ShipStatistics> =
            read_json(dir.join("ship_data_statistics.json"))?;
        let mut skins: BTreeMap<u32, SkinTemplate> =
            read_json(dir.join("ship_skin_template.json"))?;
        let mut items: BTreeMap<u32, ItemStatistics> =
            read_json(dir.join("item_data_statistics.json"))?;
        let mut dorm3d = BTreeMap::new();
        for name in [
            "ins_unlock",
            "ins_chat_group",
            "ins_telephone_group",
            "ins_template",
            "collection_template",
            "dialogue_group",
            "rooms",
            "dorm_template",
            "favor",
            "favor_trigger",
            "gift",
            "furniture_template",
            "furniture_slot_template",
            "task_data_template",
        ] {
            let filename = format!("dorm3d_{name}.json");
            if let Some(rows) = read_optional::<BTreeMap<String, Value>>(dir.join(filename))? {
                let rows = rows
                    .into_iter()
                    .map(|(id, row)| {
                        id.parse::<u32>().map(|id| (id, row)).map_err(|_| {
                            io::Error::new(ErrorKind::InvalidData, "invalid Dorm3d row id")
                        })
                    })
                    .collect::<io::Result<BTreeMap<_, _>>>()?;
                dorm3d.insert(name.to_owned(), rows);
            }
        }
        let dorm3d_settings = read_optional(dir.join("dorm3d_set.json"))?.unwrap_or_default();
        let world_tasks =
            read_optional::<BTreeMap<String, Value>>(dir.join("world_task_data.json"))?
                .unwrap_or_default()
                .into_iter()
                .map(|(id, row)| {
                    id.parse::<u32>().map(|id| (id, row)).map_err(|_| {
                        io::Error::new(ErrorKind::InvalidData, "invalid world task row id")
                    })
                })
                .collect::<io::Result<BTreeMap<_, _>>>()?;
        let mut world_tables = BTreeMap::new();
        for name in [
            "technology_data_template",
            "skill_need_exp",
            "benefit_buff_template",
            "tutorial_handbook_task",
            "world_item_data_template",
            "world_goods_data",
            "world_newshop_data",
            "world_port_data",
            "ship_strengthen_meta",
            "world_target_data",
            "world_auto_statistics",
            "expedition_data_template",
            "expedition_daily_template",
            "item_virtual_data_statistics",
            "chapter_template",
            "world_chapter_colormask",
            "spweapon_data_statistics",
            "spweapon_upgrade",
            "spweapon_type",
            "equip_upgrade_data",
            "item_data_statistics",
            "soundstory_template",
            "storeup_data_template",
            "activity_shop_template",
            "month_shop_template",
            "quota_shop_template",
            "mail_storeroom",
            "activity_template",
            "battlepass_task_group",
            "survey_data_template",
            "activity_event_worldboss",
            "activity_event_pt",
            "re_map_template",
            "activity_vote",
            "activity_partyinvitation_template",
            "activity_ryza_recipe",
            "activity_ryza_item",
            "activity_ryza_recipe_circle",
            "activity_ninja_buff",
            "newserver_shop_template",
            "blackfriday_shop_template",
            "ship_data_create_material",
            "ship_data_group",
            "ship_data_by_type",
            "ship_data_by_star",
            "return_sign_template",
            "return_pt_template",
            "return_task_template",
        ] {
            let rows = read_optional::<BTreeMap<String, Value>>(dir.join(format!("{name}.json")))?
                .unwrap_or_default()
                .into_iter()
                .map(|(id, row)| {
                    id.parse::<u32>().map(|id| (id, row)).map_err(|_| {
                        io::Error::new(ErrorKind::InvalidData, "invalid world config row id")
                    })
                })
                .collect::<io::Result<BTreeMap<_, _>>>()?;
            world_tables.insert(name.to_owned(), rows);
        }
        let mut backyard_tables = BTreeMap::new();
        for name in [
            "furniture_shop_template",
            "furniture_data_template",
            "dorm_data_template",
        ] {
            let rows = read_optional::<BTreeMap<String, Value>>(dir.join(format!("{name}.json")))?
                .unwrap_or_default()
                .into_iter()
                .map(|(id, row)| {
                    id.parse::<u32>().map(|id| (id, row)).map_err(|_| {
                        io::Error::new(ErrorKind::InvalidData, "invalid backyard config row id")
                    })
                })
                .collect::<io::Result<BTreeMap<_, _>>>()?;
            backyard_tables.insert(name.to_owned(), rows);
        }
        for (id, row) in &mut ships {
            row.id = *id;
        }
        for (id, row) in &mut skins {
            row.id = *id;
        }
        for (id, row) in &mut items {
            row.id = *id;
        }
        assign_ids(&mut arena_shops);
        let mut templates = read_optional(dir.join("ship_data_template.json"))?.unwrap_or_default();
        let mut breakouts = load_rows(dir, "ship_data_breakout.json")?;
        let mut equip_skin_templates = load_rows(dir, "equip_skin_template.json")?;
        let mut groups = load_rows(dir, "ship_data_group.json")?;
        let mut skills = load_rows(dir, "skill_data_template.json")?;
        let mut strengthens = load_rows(dir, "ship_data_strengthen.json")?;
        let mut transforms = load_rows(dir, "ship_transform.json")?;
        let mut transform_templates = load_rows(dir, "transform_data_template.json")?;
        let mut intimacies = load_rows(dir, "intimacy_template.json")?;
        let mut ship_levels = load_rows(dir, "ship_level.json")?;
        let mut ship_trans = load_rows(dir, "ship_data_trans.json")?;
        let mut blueprints = load_rows(dir, "ship_data_blueprint.json")?;
        let mut blueprint_strengthens = load_rows(dir, "ship_strengthen_blueprint.json")?;
        let mut meta_repairs = load_rows(dir, "ship_meta_repair.json")?;
        let meta_strengthens = read_optional(dir.join("ship_strengthen_meta.json"))?;
        let mut task_templates = load_rows(dir, "task_data_template.json")?;
        let meta_breakout = read_optional(dir.join("ship_meta_breakout.json"))?;
        let meta_breakout_rows = read_optional(dir.join("ship_meta_breakout_rows.json"))?;
        let meta_skill_tasks = read_optional(dir.join("ship_meta_skilltask.json"))?;
        assign_ids(&mut templates);
        assign_ids_optional(&mut breakouts);
        assign_ids_optional(&mut equip_skin_templates);
        assign_ids(&mut mini_games);
        assign_ids_optional(&mut groups);
        assign_ids_optional(&mut skills);
        assign_ids_optional(&mut strengthens);
        assign_ids_optional(&mut transforms);
        assign_ids_optional(&mut transform_templates);
        assign_ids_optional(&mut intimacies);
        assign_ids_optional(&mut ship_levels);
        assign_ids_optional(&mut ship_trans);
        assign_ids_optional(&mut blueprints);
        assign_ids_optional(&mut blueprint_strengthens);
        assign_ids_optional(&mut meta_repairs);
        assign_ids_optional(&mut task_templates);
        let cartoons = read_optional(dir.join("cartoon.json"))?;
        Ok(GameData {
            equipment_compositions: read_optional(dir.join("compose_data_template.json"))?
                .unwrap_or_default(),
            equipment_templates: read_optional(dir.join("equip_data_template.json"))?
                .unwrap_or_default(),
            breakouts,
            equip_skin_templates,
            commander_materials: read_optional(dir.join("commander_data_create_material.json"))?
                .unwrap_or_default(),
            commander_templates: read_optional(dir.join("commander_data_template.json"))?
                .unwrap_or_default(),
            commander_talent_templates: load_rows(dir, "commander_data_template.json")?
                .unwrap_or_default(),
            commander_abilities: load_rows(dir, "commander_ability_template.json")?
                .unwrap_or_default(),
            commander_ability_groups: load_rows(dir, "commander_ability_group.json")?
                .unwrap_or_default(),
            cartoons,
            gallery_config: read_optional(dir.join("gallery_config.json"))?.unwrap_or_default(),
            music_collect_config: read_optional(dir.join("music_collect_config.json"))?
                .unwrap_or_default(),
            furniture_shop: read_optional(dir.join("furniture_shop_template.json"))?
                .unwrap_or_default(),
            templates,
            groups,
            skills,
            strengthens,
            transforms,
            transform_templates,
            intimacies,
            ship_levels,
            ship_trans,
            blueprints,
            blueprint_strengthens,
            meta_repairs,
            meta_strengthens,
            task_templates,
            meta_breakout,
            meta_breakout_rows,
            meta_skill_tasks,
            gamesets,
            user_levels: read_optional(dir.join("user_level.json"))?.unwrap_or_default(),
            player_resources: read_optional(dir.join("player_resource.json"))?.unwrap_or_default(),
            ships,
            skins,
            items,
            tasks: load_rows(dir, "task_data_template.json")?.unwrap_or_default(),
            handbook_pages: load_rows(dir, "tutorial_handbook_task.json")?.unwrap_or_default(),
            weekly_tasks: load_rows(dir, "weekly_task_template.json")?.unwrap_or_default(),
            dorm3d,
            dorm3d_settings,
            world_tasks,
            world_tables,
            backyard_tables,
            mini_games,
            arena_shops,
            mini_game_hubs,
            child2_site_normal: read_optional(dir.join("child2_site_normal.json"))?
                .unwrap_or_default(),
            game_rooms,
            game_room_shop,
            activity_map_event_list,
            activity_task_permanent,
            activity_re,
            activity_re_timer,
            activity_templates,
            party_invitations,
            shops,
            newserver_shop: read_optional(dir.join("newserver_shop_template.json"))?
                .unwrap_or_default(),
            atelier_items: read_optional(dir.join("activity_ryza_item.json"))?.unwrap_or_default(),
            atelier_recipes: read_optional(dir.join("activity_ryza_recipe.json"))?
                .unwrap_or_default(),
            atelier_circles: read_optional(dir.join("activity_ryza_recipe_circle.json"))?
                .unwrap_or_default(),
            city_rebuild_tables,
            shopping_street,
            medal_goods,
            medal_templates,
            instagram: crate::instagram_posts::PostConfig::load(dir)?,
            love_letter_rewards: read_optional(dir.join("lover_reward.json"))?.unwrap_or_default(),
            love_letter_content: read_optional(dir.join("lover_letter_content.json"))?
                .unwrap_or_default(),
            love_letter_characters: read_optional(dir.join("lover_character_template.json"))?
                .unwrap_or_default(),
            collection_templates: read_optional(dir.join("collection_template.json"))?
                .unwrap_or_default(),
            chapter_auto_statistics: read_optional(dir.join("chapter_auto_statistics.json"))?
                .unwrap_or_default(),
            chapter_templates: read_optional::<BTreeMap<u32, Value>>(
                dir.join("chapter_template.json"),
            )?
            .unwrap_or_default()
            .into_iter()
            .map(|(id, mut row)| {
                normalize_chapter_arrays(&mut row);
                (id, row)
            })
            .collect(),
            world_auto_statistics: read_optional(dir.join("world_auto_statistics.json"))?
                .unwrap_or_default(),
            commissions: read_optional(dir.join("collection_template.json"))?.unwrap_or_default(),
            island: crate::island_config::IslandConfig::load(dir)?,
        })
    }

    pub fn cartoon_exists(&self, id: u32) -> bool {
        self.cartoons
            .as_ref()
            .is_some_and(|rows| rows.contains_key(&id))
    }
    pub fn ship_template(&self, id: u32) -> Option<&ShipTemplate> {
        self.templates.get(&id)
    }
    pub fn ship_breakout(&self, id: u32) -> Option<&ShipBreakout> {
        self.breakouts.as_ref()?.get(&id)
    }
    pub fn equip_skin_template(&self, id: u32) -> Option<&EquipSkinTemplate> {
        self.equip_skin_templates.as_ref()?.get(&id)
    }
    pub fn ship_level(&self, level: u32) -> Option<&ShipLevel> {
        self.ship_levels.as_ref()?.get(&level)
    }
    pub fn ship_level_rows(&self) -> Option<impl Iterator<Item = &ShipLevel>> {
        Some(self.ship_levels.as_ref()?.values())
    }
    pub(crate) fn shop_templates(&self) -> impl Iterator<Item = (&u32, &Value)> {
        self.shops.iter()
    }
    pub(crate) fn shopping_street(&self, level: u32) -> Option<&Value> {
        self.shopping_street.get(&level)
    }

    pub(crate) fn medal_goods(&self) -> impl Iterator<Item = (&u32, &Value)> {
        self.medal_goods.iter()
    }
    pub(crate) fn medal_template(&self, id: u32) -> Option<&Value> {
        self.medal_templates.get(&id)
    }
    pub fn commander_material(&self, id: u32) -> Option<&CommanderCreateMaterial> {
        self.commander_materials.get(&id)
    }
    pub fn commander_templates(&self) -> impl Iterator<Item = &CommanderTemplate> {
        self.commander_templates.values()
    }
    pub fn commander_talent_template(&self, id: u32) -> Option<&CommanderTalentTemplate> {
        self.commander_talent_templates.get(&id)
    }
    pub fn commander_ability(&self, id: u32) -> Option<&CommanderAbilityTemplate> {
        self.commander_abilities.get(&id)
    }
    pub fn commander_abilities(&self) -> impl Iterator<Item = &CommanderAbilityTemplate> {
        self.commander_abilities.values()
    }
    pub fn commander_ability_groups(&self) -> impl Iterator<Item = &CommanderAbilityGroup> {
        self.commander_ability_groups.values()
    }
    pub fn ship_group(&self, group_type: u32) -> Option<&ShipGroup> {
        self.groups
            .as_ref()?
            .values()
            .find(|row| row.group_type == Some(group_type))
    }
    pub fn templates_of_group(&self, group_type: u32) -> Vec<&ShipTemplate> {
        self.templates
            .values()
            .filter(|row| row.group_type == group_type)
            .collect()
    }
    pub fn skill(&self, id: u32) -> Option<&SkillTemplate> {
        self.skills.as_ref()?.get(&id)
    }
    pub fn strengthen(&self, id: u32) -> Option<&Strengthen> {
        self.strengthens.as_ref()?.get(&id)
    }
    pub fn skin(&self, id: u32) -> Option<&SkinTemplate> {
        self.skins.get(&id)
    }
    pub fn skins(&self) -> Vec<&SkinTemplate> {
        self.skins.values().collect()
    }
    pub fn ship_groups(&self) -> Vec<&ShipGroup> {
        self.groups
            .as_ref()
            .map(|rows| rows.values().collect())
            .unwrap_or_default()
    }
    pub fn ship_templates(&self) -> impl Iterator<Item = &ShipTemplate> {
        self.templates.values()
    }
    pub fn requisition_ship_templates(&self) -> impl Iterator<Item = u32> + '_ {
        self.groups
            .as_ref()
            .into_iter()
            .flat_map(|groups| groups.values())
            .filter(|group| page_link(&group.description, 3))
            .filter_map(|group| group.group_type.map(|id| id * 10 + 1))
            .filter(|id| self.templates.contains_key(id))
    }
    pub fn intimacy(&self, id: u32) -> Option<&IntimacyTemplate> {
        self.intimacies.as_ref()?.get(&id)
    }
    pub fn max_intimacy(&self) -> Option<u32> {
        self.intimacies
            .as_ref()?
            .values()
            .map(|template| template.upper_bound)
            .max()
    }
    pub fn transform(&self, id: u32) -> Option<&Transform> {
        self.transforms.as_ref()?.get(&id)
    }
    pub fn transform_template(&self, id: u32) -> Option<&TransformTemplate> {
        self.transform_templates.as_ref()?.get(&id)
    }
    pub fn ship_trans(&self, group_type: u32) -> Option<&ShipDataTrans> {
        self.ship_trans.as_ref()?.get(&group_type)
    }
    pub fn transform_node(&self, id: u32) -> Option<&TransformTemplate> {
        self.transform_template(id)
    }
    pub fn is_meta(&self, template_id: u32) -> bool {
        self.meta_breakout
            .as_ref()
            .is_some_and(|ids| ids.values().any(|id| *id == template_id))
    }
    pub fn is_blueprint(&self, group_type: u32) -> bool {
        self.ship_group(group_type)
            .and_then(|group| group.handbook_type)
            == Some(2)
    }
    pub fn is_test_ship(&self, template_id: u32) -> bool {
        [
            "test_ship_config_1",
            "test_ship_config_2",
            "test_ship_config_3",
        ]
        .iter()
        .filter_map(|key| self.gameset(key))
        .any(|entry| entry.key_value == i64::from(template_id))
    }
    pub fn test_ship_can_upgrade(&self, template_id: u32, rarity: u32) -> bool {
        [
            ("test_ship_config_1", &[2, 3, 4][..]),
            ("test_ship_config_2", &[5][..]),
            ("test_ship_config_3", &[6][..]),
        ]
        .iter()
        .any(|(key, rarities)| {
            self.gameset(key)
                .is_some_and(|entry| entry.key_value == i64::from(template_id))
                && rarities.contains(&rarity)
        })
    }
    pub fn blueprint_max_level(&self, template_id: u32) -> Option<u32> {
        let group = self.ship_template(template_id)?.group_type;
        let blueprint = self.blueprints.as_ref()?.get(&group)?;
        let last_id = *blueprint.strengthen_effect.last()?;
        self.blueprint_strengthens
            .as_ref()?
            .get(&last_id)
            .map(|row| row.lv)
    }
    pub fn blueprint_item(&self, template_id: u32) -> Option<(u32, u32)> {
        let group = self.ship_template(template_id)?.group_type;
        let blueprint = self.blueprints.as_ref()?.get(&group)?;
        let item_id = blueprint.strengthen_item?;
        let usage = self.items.get(&item_id)?.usage_arg.as_ref()?;
        let exp = usage.as_array()?.first()?.as_u64()?;
        Some((item_id, u32::try_from(exp).ok()?))
    }
    pub fn blueprint_unlock_items(&self, group: u32) -> Option<&[u32]> {
        Some(&self.blueprints.as_ref()?.get(&group)?.gain_item_id)
    }
    pub fn blueprint_task_ids(&self, group: u32) -> Vec<u32> {
        let Some(Value::Object(tasks)) = self
            .blueprints
            .as_ref()
            .and_then(|rows| rows.get(&group)?.unlock_task.as_ref())
        else {
            return Vec::new();
        };
        let mut entries: Vec<_> = tasks
            .iter()
            .filter_map(|(index, pair)| {
                let index = index.parse::<u32>().ok()?;
                let task_id = pair
                    .get("1")?
                    .as_u64()
                    .and_then(|id| u32::try_from(id).ok())?;
                Some((index, task_id))
            })
            .collect();
        entries.sort_by_key(|(index, _)| *index);
        entries.into_iter().map(|(_, id)| id).collect()
    }
    pub fn blueprint_speedup_exp(&self, group: u32, item_id: u32) -> Option<u32> {
        let version = self.blueprints.as_ref()?.get(&group)?.blueprint_version?;
        let rows = self
            .gameset("technology_catchup_itemid")?
            .description
            .as_ref()?
            .as_array()?;
        let row = rows.get(version.checked_sub(1)? as usize)?.as_array()?;
        let configured_item = row.first()?.as_u64()?;
        let exp = row.get(1)?.as_u64()?;
        (u32::try_from(configured_item).ok()? == item_id)
            .then(|| u32::try_from(exp).ok())
            .flatten()
    }
    pub fn task_target(&self, task_id: u32) -> Option<u32> {
        self.task_templates
            .as_ref()?
            .get(&task_id)
            .map(|task| task.target_num)
    }
    pub fn blueprint_price(&self, group: u32) -> Option<u32> {
        self.blueprints.as_ref()?.get(&group)?.price
    }
    pub fn blueprint_pursue_cost(
        &self,
        group: u32,
        template_id: u32,
        previous_count: u32,
        count: u32,
    ) -> Option<u32> {
        let config = self.blueprints.as_ref()?.get(&group)?;
        if config.is_pursuing != Some(1) {
            return None;
        }
        let key = if self.ship_statistics(template_id)?.rarity.unwrap_or(0) >= 6 {
            "blueprint_pursue_discount_ur"
        } else {
            "blueprint_pursue_discount_ssr"
        };
        let price = config.price?;
        let schedule = self.gameset(key)?.description.as_ref()?.as_array()?;
        let mut total = 0u32;
        for offset in 0..count {
            let ordinal = previous_count.saturating_add(offset).saturating_add(1);
            let discount = schedule
                .iter()
                .filter_map(Value::as_array)
                .filter_map(|row| Some((row.first()?.as_u64()?, row.get(1)?.as_u64()?)))
                .filter(|(threshold, _)| *threshold <= u64::from(ordinal))
                .max_by_key(|(threshold, _)| *threshold)
                .and_then(|(_, discount)| u32::try_from(discount).ok())?;
            let cost = u64::from(price) * u64::from(100u32.saturating_sub(discount)) / 100;
            total = total.checked_add(u32::try_from(cost).ok()?)?;
        }
        Some(total)
    }
    pub fn meta_repair(&self, id: u32) -> Option<&MetaRepair> {
        self.meta_repairs.as_ref()?.get(&id)
    }
    pub fn meta_unlock_ship(&self, id: u32) -> Option<u32> {
        let row = self.meta_strengthens.as_ref()?.get(&id)?;
        if row.get("type")?.as_u64()? != 1 {
            return None;
        }
        u32::try_from(row.get("ship_id")?.as_u64()?)
            .ok()
            .filter(|id| *id > 0)
    }
    pub fn meta_breakout_row(&self, id: u32) -> Option<&Value> {
        self.meta_breakout_rows.as_ref()?.get(&id)
    }
    pub fn meta_skill_task(&self, skill_id: u32, level: u32) -> Option<&Value> {
        self.meta_skill_tasks.as_ref()?.values().find(|row| {
            row.get("skill_ID").and_then(Value::as_u64) == Some(u64::from(skill_id))
                && row.get("level").and_then(Value::as_u64) == Some(u64::from(level))
        })
    }
    pub fn meta_repair_is_next(&self, template_id: u32, done: &[u32], repair_id: u32) -> bool {
        let Some(config) = self
            .meta_strengthens
            .as_ref()
            .and_then(|rows| rows.get(&(template_id / 10)))
        else {
            return false;
        };
        [
            "repair_cannon",
            "repair_torpedo",
            "repair_air",
            "repair_reload",
        ]
        .iter()
        .filter_map(|key| config.get(*key))
        .any(|list| {
            ordered_u32_values(list)
                .into_iter()
                .find(|id| !done.contains(id))
                == Some(repair_id)
        })
    }
    pub fn blueprint_level_exp(&self, template_id: u32, level: u32) -> Option<u32> {
        let group = self.ship_template(template_id)?.group_type;
        let blueprint = self.blueprints.as_ref()?.get(&group)?;
        let id = if level < 30 {
            *blueprint.strengthen_effect.get(level as usize)?
        } else {
            *blueprint
                .fate_strengthen
                .get(level.saturating_sub(30) as usize)?
        };
        self.blueprint_strengthens.as_ref()?.get(&id)?.need_exp
    }
    pub fn blueprint_max_fate_level(&self, template_id: u32) -> Option<u32> {
        let group = self.ship_template(template_id)?.group_type;
        let blueprint = self.blueprints.as_ref()?.get(&group)?;
        let Some(&last_id) = blueprint.fate_strengthen.last() else {
            return Some(0);
        };
        self.blueprint_strengthens
            .as_ref()?
            .get(&last_id)?
            .lv
            .checked_sub(30)
    }
    pub fn max_ship_level(&self) -> Option<u32> {
        self.ship_levels.as_ref()?.keys().next_back().copied()
    }

    pub fn next_ship_max_level(&self, current: u32) -> Option<u32> {
        self.ship_levels
            .as_ref()?
            .values()
            .filter(|row| row.level_limit == Some(1) && row.id > current)
            .map(|row| row.id)
            .min()
    }

    pub fn ship_max_level_cost(&self, current: u32, rarity: u32) -> Option<Vec<[u32; 3]>> {
        let row = self.ship_levels.as_ref()?.get(&current)?;
        match rarity {
            2 => Some(row.need_item_rarity2.clone()),
            3 => Some(row.need_item_rarity3.clone()),
            4 => Some(row.need_item_rarity4.clone()),
            5 => Some(row.need_item_rarity5.clone()),
            6 => Some(row.need_item_rarity6.clone()),
            _ => None,
        }
    }
    pub fn ship_level_exp(&self, level: u32) -> Option<u32> {
        self.ship_levels.as_ref()?.get(&level)?.exp
    }
    pub fn gameset(&self, key: &str) -> Option<&GameSetEntry> {
        self.gamesets.get(key)
    }

    pub fn resource_limit(&self, level: u32, resource_type: u32) -> Option<u32> {
        let row = self.user_levels.get(&level)?;
        let field = match resource_type {
            1 => "max_gold",
            2 => "max_oil",
            _ => return None,
        };
        row.get(field)?
            .as_u64()
            .and_then(|value| u32::try_from(value).ok())
    }
    pub fn ship_statistics(&self, id: u32) -> Option<&ShipStatistics> {
        self.ships.get(&id)
    }
    pub fn ship(&self, id: u32) -> Option<&ShipStatistics> {
        self.ship_statistics(id)
    }
    pub fn item(&self, id: u32) -> Option<&ItemStatistics> {
        self.items.get(&id)
    }
    pub fn ship_exp_book_ids(&self) -> Vec<u32> {
        self.gameset("ship_exp_books")
            .and_then(|entry| entry.description.as_ref())
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_u64)
            .filter_map(|id| u32::try_from(id).ok())
            .collect()
    }
    pub fn dorm3d(&self, table: &str, id: u32) -> Option<&Value> {
        self.dorm3d.get(table)?.get(&id)
    }
    pub fn dorm3d_rows(&self, table: &str) -> Option<&BTreeMap<u32, Value>> {
        self.dorm3d.get(table)
    }
    pub(crate) fn world_table(&self, table: &str) -> Option<&BTreeMap<u32, Value>> {
        self.world_tables.get(table)
    }
    pub fn dorm3d_setting(&self, key: &str) -> Option<u32> {
        self.dorm3d_settings
            .get(key)?
            .get("key_value_int")?
            .as_u64()
            .and_then(|v| u32::try_from(v).ok())
    }

    pub fn world_task(&self, id: u32) -> Option<&Value> {
        self.world_tasks.get(&id)
    }

    pub fn world_config(&self, table: &str, id: u32) -> Option<&Value> {
        self.world_tables.get(table)?.get(&id)
    }

    pub(crate) fn backyard_config(&self, table: &str, id: u32) -> Option<&Value> {
        self.backyard_tables.get(table)?.get(&id)
    }

    pub(crate) fn gameset_number(&self, key: &str) -> Option<u32> {
        self.gamesets.get(key)?.key_value.try_into().ok()
    }

    pub fn world_configs(&self, table: &str) -> impl Iterator<Item = (u32, &Value)> {
        self.world_tables
            .get(table)
            .into_iter()
            .flat_map(|rows| rows.iter().map(|(id, row)| (*id, row)))
    }

    pub fn game_room(&self, id: u32) -> Option<&Value> {
        self.game_rooms.get(&id)
    }

    pub fn game_room_shop(&self, id: u32) -> Option<&Value> {
        self.game_room_shop.get(&id)
    }

    pub fn game_room_shop_rows(&self) -> &BTreeMap<u32, Value> {
        &self.game_room_shop
    }

    pub fn activity_map_event_list(&self) -> &BTreeMap<u32, Value> {
        &self.activity_map_event_list
    }

    pub fn game_room_shops(&self) -> impl Iterator<Item = (u32, &Value)> {
        self.game_room_shop.iter().map(|(id, value)| (*id, value))
    }

    pub fn activity_map_event_rows(&self) -> impl Iterator<Item = (u32, &Value)> {
        self.activity_map_event_list
            .iter()
            .map(|(id, value)| (*id, value))
    }

    pub fn child2_site_normal(&self, id: u32) -> Option<&Value> {
        self.child2_site_normal.get(&id)
    }

    pub fn permanent_activity(&self, id: u32) -> Option<&Value> {
        self.activity_task_permanent.get(&id)
    }

    pub fn activity_template(&self, id: u32) -> Option<&Value> {
        self.activity_templates.get(&id)
    }

    pub fn activity_rerun(&self, id: u32) -> Option<&Value> {
        self.activity_re.get(&id)
    }

    pub fn activity_reruns(&self) -> impl Iterator<Item = (u32, &Value)> {
        self.activity_re.iter().map(|(&id, row)| (id, row))
    }

    pub fn activity_rerun_timer(&self, id: u32) -> Option<&Value> {
        self.activity_re_timer.get(&id)
    }

    pub fn activity_rerun_timers(&self) -> impl Iterator<Item = (u32, &Value)> {
        self.activity_re_timer.iter().map(|(&id, row)| (id, row))
    }

    pub fn party_invitation(&self, id: u32) -> Option<&Value> {
        self.party_invitations.get(&id)
    }

    pub fn newserver_shop_goods(&self, id: u32) -> Option<&Value> {
        self.newserver_shop.get(&id)
    }

    pub fn atelier_item(&self, id: u32) -> Option<&Value> {
        self.atelier_items.get(&id)
    }

    pub fn atelier_recipe(&self, id: u32) -> Option<&Value> {
        self.atelier_recipes.get(&id)
    }

    pub fn atelier_circle(&self, id: u32) -> Option<&Value> {
        self.atelier_circles.get(&id)
    }

    pub fn city_rebuild_table(&self, name: &str) -> Option<&BTreeMap<u32, Value>> {
        self.city_rebuild_tables.get(name)
    }

    pub fn mini_game_hubs(&self) -> impl Iterator<Item = (&u32, &Value)> {
        self.mini_game_hubs.iter()
    }

    pub fn mini_game_hub(&self, id: u32) -> Option<&Value> {
        self.mini_game_hubs.get(&id)
    }

    pub fn mini_games(&self) -> impl Iterator<Item = &MiniGameConfig> {
        self.mini_games.values()
    }

    pub fn mini_game(&self, id: u32) -> Option<&MiniGameConfig> {
        self.mini_games.get(&id)
    }

    pub fn arena_shop(&self, id: u32) -> Option<&ArenaShopConfig> {
        self.arena_shops.get(&id)
    }
}

fn load_rows<T: for<'de> Deserialize<'de>>(
    dir: &Path,
    name: &str,
) -> io::Result<Option<BTreeMap<u32, T>>> {
    read_optional(dir.join(name))
}

trait CatalogId {
    fn set_id(&mut self, id: u32);
}

macro_rules! catalog_id {
    ($($type:ty),* $(,)?) => {
        $(impl CatalogId for $type { fn set_id(&mut self, id: u32) { self.id = id; } })*
    };
}

catalog_id!(
    MiniGameConfig,
    ArenaShopConfig,
    ShipBreakout,
    EquipSkinTemplate,
    ShipTemplate,
    ShipGroup,
    SkillTemplate,
    Strengthen,
    Transform,
    TransformTemplate,
    IntimacyTemplate,
    ShipLevel,
    ShipDataTrans,
    ShipBlueprint,
    BlueprintStrengthen,
    MetaRepair,
    TaskTemplate,
    CommanderTalentTemplate,
    CommanderAbilityTemplate,
    CommanderAbilityGroup
);

fn value_entries<'de, D>(deserializer: D) -> Result<Vec<Value>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Value::deserialize(deserializer)?;
    match value {
        Value::Array(values) => Ok(values),
        Value::Object(values) => {
            let mut entries: Vec<(u32, Value)> = values
                .into_iter()
                .map(|(key, value)| {
                    key.parse::<u32>()
                        .map(|index| (index, value))
                        .map_err(serde::de::Error::custom)
                })
                .collect::<Result<_, D::Error>>()?;
            entries.sort_by_key(|(index, _)| *index);
            Ok(entries.into_iter().map(|(_, value)| value).collect())
        }
        _ => Err(serde::de::Error::custom(
            "expected array or numeric-keyed object",
        )),
    }
}

fn transform_stages<'de, D>(deserializer: D) -> Result<Vec<Vec<(u32, u32)>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Value::deserialize(deserializer)?;
    let mut stages = value_entries_from(value).map_err(serde::de::Error::custom)?;
    stages
        .drain(..)
        .map(|stage| {
            let mut nodes = value_entries_from(stage).map_err(serde::de::Error::custom)?;
            nodes
                .drain(..)
                .map(|pair| {
                    let values = value_entries_from(pair).map_err(serde::de::Error::custom)?;
                    if values.len() != 2 {
                        return Err(serde::de::Error::custom(
                            "expected transform position and id",
                        ));
                    }
                    let position = values[0]
                        .as_u64()
                        .and_then(|v| u32::try_from(v).ok())
                        .ok_or_else(|| serde::de::Error::custom("invalid transform position"))?;
                    let id = values[1]
                        .as_u64()
                        .and_then(|v| u32::try_from(v).ok())
                        .ok_or_else(|| serde::de::Error::custom("invalid transform id"))?;
                    Ok((position, id))
                })
                .collect()
        })
        .collect()
}

pub(crate) fn value_entries_from(value: Value) -> Result<Vec<Value>, String> {
    match value {
        Value::Array(values) => Ok(values),
        Value::Object(values) => {
            let mut entries = values
                .into_iter()
                .map(|(key, value)| {
                    key.parse::<u32>()
                        .map(|index| (index, value))
                        .map_err(|error| error.to_string())
                })
                .collect::<Result<Vec<_>, _>>()?;
            entries.sort_by_key(|(index, _)| *index);
            Ok(entries.into_iter().map(|(_, value)| value).collect())
        }
        _ => Err("expected array or numeric-keyed object".to_owned()),
    }
}

fn assign_ids<T: CatalogId>(rows: &mut BTreeMap<u32, T>) {
    for (id, row) in rows {
        row.set_id(*id);
    }
}

fn assign_ids_optional<T: CatalogId>(rows: &mut Option<BTreeMap<u32, T>>) {
    if let Some(rows) = rows {
        assign_ids(rows);
    }
}

fn normalize_chapter_arrays(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for child in map.values_mut() {
                normalize_chapter_arrays(child);
            }
            if !map.is_empty() && (1..=map.len()).all(|index| map.contains_key(&index.to_string()))
            {
                let values = (1..=map.len())
                    .filter_map(|index| map.remove(&index.to_string()))
                    .collect();
                *value = Value::Array(values);
            }
        }
        Value::Array(values) => values.iter_mut().for_each(normalize_chapter_arrays),
        _ => {}
    }
}

pub(crate) fn read_optional<T: for<'de> Deserialize<'de>>(
    path: impl AsRef<Path>,
) -> io::Result<Option<T>> {
    match read_json(path) {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn numbered_entries<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    value_entries_from(Value::deserialize(deserializer)?)
        .map_err(serde::de::Error::custom)?
        .into_iter()
        .map(|value| serde_json::from_value(value).map_err(serde::de::Error::custom))
        .collect()
}

fn numbered_arrays<'de, D, const N: usize>(deserializer: D) -> Result<Vec<[u32; N]>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let values =
        value_entries_from(Value::deserialize(deserializer)?).map_err(serde::de::Error::custom)?;
    values
        .into_iter()
        .map(|value| {
            let entries = value_entries_from(value).map_err(serde::de::Error::custom)?;
            let numbers: Vec<u32> = entries
                .into_iter()
                .map(|entry| serde_json::from_value(entry).map_err(serde::de::Error::custom))
                .collect::<Result<_, D::Error>>()?;
            numbers
                .try_into()
                .map_err(|_| serde::de::Error::custom("incorrect array length"))
        })
        .collect()
}

pub(crate) fn numbered_values<'de, D>(deserializer: D) -> Result<Vec<u32>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Value::deserialize(deserializer)?;
    match value {
        Value::Array(values) => values
            .into_iter()
            .map(|value| {
                value
                    .as_u64()
                    .and_then(|number| u32::try_from(number).ok())
                    .ok_or_else(|| serde::de::Error::custom("expected u32 array value"))
            })
            .collect(),
        Value::Object(values) => {
            let mut entries: Vec<(u32, Value)> = values
                .into_iter()
                .map(|(key, value)| {
                    key.parse::<u32>()
                        .map(|index| (index, value))
                        .map_err(serde::de::Error::custom)
                })
                .collect::<Result<_, D::Error>>()?;
            entries.sort_by_key(|(index, _)| *index);
            entries
                .into_iter()
                .map(|(_, value)| {
                    value
                        .as_u64()
                        .and_then(|number| u32::try_from(number).ok())
                        .ok_or_else(|| serde::de::Error::custom("expected u32 array value"))
                })
                .collect()
        }
        _ => Err(serde::de::Error::custom(
            "expected array or numeric-keyed object",
        )),
    }
}

fn ordered_u32_values(value: &Value) -> Vec<u32> {
    match value {
        Value::Array(values) => values
            .iter()
            .filter_map(|value| value.as_u64().and_then(|number| u32::try_from(number).ok()))
            .collect(),
        Value::Object(values) => {
            let mut entries: Vec<_> = values
                .iter()
                .filter_map(|(key, value)| {
                    Some((
                        key.parse::<u32>().ok()?,
                        u32::try_from(value.as_u64()?).ok()?,
                    ))
                })
                .collect();
            entries.sort_by_key(|(index, _)| *index);
            entries.into_iter().map(|(_, value)| value).collect()
        }
        _ => Vec::new(),
    }
}

fn read_json<T: for<'de> Deserialize<'de>>(path: impl AsRef<Path>) -> io::Result<T> {
    let path = path.as_ref();
    let metadata = fs::metadata(path)?;
    if metadata.len() > 64 * 1024 * 1024 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "gamedata file exceeds 64 MiB",
        ));
    }
    let bytes = fs::read(path)?;
    serde_json::from_slice(&bytes).map_err(|error| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("{}: {error}", path.display()),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    struct TempDir(std::path::PathBuf);
    impl TempDir {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "shokaku-gamedata-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            TempDir(path)
        }
        fn write(&self, name: &str, contents: &str) {
            fs::write(self.0.join(name), contents).unwrap();
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn fixture() -> TempDir {
        let dir = TempDir::new();
        dir.write(
            "gameset.json",
            r#"{"rename":{"key_value":86400,"description":""},"test_ship_config_1":{"key_value":10},"test_ship_config_2":{"key_value":0},"test_ship_config_3":{"key_value":0}}"#,
        );
        dir.write(
            "commander_data_create_material.json",
            r#"{"1":{"id":1,"use_item":20011,"number_1":1}}"#,
        );
        dir.write(
            "commander_data_template.json",
            r#"{"10011":{"id":10011,"rarity":5,"skill_id":10011}}"#,
        );
        dir.write(
            "ship_data_statistics.json",
            r#"{"10":{"name":"Ship","nationality":107,"type":2,"rarity":5,"star":3,"skin_id":20}}"#,
        );
        dir.write("ship_skin_template.json", r#"{"21":{"name":"Skin","ship_group":10,"skin_type":0,"no_showing":0,"show_time":"","time":"","isHX":0},"20":{"name":"Base","ship_group":10,"skin_type":-1}}"#);
        dir.write("item_data_statistics.json", r#"{"30":{"name":"Item"}}"#);
        dir.write("ship_data_template.json", r#"{"10":{"group_type":10,"star":3,"star_max":5,"max_level":100,"strengthen_id":100,"buff_list_display":[11,12],"energy":150}}"#);
        dir.write(
            "ship_data_group.json",
            r#"{"1":{"group_type":10,"handbook_type":2,"hide":0}}"#,
        );
        dir.write("skill_data_template.json", r#"{"11":{"max_level":10}}"#);
        dir.write(
            "ship_data_strengthen.json",
            r#"{"100":{"durability":[1,2],"level_exp":[2,3]}}"#,
        );
        dir.write(
            "intimacy_template.json",
            r#"{"7":{"upper_bound":20000,"lower_bound":15000}}"#,
        );
        dir.write(
            "ship_transform.json",
            r#"{"10":{"ship_id":10,"transform_list":[101]}}"#,
        );
        dir.write(
            "transform_data_template.json",
            r#"{"101":{"level":1,"ship_id":10}}"#,
        );
        dir.write(
            "ship_level.json",
            r#"{"1":{"level":1,"exp":100},"125":{"level":125,"exp":0}}"#,
        );
        dir.write(
            "ship_data_trans.json",
            r#"{"10":{"transform_list":{"1":{"1":{"1":2,"2":101}},"2":{"1":{"1":3,"2":102}}}}}"#,
        );
        dir.write("transform_data_template.json", r#"{"101":{"level":1,"max_level":2,"effect":{"1":{"a":1},"2":{"a":2}},"edit_trans":{},"ship_id":{},"skin_id":0},"102":{"level":1,"max_level":1,"effect":{"1":{"a":3}},"edit_trans":{"1":101},"ship_id":{"1":20},"skin_id":20}}"#);
        dir.write(
            "ship_data_blueprint.json",
            r#"{"10":{"strengthen_effect":{"1":200},"fate_strengthen":{"1":201}}}"#,
        );
        dir.write(
            "ship_strengthen_blueprint.json",
            r#"{"200":{"lv":30},"201":{"lv":35}}"#,
        );
        dir.write("ship_meta_breakout.json", r#"{"1":10}"#);
        dir
    }
    #[test]
    fn loads_numbered_and_array_lists() {
        let shop: ArenaShopConfig = serde_json::from_str(r#"{"commodity_list_1":{"10":{"1":10,"2":20},"2":[3,4]},"commodity_list_2":[[5,6]],"refresh_price":{"2":8,"1":7}}"#).unwrap();
        assert_eq!(shop.commodity_list_1, vec![[3, 4], [10, 20]]);
        assert_eq!(shop.commodity_list_2, vec![[5, 6]]);
        assert_eq!(shop.refresh_price, vec![7, 8]);
        let level: ShipLevel = serde_json::from_str(
            r#"{"need_item_rarity2":{"1":{"1":2,"2":3,"3":4}},"need_item_rarity3":[[5,6,7]]}"#,
        )
        .unwrap();
        assert_eq!(level.need_item_rarity2, vec![[2, 3, 4]]);
        assert_eq!(level.need_item_rarity3, vec![[5, 6, 7]]);
        assert!(
            serde_json::from_str::<ShipLevel>(r#"{"need_item_rarity2":{"1":{"1":2}}}"#).is_err()
        );
    }
    #[test]
    fn loads_real_gamedata_when_configured() {
        match std::env::var_os("SHOKAKU_TEST_GAMEDATA") {
            Some(path) => {
                GameData::load(path).unwrap();
            }
            None => eprintln!("SHOKAKU_TEST_GAMEDATA is not set; real gamedata test skipped"),
        }
    }
    #[test]
    fn loads_game_room_shop_configuration() {
        let dir = fixture();
        dir.write(
            "gameroom_shop_template.json",
            r#"{"1":{"price":7500,"goods_purchase_limit":1,"goods":{"1":201221},"drop_type":7}}"#,
        );
        let data = GameData::load(&dir.0).unwrap();
        let goods = data.game_room_shop(1).unwrap();
        assert_eq!(goods["price"], 7500);
        assert_eq!(goods["goods"]["1"], 201221);
        assert!(data.game_room_shop(2).is_none());
    }
    #[test]
    fn loads_minigame_hub_configuration() {
        let dir = fixture();
        dir.write(
            "mini_game_hub.json",
            r#"{"3":{"reborn_times":2,"reward_need":7,"reward_display":{"1":2,"2":42,"3":1}}}"#,
        );
        let data = GameData::load(&dir.0).unwrap();
        let hub = data.mini_game_hub(3).unwrap();
        assert_eq!(hub["reborn_times"], 2);
        assert_eq!(hub["reward_need"], 7);
        assert_eq!(hub["reward_display"]["2"], 42);
        assert!(data.mini_game_hub(4).is_none());
    }
    #[test]
    fn loads_rows_and_lookups() {
        let dir = fixture();
        let data = GameData::load(&dir.0).unwrap();
        assert_eq!(data.gameset("rename").unwrap().key_value, 86400);
        assert_eq!(data.commander_material(1).unwrap().use_item, 20011);
        assert_eq!(data.commander_templates().next().unwrap().rarity, 5);
        assert_eq!(data.ship_statistics(10).unwrap().nationality, 107);
        assert_eq!(data.ship_statistics(10).unwrap().skin_id, Some(20));
        assert_eq!(
            data.ship_template(10).unwrap().buff_list_display,
            vec![11, 12]
        );
        assert_eq!(data.ship_group(10).unwrap().handbook_type, Some(2));
        assert_eq!(data.templates_of_group(10).len(), 1);
        assert_eq!(data.skill(11).unwrap().max_level, 10);
        assert_eq!(data.strengthen(100).unwrap().durability, vec![1, 2]);
        assert_eq!(data.transform(10).unwrap().transform_list, vec![101]);
        assert_eq!(data.transform_template(101).unwrap().level, Some(1));
        assert_eq!(
            data.ship_trans(10).unwrap().transform_list,
            vec![vec![(2, 101)], vec![(3, 102)]]
        );
        assert_eq!(data.transform_node(101).unwrap().effect.len(), 2);
        assert!(data.transform_node(101).unwrap().edit_trans.is_empty());
        assert_eq!(data.transform_node(102).unwrap().edit_trans, vec![101]);
        assert_eq!(
            data.transform_node(102).unwrap().ship_id.as_ref().unwrap()["1"],
            20
        );
        assert!(data.is_meta(10));
        assert!(data.is_blueprint(10));
        assert!(data.is_test_ship(10));
        assert_eq!(data.blueprint_max_level(10), Some(30));
        assert_eq!(data.blueprint_max_fate_level(10), Some(5));
        assert_eq!(data.intimacy(7).unwrap().upper_bound, 20000);
        assert_eq!(data.max_ship_level(), Some(125));
        assert_eq!(
            data.skins().iter().map(|row| row.id).collect::<Vec<_>>(),
            vec![20, 21]
        );
        assert_eq!(
            data.ship_groups()
                .iter()
                .map(|row| row.id)
                .collect::<Vec<_>>(),
            vec![1]
        );
        assert_eq!(data.skin(21).unwrap().ship_group, 10);
        assert_eq!(data.item(30).unwrap().name, "Item");
        assert!(data.item(99).is_none());
    }
    #[test]
    fn missing_optional_tables_keep_legacy_loading_and_return_none() {
        let dir = fixture();
        for name in [
            "ship_data_template.json",
            "ship_data_group.json",
            "skill_data_template.json",
            "ship_data_strengthen.json",
            "ship_transform.json",
            "transform_data_template.json",
            "intimacy_template.json",
            "ship_level.json",
            "ship_data_trans.json",
            "ship_data_blueprint.json",
            "ship_strengthen_blueprint.json",
            "ship_meta_breakout.json",
        ] {
            fs::remove_file(dir.0.join(name)).unwrap();
        }
        let data = GameData::load(&dir.0).unwrap();
        assert!(data.ship_template(10).is_none());
        assert!(data.ship_group(10).is_none());
        assert!(data.skill(11).is_none());
        assert!(data.strengthen(100).is_none());
        assert!(data.transform(10).is_none());
        assert!(data.ship_trans(10).is_none());
        assert!(data.transform_node(101).is_none());
        assert!(!data.is_meta(10));
        assert!(!data.is_blueprint(10));
        assert!(data.is_test_ship(10));
        assert_eq!(data.blueprint_max_level(10), None);
        assert_eq!(data.blueprint_max_fate_level(10), None);
        assert!(data.intimacy(7).is_none());
        assert_eq!(data.max_ship_level(), None);
        assert!(data.ship_groups().is_empty());
    }
    #[test]
    fn missing_required_file_is_error() {
        let dir = TempDir::new();
        assert_eq!(
            GameData::load(&dir.0).unwrap_err().kind(),
            ErrorKind::NotFound
        );
    }
    #[test]
    fn invalid_json_is_error() {
        let dir = fixture();
        dir.write("item_data_statistics.json", "{");
        assert_eq!(
            GameData::load(&dir.0).unwrap_err().kind(),
            ErrorKind::InvalidData
        );
    }
    #[test]
    fn oversized_file_is_error() {
        let dir = fixture();
        let file = fs::File::create(dir.0.join("item_data_statistics.json")).unwrap();
        file.set_len(64 * 1024 * 1024 + 1).unwrap();
        assert_eq!(
            GameData::load(&dir.0).unwrap_err().kind(),
            ErrorKind::InvalidData
        );
    }
    #[test]
    #[ignore]
    fn gamedata_real_catalog_audit() {
        let path = std::env::var("SHOKAKU_TEST_GAMEDATA").unwrap();
        let data = GameData::load(path).unwrap();
        let missing: Vec<u32> = data
            .templates
            .keys()
            .filter(|id| !data.ships.contains_key(id))
            .copied()
            .collect();
        eprintln!(
            "statistics={} templates={} groups={} skills={} strengthens={} transforms={} transform_templates={} intimacy={} ship_levels={} max_ship_level={:?} skins={}",
            data.ships.len(),
            data.templates.len(),
            data.groups.as_ref().map_or(0, BTreeMap::len),
            data.skills.as_ref().map_or(0, BTreeMap::len),
            data.strengthens.as_ref().map_or(0, BTreeMap::len),
            data.transforms.as_ref().map_or(0, BTreeMap::len),
            data.transform_templates.as_ref().map_or(0, BTreeMap::len),
            data.intimacies.as_ref().map_or(0, BTreeMap::len),
            data.ship_levels.as_ref().map_or(0, BTreeMap::len),
            data.max_ship_level(),
            data.skins.len()
        );
        eprintln!("templates_missing_statistics={missing:?}");
        let mut distribution = BTreeMap::new();
        for skin in data.skins.values() {
            *distribution.entry(skin.skin_type).or_insert(0usize) += 1;
        }
        eprintln!("skin_type_distribution={distribution:?}");
        let groups: BTreeMap<u32, usize> =
            data.templates
                .values()
                .fold(BTreeMap::new(), |mut map, template| {
                    *map.entry(template.group_type).or_default() += 1;
                    map
                });
        let mut enumerated = BTreeMap::new();
        for group in data.ship_groups() {
            let group_type = group.group_type.unwrap();
            let ids: Vec<u32> = data
                .templates_of_group(group_type)
                .into_iter()
                .map(|template| template.id)
                .collect();
            enumerated.insert(group_type, ids);
        }
        assert_eq!(groups.len(), enumerated.len());
        assert_eq!(
            groups,
            enumerated
                .iter()
                .map(|(group_type, ids)| (*group_type, ids.len()))
                .collect()
        );
        eprintln!(
            "template_groups={} enumerated={}",
            groups.len(),
            enumerated.len()
        );
        let trans_groups = data.ship_trans.as_ref().map_or(0, BTreeMap::len);
        let test_ships = data
            .templates
            .keys()
            .filter(|id| data.is_test_ship(**id))
            .count();
        let blueprints = groups
            .keys()
            .filter(|group| data.is_blueprint(**group))
            .count();
        let meta_ships = data
            .templates
            .keys()
            .filter(|id| data.is_meta(**id))
            .count();
        let nodes = data.transform_templates.as_ref().unwrap();
        let nodes_with_ship_id = nodes
            .values()
            .filter(|node| {
                node.ship_id.as_ref().is_some_and(|id| {
                    !id.is_null()
                        && id != &Value::Array(vec![])
                        && id != &Value::Object(Default::default())
                })
            })
            .count();
        let nodes_with_edit_trans = nodes
            .values()
            .filter(|node| !node.edit_trans.is_empty())
            .count();
        let zero_max_level = nodes
            .values()
            .filter(|node| node.max_level == Some(0))
            .count();
        let effect_mismatch = nodes
            .values()
            .filter(|node| {
                node.max_level
                    .is_some_and(|level| node.effect.len() != level as usize)
            })
            .count();
        eprintln!(
            "retrofit_groups={trans_groups} test_ships={test_ships} blueprints={blueprints} meta_ships={meta_ships} nodes_with_ship_id={nodes_with_ship_id} nodes_with_edit_trans={nodes_with_edit_trans} zero_max_level={zero_max_level} effect_len_mismatch={effect_mismatch}"
        );
        let laffey = data.ship_trans(10117).unwrap();
        let laffey_ids: Vec<u32> = laffey
            .transform_list
            .iter()
            .flatten()
            .map(|(_, id)| *id)
            .collect();
        assert_eq!(
            laffey_ids,
            vec![
                1901, 1902, 1903, 1904, 1905, 1906, 1907, 1908, 1909, 1910, 1911, 1912
            ]
        );
        assert_eq!(data.ship_template(101174).unwrap().group_type, 10117);
        let laffey_nodes: Vec<(u32, Option<u32>, usize)> = laffey_ids
            .iter()
            .map(|id| {
                let node = data.transform_node(*id).unwrap();
                (*id, node.max_level, node.effect.len())
            })
            .collect();
        assert_eq!(
            laffey_nodes
                .iter()
                .map(|(_, level, _)| *level)
                .collect::<Vec<_>>(),
            vec![
                Some(1),
                Some(1),
                Some(1),
                Some(1),
                Some(2),
                Some(2),
                Some(2),
                Some(2),
                Some(2),
                Some(3),
                Some(1),
                Some(1)
            ]
        );
        assert!(
            laffey_ids
                .iter()
                .all(|id| data.transform_node(*id).unwrap().edit_trans.is_empty())
        );
        assert!(data.ship_trans(40146).is_none());
        assert!(data.is_blueprint(49905));
        assert_eq!(data.blueprint_max_level(900302), Some(30));
        assert_eq!(data.blueprint_max_fate_level(900302), Some(5));
        assert_eq!(
            data.blueprint_max_level(900302).unwrap()
                + data.blueprint_max_fate_level(900302).unwrap(),
            35
        );
    }
}
