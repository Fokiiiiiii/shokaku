use super::exercise;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Serialize, Deserialize)]
pub struct ShipProgress {
    pub name: String,
    pub rename_time: u32,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Membership {
    NotJoined,
    Joined,
    Unknown,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShipSkin {
    pub skin_id: u32,
    pub skin_shadow: u32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerDocument {
    pub region: String,
    pub account_id: u32,
    pub commander_id: u32,
    pub exercise: exercise::ExerciseData,
    pub guild_membership: Membership,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exercise_rivals: Option<Vec<exercise::RivalData>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_locks: BTreeMap<u32, bool>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_preferences: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_names: BTreeMap<u32, ShipProgress>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fleet_groups: Option<Vec<Vec<u8>>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_skins: BTreeMap<u32, ShipSkin>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub ship_likes: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub random_flagship: Option<crate::random_flagship::RandomFlagship>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inventory: Option<crate::inventory::Ledger>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commander: Option<Commander>,
    #[serde(
        default = "default_schema_version",
        skip_serializing_if = "is_default_schema_version"
    )]
    pub schema_version: u32,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Commander {
    pub name: Option<String>,
    pub renamed_at: u32,
}

fn default_schema_version() -> u32 {
    1
}

fn is_default_schema_version(version: &u32) -> bool {
    *version == 1
}

impl Default for PlayerDocument {
    fn default() -> Self {
        Self {
            region: String::new(),
            account_id: 0,
            commander_id: 0,
            exercise: exercise::ExerciseData::default(),
            guild_membership: Membership::NotJoined,
            exercise_rivals: None,
            ship_locks: BTreeMap::new(),
            ship_preferences: BTreeMap::new(),
            ship_names: BTreeMap::new(),
            fleet_groups: None,
            ship_skins: BTreeMap::new(),
            ship_likes: BTreeSet::new(),
            random_flagship: None,
            inventory: None,
            commander: None,
            schema_version: 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_and_new_fields_round_trip() {
        let legacy = r#"{"region":"JP","account_id":1,"commander_id":1,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#;
        let mut doc: PlayerDocument = serde_json::from_str(legacy).unwrap();
        assert_eq!(doc.schema_version, 1);
        let empty = serde_json::to_value(&doc).unwrap();
        for field in [
            "ship_skins",
            "ship_likes",
            "random_flagship",
            "inventory",
            "commander",
            "schema_version",
        ] {
            assert!(empty.get(field).is_none());
        }
        doc.ship_skins.insert(
            7,
            ShipSkin {
                skin_id: 9,
                skin_shadow: 2,
            },
        );
        doc.ship_likes.insert(11);
        doc.random_flagship = Some(crate::random_flagship::RandomFlagship {
            enabled: true,
            mode: 2,
            ships: vec![],
        });
        doc.inventory = Some(crate::inventory::Ledger {
            deltas: vec![crate::inventory::Delta {
                kind: crate::inventory::DropKind::Item,
                id: 3,
                amount: 4,
            }],
        });
        doc.commander = Some(Commander {
            name: Some("name".into()),
            renamed_at: 42,
        });
        doc.schema_version = 2;
        let value = serde_json::to_value(&doc).unwrap();
        let roundtrip: PlayerDocument = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(roundtrip).unwrap(), value);
        let mut invalid = value;
        invalid["unknown"] = true.into();
        assert!(serde_json::from_value::<PlayerDocument>(invalid).is_err());
    }
}
