use super::{
    ArenaShopConfig, BlueprintStrengthen, Catalog, CommissionConfig, EquipSkinTemplate, GameData,
    GameSetEntry, IntimacyTemplate, ItemStatistics, MetaRepair, MiniGameConfig, ShipBlueprint,
    ShipBreakout, ShipDataTrans, ShipGroup, ShipLevel, ShipStatistics, ShipTemplate, SkillTemplate,
    SkinTemplate, Strengthen, TaskTemplate, Transform, TransformTemplate,
    catalog::{assign_ids, assign_ids_optional, read_json},
};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    io::{self, ErrorKind},
    path::Path,
};

impl GameData {
    pub fn load(dir: impl AsRef<Path>) -> io::Result<GameData> {
        let source = Catalog::new(dir.as_ref());
        let mut opening = load_shops_and_activities(&source)?;
        let mut inventory = load_inventory(&source)?;
        let areas = load_area_tables(&source)?;
        inventory.assign_ids();
        assign_ids(&mut opening.arena_shops);
        let ships = load_ship_tables(&source)?;
        assign_ids(&mut opening.mini_games);
        finish_loading(&source, opening, inventory, areas, ships)
    }
}

struct OpeningTables {
    gamesets: BTreeMap<String, GameSetEntry>,
    game_rooms: BTreeMap<u32, Value>,
    game_room_shop: BTreeMap<u32, Value>,
    activity_map_event_list: BTreeMap<u32, Value>,
    shops: BTreeMap<u32, Value>,
    shopping_street: BTreeMap<u32, Value>,
    medal_goods: BTreeMap<u32, Value>,
    medal_templates: BTreeMap<u32, Value>,
    mini_games: BTreeMap<u32, MiniGameConfig>,
    arena_shops: BTreeMap<u32, ArenaShopConfig>,
    city_rebuild_tables: BTreeMap<String, BTreeMap<u32, Value>>,
    mini_game_hubs: BTreeMap<u32, Value>,
    activity_task_permanent: BTreeMap<u32, Value>,
    activity_templates: BTreeMap<u32, Value>,
    activity_re: BTreeMap<u32, Value>,
    activity_re_timer: BTreeMap<u32, Value>,
    party_invitations: BTreeMap<u32, Value>,
}

fn load_shops_and_activities(source: &Catalog<'_>) -> io::Result<OpeningTables> {
    let gamesets = source.map("gameset")?;
    let game_rooms = source.values("game_room_template")?;
    let game_room_shop = source.values("gameroom_shop_template")?;
    let activity_map_event_list = source.values("activity_map_event_list")?;
    let shops = source.values("shop_template")?;
    let shopping_street = source.values("navalacademy_shoppingstreet_template")?;
    let medal_goods = source.values("honormedal_goods_list")?;
    let medal_templates = source.values("medal_template")?;
    let mini_games = source.rows("mini_game")?;
    let arena_shops = source.rows("arena_data_shop")?;
    let mut city_rebuild_tables = BTreeMap::new();
    for name in [
        "activity_ninja_building",
        "activity_ninja_city",
        "activity_ninja_buff",
        "activity_ninja_enemy",
        "extraenemy_series_template",
        "extraenemy_template",
    ] {
        city_rebuild_tables.insert(name.to_string(), source.values(name)?);
    }
    let mini_game_hubs = source.values("mini_game_hub")?;
    let activity_task_permanent = source.values("activity_task_permanent")?;
    let activity_templates = source.values("activity_template")?;
    let activity_re = source.values("activity_re")?;
    let activity_re_timer = source.values("activity_re_timer")?;
    let party_invitations = source.values("activity_partyinvitation_template")?;
    Ok(OpeningTables {
        gamesets,
        game_rooms,
        game_room_shop,
        activity_map_event_list,
        shops,
        shopping_street,
        medal_goods,
        medal_templates,
        mini_games,
        arena_shops,
        city_rebuild_tables,
        mini_game_hubs,
        activity_task_permanent,
        activity_templates,
        activity_re,
        activity_re_timer,
        party_invitations,
    })
}

