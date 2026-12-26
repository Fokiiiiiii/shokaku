use crate::player::gamedata::GameData;
use prost::Message;
use serde::{Deserialize, Serialize};
use shokaku_core::proto::{
    EquipskinInfo, Idtimeinfo, Sc12001, Sc12010, Sc12201, Shipinfo, Shipskill, StrengthInfo,
    TransformInfo,
};
use std::collections::BTreeSet;

const LIMIT: usize = 65530;

/// Affection of a ship that has just joined.
pub(crate) const NEW_SHIP_INTIMACY: u32 = 5_000;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GrantConfig {
    pub ships: ShipSelection,
    pub level: Maximum,
    pub intimacy: Maximum,
    pub oath: bool,
    pub skills: Skills,
    pub retrofit: Retrofit,
    pub strength: Retrofit,
    pub skins: SkinSelection,
    pub dock: Dock,
    pub id_offset: u32,
    pub create_time: u32,
}
impl Default for GrantConfig {
    fn default() -> Self {
        Self {
            ships: ShipSelection::default(),
            level: Maximum::MAX,
            intimacy: Maximum::MAX,
            oath: true,
            skills: Skills::Max,
            retrofit: Retrofit::Max,
            strength: Retrofit::Max,
            skins: SkinSelection::default(),
            dock: Dock::default(),
            id_offset: 0,
            create_time: 1,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Maximum {
    Max(MaxWord),
    Value(u32),
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaxWord {
    Max,
}
impl Maximum {
    const MAX: Self = Self::Max(MaxWord::Max);
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Skills {
    Max,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Retrofit {
    None,
    Max,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShipMode {
    AllGroups,
    Groups,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ShipSelection {
    pub mode: ShipMode,
    pub groups: Vec<u32>,
    pub exclude_groups: Vec<u32>,
    pub include_names: Vec<String>,
    pub exclude_names: Vec<String>,
}
impl Default for ShipSelection {
    fn default() -> Self {
        Self {
            mode: ShipMode::AllGroups,
            groups: vec![],
            exclude_groups: vec![],
            include_names: vec![],
            exclude_names: vec![],
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkinMode {
    All,
    None,
    Ids,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SkinSelection {
    pub mode: SkinMode,
    pub ids: Vec<u32>,
    pub exclude_ids: Vec<u32>,
    pub include_types: Vec<i32>,
    pub exclude_names: Vec<String>,
    pub include_names: Vec<String>,
}
impl Default for SkinSelection {
    fn default() -> Self {
        Self {
            mode: SkinMode::All,
            ids: vec![],
            exclude_ids: vec![],
            include_types: vec![],
            exclude_names: vec![],
            include_names: vec![],
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Dock {
    pub capacity: Option<u32>,
    pub initial_frame_ships: usize,
    pub batch_ships: usize,
}
impl Default for Dock {
    fn default() -> Self {
        Self {
            capacity: None,
            initial_frame_ships: 101,
            batch_ships: 150,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Excluded {
    pub kind: String,
    pub id: u32,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GrantError {
    Group(u32, String),
    Template(u32, String),
    Skill(u32, String),
    Skin(u32, String),
    Config(String),
    Frame(String),
}
#[derive(Clone, Debug)]
pub struct GrantPlan {
    pub ships: Vec<Shipinfo>,
    pub skins: Vec<(u32, u32)>,
    pub dock_capacity: u32,
    pub excluded: Vec<Excluded>,
    pub meta_count: usize,
    initial_frame_ships: usize,
    batch_ships: usize,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrantFrames {
    pub first: Vec<u8>,
    pub rest: Vec<Vec<u8>>,
    pub skins: Vec<Vec<u8>>,
}

pub fn build(data: &GameData, config: &GrantConfig) -> Result<GrantPlan, GrantError> {
    build_selected(data, config, None, false)
}

pub fn build_one(
    data: &GameData,
    config: &GrantConfig,
    template_id: u32,
) -> Result<GrantPlan, GrantError> {
    build_selected(data, config, Some(template_id), false)
}

pub(crate) fn build_one_or_all(
    data: &GameData,
    config: &GrantConfig,
    template_id: Option<u32>,
) -> Result<GrantPlan, GrantError> {
    build_selected(data, config, template_id, false)
}

pub(crate) fn build_base(
    data: &GameData,
    config: &GrantConfig,
    template_id: Option<u32>,
) -> Result<GrantPlan, GrantError> {
    build_selected(data, config, template_id, true)
}

fn build_selected(
    data: &GameData,
    config: &GrantConfig,
    template_id: Option<u32>,
    base: bool,
) -> Result<GrantPlan, GrantError> {
    if config.dock.batch_ships == 0 {
        return Err(GrantError::Config("batch_ships must be positive".into()));
    }
    let max_level = data
        .max_ship_level()
        .ok_or_else(|| GrantError::Config("missing ship level table".into()))?;
    let level = match config.level {
        Maximum::Max(_) => max_level,
        Maximum::Value(v) if v > 0 && v <= max_level => v,
        _ => return Err(GrantError::Config("invalid level".into())),
    };
    let max_intimacy = data
        .max_intimacy()
        .ok_or_else(|| GrantError::Config("missing intimacy table".into()))?;
    let intimacy = match config.intimacy {
        Maximum::Max(_) => max_intimacy,
        Maximum::Value(v) if v <= max_intimacy => v,
        _ => return Err(GrantError::Config("invalid intimacy".into())),
    };
    let mut groups: BTreeSet<u32> = match config.ships.mode {
        ShipMode::AllGroups => data
            .ship_groups()
            .iter()
            .filter_map(|g| g.group_type)
            .collect(),
        ShipMode::Groups => config.ships.groups.iter().copied().collect(),
    };
    for g in data
        .ship_groups()
        .into_iter()
        .filter(|_| !config.ships.include_names.is_empty())
    {
        if let Some(id) = g.group_type
            && data.templates_of_group(id).iter().any(|t| {
                data.ship_statistics(t.id)
                    .is_some_and(|s| config.ships.include_names.contains(&s.name))
            })
        {
            groups.insert(id);
        }
    }
    let mut ships = Vec::new();
    let mut excluded = Vec::new();
    let mut ids = BTreeSet::new();
    let mut meta_count = 0;
    for group in groups {
        if config.ships.exclude_groups.contains(&group) {
            continue;
        }
        if data.ship_group(group).is_none() {
            return Err(GrantError::Group(group, "group missing".into()));
        }
        let template = data
            .templates_of_group(group)
            .into_iter()
            .filter(|t| template_id.is_none_or(|id| t.id == id))
            .max_by_key(|t| {
                if base {
                    (0, u32::MAX - t.id)
                } else {
                    (t.star.unwrap_or(0), t.id)
                }
            })
            .ok_or_else(|| GrantError::Group(group, "template missing".into()))?;
        let stat = data.ship_statistics(template.id).ok_or_else(|| {
            GrantError::Template(template.id, format!("statistics missing for group {group}"))
        })?;
        if config.ships.exclude_names.contains(&stat.name) {
            continue;
        }
        let id = group
            .checked_add(config.id_offset)
            .filter(|v| *v != 0)
            .ok_or_else(|| GrantError::Group(group, "invalid instance ID".into()))?;
        if !ids.insert(id) {
            return Err(GrantError::Group(group, "duplicate instance ID".into()));
        }
        let is_meta = data.is_meta(template.id);
        let is_blueprint = data.is_blueprint(group);
        meta_count += usize::from(is_meta);
        let mut template_id = template.id;
        let mut transforms = Vec::new();
        if matches!(config.retrofit, Retrofit::Max)
            && !is_meta
            && !is_blueprint
            && !data.is_test_ship(template.id)
            && let Some(trans) = data.ship_trans(group)
        {
            transforms = collect_transforms(
                data,
                group,
                &trans.transform_list,
                &mut template_id,
                &mut excluded,
            )?;
        }
        let mut strengths = Vec::new();
        if matches!(config.strength, Retrofit::Max) && !is_meta {
            strengths = max_strength(data, template, group)?;
        }
        let template = data.ship_template(template_id).unwrap();
        let mut skills = Vec::new();
        for &skill in &template.buff_list_display {
            let lv = data
                .skill(skill)
                .map(|s| s.max_level)
                .filter(|v| *v > 0)
                .ok_or_else(|| {
                    GrantError::Skill(skill, format!("missing maximum for group {group}"))
                })?;
            skills.push(Shipskill {
                skill_id: skill,
                skill_lv: lv,
                skill_exp: 0,
            });
        }
        ships.push(Shipinfo {
            id,
            template_id,
            level,
            exp: 0,
            equip_info_list: vec![
                EquipskinInfo::default();
                super::equipment_build_quick::MAX_SHIP_EQUIP_POSITIONS as usize
            ],
            energy: template
                .energy
                .ok_or_else(|| GrantError::Template(template.id, "energy missing".into()))?,
            state: 0,
            is_locked: 0,
            transform_list: transforms,
            skill_id_list: skills,
            intimacy,
            proficiency: 0,
            strength_list: strengths,
            create_time: config.create_time,
            skin_id: 0,
            propose: u32::from(config.oath),
            name: None,
            change_name_timestamp: None,
            max_level: level,
            common_flag: None,
            activity_npc: 0,
            meta_repair_list: vec![],
            spweapon: None,
            skin_shadow_list: vec![],
            char_random_flag: vec![],
        });
    }
    for id in &config.skins.ids {
        if data.skin(*id).is_none() {
            return Err(GrantError::Skin(*id, "skin missing".into()));
        }
    }
    let mut skins = Vec::new();
    for skin in data.skins() {
        let named = config.skins.include_names.contains(&skin.name);
        let selected = match config.skins.mode {
            SkinMode::All => true,
            SkinMode::None => false,
            SkinMode::Ids => config.skins.ids.contains(&skin.id),
        } || named;
        if !selected {
            continue;
        }
        let flag_is_one =
            |v: &Option<serde_json::Value>| v.as_ref().is_some_and(|x| x == "1" || x == 1);
        let has_show_time_restriction = skin.show_time.as_ref().is_some_and(|x| {
            x == "stop"
                || x.as_array().is_some_and(|values| !values.is_empty())
                || x.as_object().is_some_and(|values| !values.is_empty())
        });
        let reason = if data.ship_group(skin.ship_group).is_none() {
            Some("missing group")
        } else if named {
            None
        } else if config.skins.exclude_ids.contains(&skin.id)
            || config.skins.exclude_names.contains(&skin.name)
        {
            Some("configured exclusion")
        } else if flag_is_one(&skin.no_showing) {
            Some("no_showing")
        } else if flag_is_one(&skin.is_hx) {
            Some("regional restriction")
        } else if has_show_time_restriction {
            Some("show_time restriction")
        } else if skin.skin_type == Some(-1) {
            Some("skin type DEFAULT")
        } else if skin.skin_type == Some(2) {
            Some("skin type REMAKE")
        } else if skin.skin_type == Some(3) {
            Some("skin type OLD")
        } else if skin.skin_type == Some(6) {
            Some("skin type TB")
        } else if !matches!(skin.skin_type, Some(0 | 1 | 4 | 5)) {
            Some("unknown skin type")
        } else if !config.skins.include_types.is_empty()
            && !config
                .skins
                .include_types
                .contains(&skin.skin_type.unwrap())
        {
            Some("type filter")
        } else {
            None
        };
        if let Some(reason) = reason {
            excluded.push(Excluded {
                kind: "skin".into(),
                id: skin.id,
                reason: reason.into(),
            });
        } else {
            skins.push((skin.id, 0));
        }
    }
    let count =
        u32::try_from(ships.len()).map_err(|_| GrantError::Config("too many ships".into()))?;
    let dock_capacity = config.dock.capacity.unwrap_or(count.max(4000));
    if dock_capacity < count {
        return Err(GrantError::Config("dock capacity too small".into()));
    }
    Ok(GrantPlan {
        ships,
        skins,
        dock_capacity,
        excluded,
        meta_count,
        initial_frame_ships: config.dock.initial_frame_ships,
        batch_ships: config.dock.batch_ships,
    })
}
impl GrantPlan {
    pub fn ship_frames(&self) -> Result<GrantFrames, GrantError> {
        self.ship_frames_for(&self.ships)
    }

    pub fn ship_frames_for(&self, ships: &[Shipinfo]) -> Result<GrantFrames, GrantError> {
        let mut n = self.initial_frame_ships.min(ships.len());
        let first = loop {
            let msg = Sc12001 {
                shiplist: ships[..n].to_vec(),
            };
            if msg.encoded_len() <= LIMIT {
                break msg.encode_to_vec();
            }
            if n == 0 {
                return Err(GrantError::Frame("initial frame too large".into()));
            }
            n -= 1;
        };
        let mut rest = Vec::new();
        while n < ships.len() {
            let mut end = (n + self.batch_ships).min(ships.len());
            let bytes = loop {
                let msg = Sc12010 {
                    ship_list: ships[n..end].to_vec(),
                };
                if msg.encoded_len() <= LIMIT {
                    break msg.encode_to_vec();
                }
                end -= 1;
                if end == n {
                    return Err(GrantError::Frame(format!(
                        "ship {} exceeds frame limit",
                        ships[n].id
                    )));
                }
            };
            rest.push(bytes);
            n = end;
        }
        let mut skins = Vec::new();
        let mut entries = Vec::new();
        for &(id, time) in &self.skins {
            entries.push(Idtimeinfo { id, time });
            let msg = Sc12201 {
                skin_list: entries.clone(),
                forbidden_skin_list: vec![],
                forbidden_skin_type: vec![],
                forbidden_list: vec![],
            };
            if msg.encoded_len() > LIMIT {
                entries.pop();
                if entries.is_empty() {
                    return Err(GrantError::Frame("skin exceeds frame limit".into()));
                }
                skins.push(
                    Sc12201 {
                        skin_list: std::mem::take(&mut entries),
                        forbidden_skin_list: vec![],
                        forbidden_skin_type: vec![],
                        forbidden_list: vec![],
                    }
                    .encode_to_vec(),
                );
                entries.push(Idtimeinfo { id, time });
            }
        }
        skins.push(
            Sc12201 {
                skin_list: entries,
                forbidden_skin_list: vec![],
                forbidden_skin_type: vec![],
                forbidden_list: vec![],
            }
            .encode_to_vec(),
        );
        Ok(GrantFrames { first, rest, skins })
    }
}

/// Every retrofit node at its top level. Moves `template_id` to the
/// retrofitted ship.
/// The retrofit of a ship once every node is done, and its template then.
/// Nodes that exclude each other are left out.
pub(crate) fn max_transforms(
    data: &GameData,
    group: u32,
    nodes: &[Vec<(u32, u32)>],
    mut template_id: u32,
) -> Option<(Vec<TransformInfo>, u32)> {
    let transforms =
        collect_transforms(data, group, nodes, &mut template_id, &mut Vec::new()).ok()?;
    Some((transforms, template_id))
}

fn collect_transforms(
    data: &GameData,
    group: u32,
    nodes: &[Vec<(u32, u32)>],
    template_id: &mut u32,
    excluded: &mut Vec<Excluded>,
) -> Result<Vec<TransformInfo>, GrantError> {
    let mut transforms = Vec::new();
    for (_, node_id) in nodes.iter().flatten() {
        let node = data
            .transform_node(*node_id)
            .ok_or_else(|| GrantError::Group(group, format!("missing retrofit node {node_id}")))?;
        let max = node
            .max_level
            .filter(|n| *n > 0)
            .ok_or_else(|| GrantError::Group(group, format!("invalid retrofit level {node_id}")))?;
        if !node.edit_trans.is_empty() {
            excluded.push(Excluded {
                kind: "retrofit".into(),
                id: *node_id,
                reason: "mutually exclusive retrofit choice".into(),
            });
            continue;
        }
        let level = if node.effect.is_empty() {
            max
        } else {
            max.min(node.effect.len() as u32)
        };
        transforms.push(TransformInfo {
            id: *node_id,
            level,
        });
        if level == max
            && let Some(value) = &node.ship_id
        {
            let pairs: Vec<&serde_json::Value> = match value {
                serde_json::Value::Object(v) => v.values().collect(),
                serde_json::Value::Array(v) => v.iter().collect(),
                _ => vec![],
            };
            for pair in pairs {
                let get = |n: usize| -> Option<u32> {
                    let value = match pair {
                        serde_json::Value::Object(v) => v.get(&(n + 1).to_string()),
                        serde_json::Value::Array(v) => v.get(n),
                        _ => None,
                    }?;
                    u32::try_from(value.as_u64()?).ok()
                };
                if get(0) == Some(*template_id) {
                    let target = get(1).ok_or_else(|| {
                        GrantError::Group(group, "invalid retrofit target".into())
                    })?;
                    if data.ship_template(target).is_none()
                        || data.ship_statistics(target).is_none()
                    {
                        return Err(GrantError::Group(
                            group,
                            format!("missing retrofit target {target}"),
                        ));
                    }
                    *template_id = target;
                    break;
                }
            }
        }
    }
    Ok(transforms)
}

/// The strengthening a ship has once nothing more can be fed to it.
pub(crate) fn max_strength(
    data: &GameData,
    template: &crate::player::gamedata::ShipTemplate,
    group: u32,
) -> Result<Vec<StrengthInfo>, GrantError> {
    let mut strengths = Vec::new();
    if data.is_blueprint(group) {
        let base = data
            .blueprint_max_level(template.id)
            .ok_or_else(|| GrantError::Group(group, "missing blueprint level".into()))?;
        let fate = data
            .blueprint_max_fate_level(template.id)
            .ok_or_else(|| GrantError::Group(group, "missing blueprint fate level".into()))?;
        strengths.push(StrengthInfo {
            id: base
                .checked_add(fate)
                .ok_or_else(|| GrantError::Group(group, "blueprint level overflow".into()))?,
            exp: 0,
        });
    } else {
        let cfg = template
            .strengthen_id
            .and_then(|id| data.strengthen(id))
            .ok_or_else(|| GrantError::Group(group, "missing strengthen table".into()))?;
        if cfg.durability.len() < 5 || cfg.level_exp.len() < 5 {
            return Err(GrantError::Group(
                group,
                "incomplete strengthen table".into(),
            ));
        }
        for i in 0..5 {
            strengths.push(StrengthInfo {
                id: i as u32 + 2,
                exp: cfg.durability[i]
                    .checked_mul(cfg.level_exp[i])
                    .ok_or_else(|| GrantError::Group(group, "strength overflow".into()))?,
            });
        }
    }
    Ok(strengths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    fn fixture_rows(statistics: &str, templates: &str, skills: &str, skins: &str) -> GameData {
        fixture_extra(statistics, templates, skills, skins, &[])
    }
    fn fixture_extra(
        statistics: &str,
        templates: &str,
        skills: &str,
        skins: &str,
        extra: &[(&str, &str)],
    ) -> GameData {
        let templates = templates.replace("\"energy\":150", "\"strengthen_id\":1,\"energy\":150");
        let dir = std::env::temp_dir().join(format!(
            "grant-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        for (name, value) in [
            ("gameset", r#"{}"#),
            ("item_data_statistics", r#"{}"#),
            ("ship_data_statistics", statistics),
            ("ship_data_template", &templates),
            ("ship_data_group", r#"{"1":{"group_type":1}}"#),
            ("skill_data_template", skills),
            ("ship_skin_template", skins),
            ("ship_level", r#"{"125":{"level":125}}"#),
            (
                "ship_data_strengthen",
                r#"{"1":{"durability":[0,0,0,0,0],"level_exp":[0,0,0,0,0]}}"#,
            ),
            ("intimacy_template", r#"{"7":{"upper_bound":20000}}"#),
        ] {
            fs::write(dir.join(format!("{name}.json")), value).unwrap();
        }
        for (name, value) in extra {
            fs::write(dir.join(format!("{name}.json")), value).unwrap();
        }
        let data = GameData::load(&dir).unwrap();
        fs::remove_dir_all(dir).unwrap();
        data
    }
    fn fixture() -> GameData {
        fixture_rows(
            r#"{"10":{"name":"A","nationality":1},"11":{"name":"A","nationality":1}}"#,
            r#"{"10":{"group_type":1,"star":1,"energy":150},"11":{"group_type":1,"star":2,"energy":150,"buff_list_display":[9]}}"#,
            r#"{"9":{"max_level":10}}"#,
            r#"{"20":{"name":"base","ship_group":1,"skin_type":-1},"21":{"name":"skin","ship_group":1,"skin_type":0},"22":{"name":"hidden","ship_group":1,"skin_type":0,"no_showing":1},"23":{"name":"missing","ship_group":2,"skin_type":0}}"#,
        )
    }
    #[test]
    fn progression_and_invalid_nodes() {
        let make = |nodes: &str, extra: &[(&str, &str)]| {
            let mut rows = vec![
                (
                    "ship_data_trans",
                    r#"{"1":{"transform_list":[[[1,101],[2,102]]]}}"#,
                ),
                ("transform_data_template", nodes),
                (
                    "ship_data_strengthen",
                    r#"{"1":{"durability":[2,3,0,4,5],"level_exp":[4,5,0,6,7]}}"#,
                ),
            ];
            rows.extend_from_slice(extra);
            fixture_extra(
                r#"{"10":{"name":"A","nationality":1},"11":{"name":"B","nationality":1}}"#,
                r#"{"10":{"group_type":1,"star":2,"energy":150},"11":{"group_type":1,"star":1,"energy":150}}"#,
                "{}",
                "{}",
                &rows,
            )
        };
        let nodes = r#"{"101":{"max_level":2,"effect":[{}],"ship_id":[[10,11]]},"102":{"max_level":1,"edit_trans":[101]}}"#;
        let data = make(nodes, &[]);
        let plan = build(&data, &GrantConfig::default()).unwrap();
        let ship = &plan.ships[0];
        assert_eq!(
            ship.transform_list,
            vec![TransformInfo { id: 101, level: 1 }]
        );
        assert_eq!(ship.template_id, 10);
        assert_eq!(
            ship.strength_list.iter().map(|s| s.exp).collect::<Vec<_>>(),
            vec![8, 15, 0, 24, 35]
        );
        assert!(plan.excluded.iter().any(|e| e.id == 102));
        let nodes = r#"{"101":{"max_level":1,"effect":[{}],"ship_id":[[10,11]]},"102":{"max_level":1,"edit_trans":[101]}}"#;
        let plan = build(&make(nodes, &[]), &GrantConfig::default()).unwrap();
        assert_eq!((plan.ships[0].id, plan.ships[0].template_id), (1, 11));
        for nodes in [r#"{}"#, r#"{"101":{"max_level":0}}"#] {
            assert!(matches!(
                build(&make(nodes, &[]), &GrantConfig::default()),
                Err(GrantError::Group(1, _))
            ));
        }
        assert!(matches!(
            build(
                &make(nodes, &[("ship_data_strengthen", "{}")]),
                &GrantConfig::default()
            ),
            Err(GrantError::Group(1, _))
        ));
        let config: GrantConfig =
            serde_json::from_str(r#"{"retrofit":"none","strength":"none"}"#).unwrap();
        let ship = &build(&data, &config).unwrap().ships[0];
        assert!(ship.transform_list.is_empty() && ship.strength_list.is_empty());
        let old: GrantConfig = serde_json::from_str("{}").unwrap();
        assert!(matches!(old.retrofit, Retrofit::Max) && matches!(old.strength, Retrofit::Max));
    }
    #[test]
    fn special_ship_progression() {
        let make = |extra: &[(&str, &str)]| {
            fixture_extra(
                r#"{"10":{"name":"A","nationality":1}}"#,
                r#"{"10":{"group_type":1,"star":1,"energy":150}}"#,
                "{}",
                "{}",
                extra,
            )
        };
        let trans = ("ship_data_trans", r#"{"1":{"transform_list":[[[1,101]]]}}"#);
        let node = (
            "transform_data_template",
            r#"{"101":{"max_level":1,"effect":[{}]}}"#,
        );
        let blueprint = make(&[
            trans,
            node,
            (
                "ship_data_group",
                r#"{"1":{"group_type":1,"handbook_type":2}}"#,
            ),
            (
                "ship_data_blueprint",
                r#"{"1":{"strengthen_effect":[1],"fate_strengthen":[2]}}"#,
            ),
            (
                "ship_strengthen_blueprint",
                r#"{"1":{"lv":30},"2":{"lv":35}}"#,
            ),
        ]);
        let p = build(&blueprint, &GrantConfig::default()).unwrap();
        assert!(p.ships[0].transform_list.is_empty());
        assert_eq!(
            p.ships[0].strength_list,
            vec![StrengthInfo { id: 35, exp: 0 }]
        );
        let meta = make(&[trans, node, ("ship_meta_breakout", r#"{"1":10}"#)]);
        let p = build(&meta, &GrantConfig::default()).unwrap();
        assert_eq!(p.meta_count, 1);
        assert!(p.ships[0].transform_list.is_empty() && p.ships[0].strength_list.is_empty());
        let test_ship = make(&[
            trans,
            node,
            ("gameset", r#"{"test_ship_config_1":{"key_value":10}}"#),
        ]);
        assert!(
            build(&test_ship, &GrantConfig::default()).unwrap().ships[0]
                .transform_list
                .is_empty()
        );
        assert!(
            build(&make(&[]), &GrantConfig::default()).unwrap().ships[0]
                .transform_list
                .is_empty()
        );
    }
    #[test]
    fn ship_grant_selection_and_frames() {
        let data = fixture();
        let mut c = GrantConfig {
            id_offset: 42,
            oath: false,
            ..GrantConfig::default()
        };
        c.skins.include_names.push("hidden".into());
        let plan = build(&data, &c).unwrap();
        assert_eq!(plan.ships[0].template_id, 11);
        assert_eq!(plan.ships[0].id, 43);
        assert_eq!(plan.ships[0].propose, 0);
        assert_eq!(plan.ships[0].skill_id_list[0].skill_lv, 10);
        assert_eq!(plan.skins, vec![(21, 0), (22, 0)]);
        assert_eq!(plan.excluded.len(), 2);
        assert_eq!(plan.dock_capacity, 4000);
        assert_eq!(
            plan.ship_frames().unwrap(),
            build(&data, &c).unwrap().ship_frames().unwrap()
        );
        c.level = Maximum::Value(126);
        assert!(matches!(build(&data, &c), Err(GrantError::Config(_))));
    }
    #[test]
    fn ship_grant_skin_type_policy_and_absent_visibility_fields() {
        let skins = r#"{
            "20":{"name":"common","ship_group":1,"skin_type":0},
            "21":{"name":"oath","ship_group":1,"skin_type":1},
            "22":{"name":"owned-hidden","ship_group":1,"skin_type":4},
            "23":{"name":"timed-owned","ship_group":1,"skin_type":5},
            "24":{"name":"default","ship_group":1,"skin_type":-1},
            "25":{"name":"remake","ship_group":1,"skin_type":2},
            "26":{"name":"old","ship_group":1,"skin_type":3},
            "27":{"name":"tb","ship_group":1,"skin_type":6},
            "28":{"name":"unknown","ship_group":1,"skin_type":99},
            "29":{"name":"hidden","ship_group":1,"skin_type":0,"no_showing":"1"},
            "30":{"name":"regional","ship_group":1,"skin_type":0,"isHX":1},
            "31":{"name":"sale","ship_group":1,"skin_type":0,"show_time":"stop"},
            "32":{"name":"orphan","ship_group":2,"skin_type":0},
            "33":{"name":"timed-sale","ship_group":1,"skin_type":5,"time":[[1,2,3]]}
        }"#;
        let data = fixture_rows(
            r#"{"10":{"name":"A","nationality":1},"11":{"name":"A","nationality":1}}"#,
            r#"{"10":{"group_type":1,"star":1,"energy":150},"11":{"group_type":1,"star":2,"energy":150,"buff_list_display":[9]}}"#,
            r#"{"9":{"max_level":10}}"#,
            skins,
        );
        let plan = build(&data, &GrantConfig::default()).unwrap();
        assert_eq!(
            plan.skins,
            vec![(20, 0), (21, 0), (22, 0), (23, 0), (33, 0)]
        );
        assert_eq!(plan.excluded.len(), 9);
        let reasons: Vec<_> = plan.excluded.iter().map(|x| x.reason.as_str()).collect();
        assert!(reasons.contains(&"skin type DEFAULT"));
        assert!(reasons.contains(&"skin type REMAKE"));
        assert!(reasons.contains(&"skin type OLD"));
        assert!(reasons.contains(&"skin type TB"));
        assert!(reasons.contains(&"unknown skin type"));
        assert!(reasons.contains(&"missing group"));
        assert!(reasons.contains(&"no_showing"));
        assert!(reasons.contains(&"regional restriction"));
        assert!(reasons.contains(&"show_time restriction"));
    }
    #[test]
    fn ship_grant_missing_group_statistics_and_skill_level_fail() {
        let data = fixture();
        let mut config = GrantConfig::default();
        config.ships.mode = ShipMode::Groups;
        config.ships.groups = vec![2];
        assert!(matches!(
            build(&data, &config),
            Err(GrantError::Group(2, _))
        ));
        let no_statistics = fixture_rows(
            r#"{"10":{"name":"A","nationality":1}}"#,
            r#"{"10":{"group_type":1,"star":1,"energy":150},"11":{"group_type":1,"star":2,"energy":150}}"#,
            r#"{}"#,
            r#"{}"#,
        );
        assert!(matches!(
            build(&no_statistics, &GrantConfig::default()),
            Err(GrantError::Template(11, _))
        ));
        let no_template = fixture_rows(
            r#"{"10":{"name":"A","nationality":1}}"#,
            r#"{}"#,
            r#"{}"#,
            r#"{}"#,
        );
        assert!(matches!(
            build(&no_template, &GrantConfig::default()),
            Err(GrantError::Group(1, _))
        ));
        for skills in [r#"{"9":{"max_level":0}}"#, r#"{}"#] {
            let data = fixture_rows(
                r#"{"10":{"name":"A","nationality":1},"11":{"name":"A","nationality":1}}"#,
                r#"{"10":{"group_type":1,"star":1,"energy":150},"11":{"group_type":1,"star":2,"energy":150,"buff_list_display":[9]}}"#,
                skills,
                r#"{}"#,
            );
            assert!(matches!(
                build(&data, &GrantConfig::default()),
                Err(GrantError::Skill(9, _))
            ));
        }
    }
    #[test]
    fn ship_grant_visibility_defaults_and_name_include() {
        let data = fixture();
        let mut config = GrantConfig::default();
        config.skins.include_names.push("base".into());
        config.ships.mode = ShipMode::Groups;
        config.ships.include_names.push("A".into());
        let plan = build(&data, &config).unwrap();
        assert_eq!(plan.ships.len(), 1);
        assert_eq!(plan.skins, vec![(20, 0), (21, 0)]);
        assert!(
            plan.excluded
                .iter()
                .any(|entry| entry.reason == "missing group")
        );
        assert_eq!(
            plan.skins.iter().map(|(_, time)| *time).collect::<Vec<_>>(),
            vec![0, 0]
        );
    }
    #[test]
    fn ship_grant_frame_splits() {
        let mut p = build(&fixture(), &GrantConfig::default()).unwrap();
        let ship = p.ships[0].clone();
        p.ships = vec![ship.clone(); 402];
        let f = p.ship_frames().unwrap();
        assert_eq!(Sc12001::decode(&*f.first).unwrap().shiplist.len(), 101);
        assert_eq!(
            f.rest
                .iter()
                .map(|b| Sc12010::decode(&**b).unwrap().ship_list.len())
                .collect::<Vec<_>>(),
            vec![150, 150, 1]
        );
        p.ships[0].name = Some("x".repeat(65000));
        let f = p.ship_frames().unwrap();
        assert!(f.first.len() <= LIMIT);
        assert!(f.rest.iter().all(|b| b.len() <= LIMIT));
        p.initial_frame_ships = 101;
        p.ships = vec![ship.clone(); 12];
        for (index, entry) in p.ships.iter_mut().enumerate() {
            entry.name = Some(format!("{index}{}", "x".repeat(6000)));
        }
        let f = p.ship_frames().unwrap();
        assert!(Sc12001::decode(&*f.first).unwrap().shiplist.len() < 12);
        assert!(f.first.len() <= LIMIT);
        assert!(f.rest.iter().all(|bytes| bytes.len() <= LIMIT));
        p.initial_frame_ships = 0;
        p.batch_ships = 150;
        p.ships = vec![ship; 5];
        for entry in &mut p.ships {
            entry.name = Some("y".repeat(20000));
        }
        let f = p.ship_frames().unwrap();
        assert!(f.rest.len() > 1);
        assert_eq!(
            f.rest
                .iter()
                .map(|bytes| Sc12010::decode(&**bytes).unwrap().ship_list.len())
                .sum::<usize>(),
            5
        );
        assert!(f.rest.iter().all(|bytes| bytes.len() <= LIMIT));
        p.skins = (0..12000).map(|id| (id, 0)).collect();
        let f = p.ship_frames().unwrap();
        assert!(f.skins.len() > 1);
        assert!(f.skins.iter().all(|bytes| bytes.len() <= LIMIT));
    }
    #[test]
    #[ignore]
    fn ship_grant_real_data() {
        let data = GameData::load(std::env::var("SHOKAKU_TEST_GAMEDATA").unwrap()).unwrap();
        let config = GrantConfig::default();
        let mut failures = std::collections::BTreeMap::new();
        let mut good = Vec::new();
        for group in data.ship_groups().iter().filter_map(|g| g.group_type) {
            let mut c = config.clone();
            c.ships.mode = ShipMode::Groups;
            c.ships.groups = vec![group];
            c.skins.mode = SkinMode::None;
            match build(&data, &c) {
                Ok(_) => good.push(group),
                Err(e) => {
                    let key = match &e {
                        GrantError::Group(_, s)
                        | GrantError::Template(_, s)
                        | GrantError::Skill(_, s)
                        | GrantError::Skin(_, s)
                        | GrantError::Config(s)
                        | GrantError::Frame(s) => s.split(" for group").next().unwrap().to_owned(),
                    };
                    *failures.entry(key).or_insert(0usize) += 1;
                    eprintln!("group={group} error={e:?}");
                }
            }
        }
        let mut c = config.clone();
        c.ships.mode = ShipMode::Groups;
        c.ships.groups = good;
        let p = build(&data, &c).unwrap();
        let frames = p.ship_frames().unwrap();
        let mut transform_lengths = std::collections::BTreeMap::new();
        let mut strength_lengths = std::collections::BTreeMap::new();
        let mut replacements = 0;
        for ship in &p.ships {
            *transform_lengths
                .entry(ship.transform_list.len())
                .or_insert(0usize) += 1;
            *strength_lengths
                .entry(ship.strength_list.len())
                .or_insert(0usize) += 1;
            let original = data
                .templates_of_group(ship.id)
                .into_iter()
                .max_by_key(|t| (t.star.unwrap_or(0), t.id))
                .unwrap();
            replacements += usize::from(original.id != ship.template_id);
        }
        eprintln!(
            "retrofits={} replacements={replacements} transforms={transform_lengths:?} strengths={strength_lengths:?} meta={}",
            p.ships
                .iter()
                .filter(|s| !s.transform_list.is_empty())
                .count(),
            p.meta_count
        );
        assert!(failures.is_empty(), "{failures:?}");
        assert!(!c.ships.groups.is_empty());
        assert_eq!(p.ships.len(), c.ships.groups.len());
        let z46 = p.ships.iter().find(|s| s.id == 40146).unwrap();
        assert_eq!(
            z46.strength_list.iter().map(|s| s.exp).collect::<Vec<_>>(),
            vec![560, 1290, 0, 0, 870]
        );
        assert_eq!(
            p.ships
                .iter()
                .find(|s| s.id == 10117)
                .unwrap()
                .transform_list
                .len(),
            12
        );
        assert_eq!(
            p.ships
                .iter()
                .find(|s| s.id == 49905)
                .unwrap()
                .strength_list,
            vec![StrengthInfo { id: 35, exp: 0 }]
        );
        let mut reasons = std::collections::BTreeMap::new();
        for reason in [
            "missing group",
            "skin type DEFAULT",
            "skin type REMAKE",
            "skin type OLD",
            "skin type TB",
            "unknown skin type",
            "no_showing",
            "regional restriction",
            "show_time restriction",
        ] {
            reasons.insert(reason, 0usize);
        }
        for e in &p.excluded {
            *reasons.entry(e.reason.as_str()).or_insert(0usize) += 1;
        }
        let max = std::iter::once(&frames.first)
            .chain(&frames.rest)
            .chain(&frames.skins)
            .map(Vec::len)
            .max()
            .unwrap();
        let mut type_counts = std::collections::BTreeMap::new();
        let mut eligible_with_group = 0usize;
        let mut eligible_missing_group = 0usize;
        for skin in data.skins() {
            *type_counts.entry(skin.skin_type).or_insert(0usize) += 1;
            if matches!(skin.skin_type, Some(0 | 1 | 4 | 5)) {
                if data.ship_group(skin.ship_group).is_some() {
                    eligible_with_group += 1;
                } else {
                    eligible_missing_group += 1;
                }
            }
        }
        assert_eq!(p.skins.len(), eligible_with_group);
        eprintln!(
            "ships={} skins={} skin_types={type_counts:?} eligible_missing_group={eligible_missing_group} failures={failures:?} excluded={reasons:?} frames={} max_bytes={max}",
            p.ships.len(),
            p.skins.len(),
            1 + frames.rest.len() + frames.skins.len()
        );
        assert_eq!(frames, build(&data, &c).unwrap().ship_frames().unwrap());
    }
}
