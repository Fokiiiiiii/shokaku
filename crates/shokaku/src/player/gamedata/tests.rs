use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{fs, io::ErrorKind, path::Path};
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
#[test]
fn expedition_rows_match_value_loader() {
    let dir = TempDir::new();
    dir.write(
        "expedition_data_template.json",
        r#"{"1":{"id":5,"exp":12,"type":94,"award_display":{"1":{"1":2,"2":42,"3":1}}},"2":{"exp":"12","type":null,"award_display":null},"3":[]}"#,
    );
    assert_expeditions_match(&Catalog::new(&dir.0));

    if let Some(root) = std::env::var_os("SHOKAKU_TEST_GAMEDATA") {
        assert_expeditions_match(&Catalog::new(Path::new(&root)));
    }
}

fn assert_expeditions_match(source: &Catalog<'_>) {
    let raw = source.values("expedition_data_template").unwrap();
    let typed = source.expeditions().unwrap();
    assert!(!raw.is_empty());
    assert_eq!(typed.len(), raw.len());
    for (id, row) in raw {
        let expedition = &typed[&id];
        assert_eq!(
            expedition.id,
            row.get("id").and_then(Value::as_u64),
            "row {id}"
        );
        assert_eq!(
            expedition.exp,
            row.get("exp").and_then(Value::as_u64),
            "row {id}"
        );
        assert_eq!(
            expedition.kind,
            row.get("type").and_then(Value::as_u64),
            "row {id}"
        );
        assert_eq!(
            expedition.award_display.as_ref(),
            row.get("award_display"),
            "row {id}"
        );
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
    assert!(serde_json::from_str::<ShipLevel>(r#"{"need_item_rarity2":{"1":{"1":2}}}"#).is_err());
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
    assert_eq!(goods["goods"][0], 201221);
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
    assert_eq!(hub["reward_display"][1], 42);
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
        data.transform_node(102).unwrap().ship_id.as_ref().unwrap()[0],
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
        data.blueprint_max_level(900302).unwrap() + data.blueprint_max_fate_level(900302).unwrap(),
        35
    );
}

#[test]
fn lazy_tables_all_parse_with_real_gamedata() {
    let Some(root) = std::env::var_os("SHOKAKU_TEST_GAMEDATA") else {
        eprintln!("SHOKAKU_TEST_GAMEDATA is not set; lazy table check skipped");
        return;
    };
    let root = std::path::PathBuf::from(root);
    let source = Catalog::new(&root);
    for name in load::WORLD_TABLES.iter().chain(load::BACKYARD_TABLES) {
        source
            .values(name)
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert!(
            source.path(name).is_file(),
            "required table {name} is missing"
        );
    }
    for name in load::OPTIONAL_WORLD_TABLES {
        if source.path(name).is_file() {
            source
                .values(name)
                .unwrap_or_else(|error| panic!("{name}: {error}"));
        }
    }
    let lazy = LazyTables::new(root, load::WORLD_TABLES, load::OPTIONAL_WORLD_TABLES);
    assert!(
        lazy.get("world_chapter_template")
            .is_some_and(|rows| !rows.is_empty())
    );
    assert!(lazy.get("no_such_table").is_none());
}