struct InventoryTables {
    ships: BTreeMap<u32, ShipStatistics>,
    skins: BTreeMap<u32, SkinTemplate>,
    items: BTreeMap<u32, ItemStatistics>,
}

fn load_inventory(source: &Catalog<'_>) -> io::Result<InventoryTables> {
    let ships: BTreeMap<u32, ShipStatistics> = source.required_rows("ship_data_statistics")?;
    let skins: BTreeMap<u32, SkinTemplate> = source.required_rows("ship_skin_template")?;
    let items: BTreeMap<u32, ItemStatistics> = source.required_rows("item_data_statistics")?;
    Ok(InventoryTables {
        ships,
        skins,
        items,
    })
}

impl InventoryTables {
    fn assign_ids(&mut self) {
        for (id, row) in &mut self.ships {
            row.id = *id;
        }
        for (id, row) in &mut self.skins {
            row.id = *id;
        }
        for (id, row) in &mut self.items {
            row.id = *id;
        }
    }
}

struct AreaTables {
    dorm3d: BTreeMap<String, BTreeMap<u32, Value>>,
    dorm3d_settings: BTreeMap<String, Value>,
    world_tasks: BTreeMap<u32, Value>,
    world_tables: BTreeMap<String, BTreeMap<u32, Value>>,
    backyard_tables: BTreeMap<String, BTreeMap<u32, Value>>,
}

fn load_area_tables(source: &Catalog<'_>) -> io::Result<AreaTables> {
    let dorm3d = load_dorm3d_tables(source)?;
    let dorm3d_settings = source.named_rows("dorm3d_set")?;
    let world_tasks = source.values("world_task_data")?;
    let world_tables = load_world_tables(source)?;
    let backyard_tables = load_backyard_tables(source)?;
    Ok(AreaTables {
        dorm3d,
        dorm3d_settings,
        world_tasks,
        world_tables,
        backyard_tables,
    })
}

type NamedTables = BTreeMap<String, BTreeMap<u32, Value>>;

fn load_dorm3d_tables(source: &Catalog<'_>) -> io::Result<NamedTables> {
    let mut dorm3d = BTreeMap::new();
    for name in [
        "ins_unlock",
        "ins_chat_group",
        "ins_chat_language",
        "ins_telephone_group",
        "ins_template",
        "ins_player_template",
        "collection_template",
        "dialogue_group",
        "rooms",
        "dorm_template",
        "favor",
        "favor_trigger",
        "gift",
        "furniture_template",
        "furniture_slot_template",
        "resource",
    ] {
        let filename = format!("dorm3d_{name}");
        if let Some(rows) = source.optional_values(&filename)? {
            dorm3d.insert(name.to_owned(), rows);
        }
    }
    if !source.native
        && let Some(rows) = source.optional_values("dorm3d_task_data_template")?
    {
        dorm3d.insert("task_data_template".to_owned(), rows);
    }
    Ok(dorm3d)
}

fn load_world_tables(source: &Catalog<'_>) -> io::Result<NamedTables> {
    let mut world_tables = BTreeMap::new();
    for &name in WORLD_TABLES {
        let rows = source.values(name)?;
        world_tables.insert(name.to_owned(), rows);
    }
    for &name in OPTIONAL_WORLD_TABLES {
        if source.path(name).is_file() {
            world_tables.insert(name.to_owned(), source.values(name)?);
        }
    }
    Ok(world_tables)
}

