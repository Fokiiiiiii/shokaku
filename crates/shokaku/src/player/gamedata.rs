use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

mod catalog;
mod lazy;
mod load;
mod models;

pub(crate) use catalog::{Catalog, list_entries, list_entry, numbered_values, value_entries_from};
pub(crate) use lazy::LazyTables;
pub(crate) use models::Expedition;
pub use models::{
    ArenaShopConfig, BlueprintStrengthen, CommanderAbilityGroup, CommanderAbilityTemplate,
    CommanderCreateMaterial, CommanderSkillTemplate, CommanderTalentTemplate, CommanderTemplate,
    EquipSkinTemplate, GameSetEntry, IntimacyTemplate, ItemStatistics, MetaRepair, MiniGameConfig,
    ShipBlueprint, ShipBreakout, ShipDataTrans, ShipGroup, ShipLevel, ShipStatistics, ShipTemplate,
    SkillTemplate, SkinTemplate, Strengthen, TaskTemplate, Transform, TransformTemplate,
};
use models::{CommanderDataRow, CommissionConfig};

#[derive(Clone, Debug)]
#[cfg_attr(test, derive(Default))]
pub struct GameData {
    pub(crate) emoji_templates: BTreeMap<u32, Value>,
    pub(crate) charge_products: BTreeMap<u32, Value>,
    pub(crate) equipment_compositions: BTreeMap<u32, Value>,
    pub(crate) equipment_templates: BTreeMap<u32, Value>,
    breakouts: Option<BTreeMap<u32, ShipBreakout>>,
    equip_skin_templates: Option<BTreeMap<u32, EquipSkinTemplate>>,
    commander_materials: BTreeMap<u32, CommanderCreateMaterial>,
    commander_templates: BTreeMap<u32, CommanderDataRow>,
    commander_abilities: BTreeMap<u32, CommanderAbilityTemplate>,
    commander_ability_groups: BTreeMap<u32, CommanderAbilityGroup>,
    commander_skills: BTreeMap<u32, CommanderSkillTemplate>,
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
    max_intimacy: Option<u32>,
    ship_levels: Option<BTreeMap<u32, ShipLevel>>,
    ship_trans: Option<BTreeMap<u32, ShipDataTrans>>,
    blueprints: Option<BTreeMap<u32, ShipBlueprint>>,
    blueprint_strengthens: Option<BTreeMap<u32, BlueprintStrengthen>>,
    meta_repairs: Option<BTreeMap<u32, MetaRepair>>,
    meta_strengthens: BTreeMap<u32, Value>,
    meta_breakout: Option<BTreeMap<u32, u32>>,
    meta_breakout_rows: Option<BTreeMap<u32, Value>>,
    meta_skill_tasks: Option<BTreeMap<u32, Value>>,
    gamesets: BTreeMap<String, GameSetEntry>,
    user_levels: BTreeMap<u32, Value>,
    pub(crate) story_templates: BTreeMap<u32, Value>,
    pub(crate) player_resources: BTreeMap<u32, Value>,
    ships: BTreeMap<u32, ShipStatistics>,
    skins: BTreeMap<u32, SkinTemplate>,
    items: BTreeMap<u32, ItemStatistics>,
    expeditions: BTreeMap<u32, Expedition>,
    pub(crate) tasks: BTreeMap<u32, Value>,
    pub(crate) handbook_pages: BTreeMap<u32, Value>,
    pub(crate) weekly_tasks: BTreeMap<u32, Value>,
    dorm3d: BTreeMap<String, BTreeMap<u32, Value>>,
    dorm3d_settings: BTreeMap<String, Value>,
    world_tasks: BTreeMap<u32, Value>,
    world_tables: LazyTables,
    backyard_tables: LazyTables,
    mini_games: BTreeMap<u32, MiniGameConfig>,
    arena_shops: BTreeMap<u32, ArenaShopConfig>,
    mini_game_hubs: BTreeMap<u32, Value>,
    pub(crate) child2_site_normal: BTreeMap<u32, Value>,
    pub(crate) child2_site_display: BTreeMap<u32, Value>,
    pub(crate) child2_site_event_group: BTreeMap<u32, Value>,
    pub(crate) child2_site_character: BTreeMap<u32, Value>,
    pub(crate) child2_shop: BTreeMap<u32, Value>,
    pub(crate) child2_resource: BTreeMap<u32, Value>,
    pub(crate) child2_benefit: BTreeMap<u32, Value>,
    pub(crate) child2_benefit_list: BTreeMap<u32, Value>,
    pub(crate) child2_round: BTreeMap<u32, Value>,
    pub(crate) child2_data: BTreeMap<u32, Value>,
    pub(crate) child2_node: BTreeMap<u32, Value>,
    pub(crate) child2_condition: BTreeMap<u32, Value>,
    pub(crate) child2_target: BTreeMap<u32, Value>,
    pub(crate) child2_ending: BTreeMap<u32, Value>,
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
    pub(crate) instagram: crate::social::instagram_posts::PostConfig,
    pub(crate) love_letter_texts: BTreeMap<u32, String>,
    pub(crate) legacy_love_letters: BTreeMap<u32, crate::mail::love_letter_repair::LegacyLetter>,
    pub(crate) love_letter_rewards: BTreeMap<u32, serde_json::Value>,
    pub(crate) love_letter_content: BTreeMap<u32, crate::mail::love_letter_unlock::Letter>,
    pub(crate) love_letter_characters: BTreeMap<u32, crate::mail::love_letter_data::Character>,
    pub(crate) collection_templates: BTreeMap<u32, Value>,
    pub(crate) chapter_auto_statistics: BTreeMap<u32, Value>,
    pub(crate) chapter_templates: BTreeMap<u32, Value>,
    pub(crate) world_auto_statistics: BTreeMap<u32, Value>,
    #[allow(dead_code)]
    pub(crate) island: crate::island::config::IslandConfig,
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
    pub(crate) fn shop_template(&self, id: u32) -> Option<&Value> {
        self.shops.get(&id)
    }