const WORLD_TABLES: &[&str] = &[
    "technology_data_template",
    "fleet_tech_ship_template",
    "task_meta_data_template",
    "arena_data_rank",
    "skill_need_exp",
    "benefit_buff_template",
    "world_item_data_template",
    "world_goods_data",
    "world_newshop_data",
    "world_port_data",
    "world_joint_boss_template",
    "activity_event_avatarframe",
    "ship_meta_repair_effect",
    "world_target_data",
    "expedition_daily_template",
    "guild_technology_template",
    "item_virtual_data_statistics",
    "equip_data_statistics",
    "equip_data_by_quality",
    "world_chapter_colormask",
    "world_chapter_random",
    "world_chapter_template",
    "expedition_constellation_challenge_template",
    "expedition_challenge_template",
    "activity_event_challenge",
    "constellation_challenge_month",
    "world_chapter_template_reset",
    "world_joint_boss_template",
    "world_expedition_data",
    "box_data_template",
    "world_event_data",
    "world_effect_data",
    "world_event_complete",
    "spweapon_data_statistics",
    "spweapon_upgrade",
    "spweapon_type",
    "equip_upgrade_data",
    "soundstory_template",
    "storeup_data_template",
    "oilfield_template",
    "tradingport_template",
    "class_upgrade_template",
    "activity_shop_template",
    "activity_event_shop_discount",
    "month_shop_template",
    "quota_shop_template",
    "mail_storeroom",
    "battlepass_task_group",
    "survey_data_template",
    "activity_event_worldboss",
    "activity_event_pt",
    "expedition_data_by_map",
    "re_map_template",
    "activity_vote",
    "blackfriday_shop_template",
    "ship_data_create_material",
    "ship_data_create_exchange",
    "ship_data_by_type",
    "ship_data_by_star",
    "return_sign_template",
    "return_pt_template",
    "return_task_template",
];

const OPTIONAL_WORLD_TABLES: &[&str] = &[
    "battlepass_event_pt",
    "battlepass_event_award",
    "black_friday_battlepass_event_pt",
    "black_friday_battlepass_event_award",
    "child_event_special",
    "child_plan",
    "child_data",
    "child_item",
    "child_site_option",
    "activity_7_day_sign",
    "activity_event_sign",
    "activity_event_chequer",
    "activity_coloring_template",
    "coloring_awards",
    "drop_packs",
    "expedition_auto_statistics",
    "activity_series_enemy_auto",
    "activity_series_enemy",
    "activity_task_permanent",
    "strategy_data_template",
    "box_data_template",
    "player_assists",
    "map_event_list",
    "map_event_template",
    "skill_benefit_template",
    "technology_catchup_template",
    "activity_event_blueprint_catchup",
];

fn load_backyard_tables(source: &Catalog<'_>) -> io::Result<NamedTables> {
    let mut backyard_tables = BTreeMap::new();
    for name in [
        "furniture_data_template",
        "dorm_data_template",
        "furniture_init_data_template",
    ] {
        let rows = source.values(name)?;
        backyard_tables.insert(name.to_owned(), rows);
    }
    Ok(backyard_tables)
}

struct ShipTables {
    templates: BTreeMap<u32, ShipTemplate>,
    breakouts: Option<BTreeMap<u32, ShipBreakout>>,
    equip_skin_templates: Option<BTreeMap<u32, EquipSkinTemplate>>,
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
    meta_strengthens: BTreeMap<u32, Value>,
    tasks: BTreeMap<u32, Value>,
    meta_breakout: Option<BTreeMap<u32, u32>>,
    meta_breakout_rows: Option<BTreeMap<u32, Value>>,
    meta_skill_tasks: Option<BTreeMap<u32, Value>>,
    max_intimacy: Option<u32>,
}

fn load_ship_tables(source: &Catalog<'_>) -> io::Result<ShipTables> {
    let mut templates = source.rows("ship_data_template")?;
    let mut breakouts = source.optional_rows("ship_data_breakout")?;
    let mut equip_skin_templates = source.optional_rows("equip_skin_template")?;
    let mut groups = source.optional_rows("ship_data_group")?;
    let mut skills = source.optional_rows("skill_data_template")?;
    let mut strengthens = source.optional_rows("ship_data_strengthen")?;
    let mut transforms = source.optional_rows("ship_transform")?;
    let mut transform_templates = source.optional_rows("transform_data_template")?;
    let mut intimacies = source.optional_rows::<IntimacyTemplate>("intimacy_template")?;
    let mut ship_levels = source.optional_rows("ship_level")?;
    let mut ship_trans = source.optional_rows("ship_data_trans")?;
    let mut blueprints = source.optional_rows("ship_data_blueprint")?;
    let mut blueprint_strengthens = source.optional_rows("ship_strengthen_blueprint")?;
    let mut meta_repairs = source.optional_rows("ship_meta_repair")?;
    let meta_strengthens = source.values("ship_strengthen_meta")?;
    let tasks = source.validated_values::<TaskTemplate>("task_data_template")?;
    let (meta_breakout, meta_breakout_rows) = load_meta_breakout(source)?;
    let meta_skill_tasks = source.optional_values("ship_meta_skilltask")?;
    assign_ids(&mut templates);
    assign_ids_optional(&mut breakouts);
    assign_ids_optional(&mut equip_skin_templates);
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
    let max_intimacy = intimacies
        .as_ref()
        .and_then(|rows| rows.values().map(|row| row.upper_bound).max());
    Ok(ShipTables {
        templates,
        breakouts,
        equip_skin_templates,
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
        tasks,
        meta_breakout,
        meta_breakout_rows,
        meta_skill_tasks,
        max_intimacy,
    })
}