    pub(crate) fn starter_furniture(&self) -> impl Iterator<Item = u32> + '_ {
        self.backyard_tables
            .get("furniture_init_data_template")
            .into_iter()
            .flat_map(|rows| rows.keys().copied())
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
        self.commander_templates.values().map(|row| &row.template)
    }
    pub fn commander_talent_template(&self, id: u32) -> Option<&CommanderTalentTemplate> {
        self.commander_templates.get(&id).map(|row| &row.talent)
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
    pub fn commander_skill(&self, id: u32) -> Option<&CommanderSkillTemplate> {
        self.commander_skills.get(&id)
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
        self.max_intimacy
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
    pub(crate) fn blueprint_strengthen_item(&self, group: u32) -> Option<u32> {
        self.blueprints.as_ref()?.get(&group)?.strengthen_item
    }

    pub(crate) fn virtual_drop_pool(&self, id: u32) -> Vec<crate::proto::Dropinfo> {
        self.world_config("item_virtual_data_statistics", id)
            .and_then(|row| row.get("display_icon"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|row| {
                let number = |index| u32::try_from(row.get(index)?.as_u64()?).ok();
                Some(crate::proto::Dropinfo {
                    r#type: number(0usize)?,
                    id: number(1)?,
                    number: number(2).unwrap_or(1),
                })
            })
            .collect()
    }
    pub fn blueprint_task_ids(&self, group: u32) -> Vec<u32> {
        self.blueprints
            .as_ref()
            .and_then(|rows| rows.get(&group)?.unlock_task.as_ref())
            .and_then(|tasks| list_entries(tasks).ok())
            .into_iter()
            .flatten()
            .filter_map(|pair| u32::try_from(list_entry(pair, 0)?.as_u64()?).ok())
            .collect()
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
        TaskTemplate::deserialize(self.tasks.get(&task_id)?)
            .ok()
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
            let cost = u64::from(price) * u64::from(discount.min(100)) / 100;
            total = total.checked_add(u32::try_from(cost).ok()?)?;
        }
        Some(total)
    }
    pub fn meta_repair(&self, id: u32) -> Option<&MetaRepair> {
        self.meta_repairs.as_ref()?.get(&id)
    }
    pub fn meta_unlock_ship(&self, id: u32) -> Option<u32> {
        let row = self.meta_strengthens.get(&id)?;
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
    pub(crate) fn meta_repair_ids(&self, template_id: u32) -> Vec<u32> {
        let Some(config) = self.meta_strengthens.get(&(template_id / 10)) else {
            return Vec::new();
        };
        [
            "repair_cannon",
            "repair_torpedo",
            "repair_air",
            "repair_reload",
        ]
        .iter()
        .filter_map(|name| value_entries_from(config.get(*name)?.clone()).ok())
        .flatten()
        .filter_map(|id| u32::try_from(id.as_u64()?).ok())
        .collect()
    }
    pub fn meta_repair_is_next(&self, template_id: u32, done: &[u32], repair_id: u32) -> bool {
        let Some(config) = self.meta_strengthens.get(&(template_id / 10)) else {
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
    pub(crate) fn blueprint_durability(&self, group: u32, level: u32) -> u64 {
        self.blueprints
            .as_ref()
            .and_then(|blueprints| blueprints.get(&group))
            .into_iter()
            .flat_map(|blueprint| blueprint.strengthen_effect.iter().take(level as usize))
            .filter_map(|id| self.blueprint_strengthens.as_ref()?.get(id))
            .map(|row| durability_bonus(&row.effect_attr))
            .sum()
    }

    pub(crate) fn meta_durability(&self, group: u32, repairs: &[u32]) -> u64 {
        let Some(config) = self.meta_strengthens.get(&group) else {
            return 0;
        };
        let Some(total) = config["repair_total_exp"]
            .as_u64()
            .filter(|total| *total > 0)
        else {
            return 0;
        };
        let exp: u64 = repairs
            .iter()
            .filter_map(|&id| self.meta_repair(id))
            .map(|repair| u64::from(repair.repair_exp))
            .sum();
        list_entries(&config["repair_effect"])
            .unwrap_or_default()
            .into_iter()
            .filter_map(|entry| {
                let threshold = list_entry(entry, 0)?.as_u64()?;
                let id = u32::try_from(list_entry(entry, 1)?.as_u64()?).ok()?;
                (exp * 100 >= total * threshold)
                    .then(|| self.world_config("ship_meta_repair_effect", id))
                    .flatten()
            })
            .map(|row| durability_bonus(&row["effect_attr"]))
            .sum()
    }

    pub fn blueprint_level_exp(&self, template_id: u32, level: u32) -> Option<u32> {
        self.blueprint_level_config(template_id, level)?.need_exp
    }

    pub(crate) fn blueprint_level_config(
        &self,
        template_id: u32,
        level: u32,
    ) -> Option<&BlueprintStrengthen> {
        let group = self.ship_template(template_id)?.group_type;
        let blueprint = self.blueprints.as_ref()?.get(&group)?;
        let id = if level < 30 {
            *blueprint.strengthen_effect.get(level as usize)?
        } else {
            *blueprint
                .fate_strengthen
                .get(level.saturating_sub(30) as usize)?
        };
        self.blueprint_strengthens.as_ref()?.get(&id)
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

    pub fn gameset(&self, key: &str) -> Option<&GameSetEntry> {
        self.gamesets.get(key)
    }

    pub(crate) fn user_level_exp(&self, level: u32) -> Option<u64> {
        self.user_levels.get(&level.checked_add(1)?)?;
        let row = self.user_levels.get(&level)?;
        row["exp_interval"]
            .as_u64()
            .or_else(|| row["exp"].as_u64())
            .filter(|&exp| exp > 0)
    }

    pub(crate) fn commission_slots(&self, level: u32) -> Option<u32> {
        u32::try_from(
            self.user_levels
                .get(&level)?
                .get("max_collection")?
                .as_u64()?,
        )
        .ok()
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
    pub(crate) fn items(&self) -> impl Iterator<Item = &ItemStatistics> {
        self.items.values()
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
    pub(crate) fn expedition(&self, id: u32) -> Option<&Expedition> {
        self.expeditions.get(&id)
    }

    pub(crate) fn world_table(&self, table: &str) -> Option<&BTreeMap<u32, Value>> {
        match table {
            "chapter_template" => Some(&self.chapter_templates),
            "tutorial_handbook_task" => Some(&self.handbook_pages),
            "world_auto_statistics" => Some(&self.world_auto_statistics),
            "world_task_data" => Some(&self.world_tasks),
            "activity_template" => Some(&self.activity_templates),
            "activity_partyinvitation_template" => Some(&self.party_invitations),
            "activity_ryza_recipe" => Some(&self.atelier_recipes),
            "activity_ryza_item" => Some(&self.atelier_items),
            "activity_ryza_recipe_circle" => Some(&self.atelier_circles),
            "activity_ninja_buff" => self.city_rebuild_tables.get(table),
            "newserver_shop_template" => Some(&self.newserver_shop),
            "ship_strengthen_meta" => Some(&self.meta_strengthens),
            _ => self.world_tables.get(table),
        }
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
        self.world_table(table)?.get(&id)
    }

    pub(crate) fn backyard_config(&self, table: &str, id: u32) -> Option<&Value> {
        let rows = match table {
            "furniture_shop_template" => &self.furniture_shop,
            _ => self.backyard_tables.get(table)?,
        };
        rows.get(&id)
    }

    pub(crate) fn gameset_number(&self, key: &str) -> Option<u32> {
        self.gamesets.get(key)?.key_value.try_into().ok()
    }

    pub fn world_configs(&self, table: &str) -> impl Iterator<Item = (u32, &Value)> {
        self.world_table(table)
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

fn durability_bonus(value: &Value) -> u64 {
    list_entries(value)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|entry| {
            (list_entry(entry, 0)?.as_str()? == "durability")
                .then(|| list_entry(entry, 1)?.as_u64())
                .flatten()
        })
        .sum()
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

#[cfg(test)]
mod tests;