type MetaBreakoutTables = (Option<BTreeMap<u32, u32>>, Option<BTreeMap<u32, Value>>);

fn load_meta_breakout(source: &Catalog<'_>) -> io::Result<MetaBreakoutTables> {
    Ok(if source.native {
        let rows = source.values("ship_meta_breakout")?;
        let ids = rows
            .keys()
            .copied()
            .enumerate()
            .map(|(index, id)| (index as u32 + 1, id))
            .collect();
        (Some(ids), Some(rows))
    } else {
        (
            source.optional(read_json(source.path("ship_meta_breakout")))?,
            source.optional_values("ship_meta_breakout_rows")?,
        )
    })
}

fn finish_loading(
    source: &Catalog<'_>,
    opening: OpeningTables,
    inventory: InventoryTables,
    areas: AreaTables,
    ships: ShipTables,
) -> io::Result<GameData> {
    let cartoons = source.optional_values("cartoon")?;
    Ok(GameData {
        charge_products: load_charge_products(source)?,
        equipment_compositions: source.values("compose_data_template")?,
        equipment_templates: source.values("equip_data_template")?,
        breakouts: ships.breakouts,
        equip_skin_templates: ships.equip_skin_templates,
        commander_materials: source.rows("commander_data_create_material")?,
        commander_templates: source.commander_templates()?,
        commander_abilities: source.rows("commander_ability_template")?,
        commander_ability_groups: source.rows("commander_ability_group")?,
        commander_skills: source.rows("commander_skill_template")?,
        cartoons,
        gallery_config: source.values("gallery_config")?,
        music_collect_config: source.values("music_collect_config")?,
        furniture_shop: source.values("furniture_shop_template")?,
        templates: ships.templates,
        groups: ships.groups,
        skills: ships.skills,
        strengthens: ships.strengthens,
        transforms: ships.transforms,
        transform_templates: ships.transform_templates,
        max_intimacy: ships.max_intimacy,
        intimacies: ships.intimacies,
        ship_levels: ships.ship_levels,
        ship_trans: ships.ship_trans,
        blueprints: ships.blueprints,
        blueprint_strengthens: ships.blueprint_strengthens,
        meta_repairs: ships.meta_repairs,
        meta_strengthens: ships.meta_strengthens,
        meta_breakout: ships.meta_breakout,
        meta_breakout_rows: ships.meta_breakout_rows,
        meta_skill_tasks: ships.meta_skill_tasks,
        emoji_templates: source.values("emoji_template")?,
        gamesets: opening.gamesets,
        user_levels: source.values("user_level")?,
        player_resources: source.values("player_resource")?,
        story_templates: source.values("story_template")?,
        ships: inventory.ships,
        skins: inventory.skins,
        items: inventory.items,
        expeditions: source.expeditions()?,
        tasks: ships.tasks,
        handbook_pages: source.values("tutorial_handbook_task")?,
        weekly_tasks: source.values("weekly_task_template")?,
        dorm3d: areas.dorm3d,
        dorm3d_settings: areas.dorm3d_settings,
        world_tasks: areas.world_tasks,
        world_tables: areas.world_tables,
        backyard_tables: areas.backyard_tables,
        mini_games: opening.mini_games,
        arena_shops: opening.arena_shops,
        mini_game_hubs: opening.mini_game_hubs,
        child2_site_normal: source.values("child2_site_normal")?,
        child2_site_display: source.values("child2_site_display")?,
        child2_site_event_group: source.values("child2_site_event_group")?,
        child2_site_character: source.values("child2_site_character")?,
        child2_shop: source.values("child2_shop")?,
        child2_resource: source.values("child2_resource")?,
        child2_benefit: source.values("child2_benefit")?,
        child2_benefit_list: source.values("child2_benefit_list")?,
        child2_round: source.values("child2_round")?,
        child2_data: source.values("child2_data")?,
        child2_node: source.values("child2_node")?,
        child2_condition: source.values("child2_condition")?,
        child2_target: source.values("child2_target")?,
        child2_ending: source.values("child2_ending")?,
        game_rooms: opening.game_rooms,
        game_room_shop: opening.game_room_shop,
        activity_map_event_list: opening.activity_map_event_list,
        activity_task_permanent: opening.activity_task_permanent,
        activity_re: opening.activity_re,
        activity_re_timer: opening.activity_re_timer,
        island: crate::island::config::IslandConfig::from_catalog(
            source,
            &opening.activity_templates,
        )?,
        activity_templates: opening.activity_templates,
        party_invitations: opening.party_invitations,
        shops: opening.shops,
        newserver_shop: source.values("newserver_shop_template")?,
        atelier_items: source.values("activity_ryza_item")?,
        atelier_recipes: source.values("activity_ryza_recipe")?,
        atelier_circles: source.values("activity_ryza_recipe_circle")?,
        city_rebuild_tables: opening.city_rebuild_tables,
        shopping_street: opening.shopping_street,
        medal_goods: opening.medal_goods,
        medal_templates: opening.medal_templates,
        instagram: crate::social::instagram_posts::PostConfig::load(source)?,
        love_letter_texts: load_love_letter_texts(source)?,
        legacy_love_letters: load_legacy_love_letters(source)?,
        love_letter_rewards: source.values("lover_reward")?,
        love_letter_content: source.rows("lover_letter_content")?,
        love_letter_characters: source.rows("lover_character_template")?,
        collection_templates: source.validated_values::<CommissionConfig>("collection_template")?,
        chapter_auto_statistics: source.values("chapter_auto_statistics")?,
        chapter_templates: load_chapter_templates(source)?,
        world_auto_statistics: source.values("world_auto_statistics")?,
    })
}

fn load_charge_products(source: &Catalog<'_>) -> io::Result<BTreeMap<u32, Value>> {
    if source.path("pay_data_display").is_file() {
        source.values("pay_data_display")
    } else {
        Ok(BTreeMap::new())
    }
}

fn load_love_letter_texts(source: &Catalog<'_>) -> io::Result<BTreeMap<u32, String>> {
    match read_json(source.root.join("love_letters.json")) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(BTreeMap::new()),
        result => result,
    }
}

fn load_legacy_love_letters(
    source: &Catalog<'_>,
) -> io::Result<BTreeMap<u32, crate::mail::love_letter_repair::LegacyLetter>> {
    match source.required_rows("loveletter_2018_2021") {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(BTreeMap::new()),
        result => result,
    }
}

fn load_chapter_templates(source: &Catalog<'_>) -> io::Result<BTreeMap<u32, Value>> {
    Ok(source
        .values("chapter_template")?
        .into_iter()
        .map(|(id, mut row)| {
            normalize_chapter_grids(&mut row);
            (id, row)
        })
        .collect())
}

fn normalize_chapter_grids(row: &mut Value) {
    if let Some(grids) = row.get_mut("grids").and_then(Value::as_array_mut) {
        for grid in grids {
            if let Value::Object(fields) = grid
                && fields.len() == 3
                && fields.contains_key("1")
                && fields.contains_key("2")
                && fields.contains_key("4")
            {
                *grid = Value::Array(vec![
                    fields.remove("1").unwrap(),
                    fields.remove("2").unwrap(),
                    Value::Null,
                    fields.remove("4").unwrap(),
                ]);
            }
        }
    }
}
