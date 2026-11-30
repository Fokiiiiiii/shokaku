use super::{
    ArenaShopConfig, BlueprintStrengthen, CommanderAbilityGroup, CommanderAbilityTemplate,
    CommanderDataRow, EquipSkinTemplate, Expedition, IntimacyTemplate, MetaRepair, MiniGameConfig,
    ShipBlueprint, ShipBreakout, ShipDataTrans, ShipGroup, ShipLevel, ShipTemplate, SkillTemplate,
    Strengthen, Transform, TransformTemplate,
};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

pub(super) trait CatalogId {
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
    CommanderAbilityTemplate,
    CommanderAbilityGroup
);

pub(super) fn present_value<'de, D>(deserializer: D) -> Result<Option<Value>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Value::deserialize(deserializer).map(Some)
}

pub(super) fn unsigned_value<'de, D>(deserializer: D) -> Result<Option<u64>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Value::deserialize(deserializer).map(|value| value.as_u64())
}

pub(super) fn value_entries<'de, D>(deserializer: D) -> Result<Vec<Value>, D::Error>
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

pub(super) fn transform_stages<'de, D>(deserializer: D) -> Result<Vec<Vec<(u32, u32)>>, D::Error>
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

pub(super) fn assign_ids<T: CatalogId>(rows: &mut BTreeMap<u32, T>) {
    for (id, row) in rows {
        row.set_id(*id);
    }
}

pub(super) fn assign_ids_optional<T: CatalogId>(rows: &mut Option<BTreeMap<u32, T>>) {
    if let Some(rows) = rows {
        assign_ids(rows);
    }
}

fn normalize_legacy_lists(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.values_mut().for_each(normalize_legacy_lists);
            if (1..=map.len()).all(|index| map.contains_key(&index.to_string())) {
                *value = Value::Array(
                    (1..=map.len())
                        .map(|index| map.remove(&index.to_string()).unwrap())
                        .collect(),
                );
            } else {
                let integral_keys: Vec<_> = map
                    .keys()
                    .filter_map(|key| {
                        let integer = key.strip_suffix(".0")?.parse::<i64>().ok()?;
                        Some((key.clone(), integer.to_string()))
                    })
                    .collect();
                for (old, new) in integral_keys {
                    let value = map.remove(&old).unwrap();
                    map.insert(new, value);
                }
            }
        }
        Value::Array(values) => values.iter_mut().for_each(normalize_legacy_lists),
        _ => {}
    }
}

pub(crate) fn list_entry(value: &Value, index: usize) -> Option<&Value> {
    match value {
        Value::Array(values) => values.get(index),
        Value::Object(values) => values.get(&(index + 1).to_string()),
        _ => None,
    }
}

pub(crate) fn list_entries(value: &Value) -> Result<Vec<&Value>, String> {
    match value {
        Value::Array(values) => Ok(values.iter().collect()),
        Value::Object(values) => {
            let mut entries = values
                .iter()
                .map(|(key, value)| key.parse::<u32>().map(|index| (index, value)))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| error.to_string())?;
            entries.sort_unstable_by_key(|(index, _)| *index);
            Ok(entries.into_iter().map(|(_, value)| value).collect())
        }
        _ => Err("expected array or numeric-keyed object".to_owned()),
    }
}

pub(crate) struct Catalog<'a> {
    pub(super) root: &'a Path,
    pub(crate) native: bool,
}

impl<'a> Catalog<'a> {
    pub(crate) fn new(root: &'a Path) -> Self {
        Self {
            root,
            native: root.join("ShareCfg").is_dir() || root.join("sharecfgdata").is_dir(),
        }
    }

    pub(super) fn path(&self, table: &str) -> PathBuf {
        let name = format!("{table}.json");
        if self.native {
            let shared = self.root.join("ShareCfg").join(&name);
            if shared.exists() {
                return shared;
            }
            self.root.join("sharecfgdata").join(name)
        } else {
            self.root.join(name)
        }
    }

    pub(crate) fn map<T: DeserializeOwned>(&self, name: &str) -> io::Result<BTreeMap<String, T>> {
        let path = self.path(name);
        if self.native {
            return read_json(&path);
        }
        read_json::<BTreeMap<String, Value>>(&path)?
            .into_iter()
            .map(|(id, mut row)| {
                normalize_legacy_lists(&mut row);
                Self::decode_row(&path, &id, row).map(|row| (id, row))
            })
            .collect()
    }

    pub(crate) fn named_rows<T: DeserializeOwned>(
        &self,
        name: &str,
    ) -> io::Result<BTreeMap<String, T>> {
        Ok(self.optional(self.map(name))?.unwrap_or_default())
    }

    pub(crate) fn required_rows<T: DeserializeOwned>(
        &self,
        name: &str,
    ) -> io::Result<BTreeMap<u32, T>> {
        let path = self.path(name);
        self.indexed_rows(&path, |id, row| Self::decode_row(&path, id, row))
    }

    pub(crate) fn values(&self, name: &str) -> io::Result<BTreeMap<u32, Value>> {
        Ok(self.optional_values(name)?.unwrap_or_default())
    }

    pub(super) fn optional_values(&self, name: &str) -> io::Result<Option<BTreeMap<u32, Value>>> {
        let path = self.path(name);
        self.optional(self.indexed_rows(&path, |_, row| Ok(row)))
    }

    pub(super) fn validated_values<T: DeserializeOwned>(
        &self,
        name: &str,
    ) -> io::Result<BTreeMap<u32, Value>> {
        let path = self.path(name);
        let rows = self.indexed_rows(&path, |id, row| {
            Self::decode_row::<T>(&path, id, &row)?;
            Ok(row)
        });
        Ok(self.optional(rows)?.unwrap_or_default())
    }

    pub(super) fn commander_templates(&self) -> io::Result<BTreeMap<u32, CommanderDataRow>> {
        let path = self.path("commander_data_template");
        let rows = self.indexed_rows(&path, |id, row| {
            let template = Self::decode_row(&path, id, &row)?;
            let talent = Self::decode_row(&path, id, row)?;
            Ok(CommanderDataRow { template, talent })
        });
        Ok(self.optional(rows)?.unwrap_or_default())
    }

    pub(super) fn expeditions(&self) -> io::Result<BTreeMap<u32, Expedition>> {
        let path = self.path("expedition_data_template");
        if self.native {
            return read_json::<Vec<Expedition>>(&path)?
                .into_iter()
                .map(|row| Ok((Self::row_id(&path, row.id)?, row)))
                .collect();
        }
        let rows = self.indexed_rows(&path, |id, row| {
            if row.is_object() {
                Self::decode_row(&path, id, row)
            } else {
                Ok(Expedition::default())
            }
        });
        Ok(self.optional(rows)?.unwrap_or_default())
    }

    fn row_id(path: &Path, id: Option<u64>) -> io::Result<u32> {
        id.and_then(|id| u32::try_from(id).ok()).ok_or_else(|| {
            io::Error::new(
                ErrorKind::InvalidData,
                format!("{}: missing or invalid row id", path.display()),
            )
        })
    }

    fn indexed_rows<T>(
        &self,
        path: &Path,
        decode: impl Fn(u32, Value) -> io::Result<T>,
    ) -> io::Result<BTreeMap<u32, T>> {
        if self.native {
            read_json::<Vec<Value>>(path)?
                .into_iter()
                .map(|row| {
                    let id = Self::row_id(path, row.get("id").and_then(Value::as_u64))?;
                    decode(id, row).map(|row| (id, row))
                })
                .collect()
        } else {
            read_json::<BTreeMap<u32, Value>>(path)?
                .into_iter()
                .map(|(id, mut row)| {
                    normalize_legacy_lists(&mut row);
                    decode(id, row).map(|row| (id, row))
                })
                .collect()
        }
    }

    pub(crate) fn rows<T: DeserializeOwned>(&self, name: &str) -> io::Result<BTreeMap<u32, T>> {
        Ok(self.optional_rows(name)?.unwrap_or_default())
    }

    pub(super) fn optional_rows<T: DeserializeOwned>(
        &self,
        name: &str,
    ) -> io::Result<Option<BTreeMap<u32, T>>> {
        self.optional(self.required_rows(name))
    }

    pub(super) fn optional<T>(&self, result: io::Result<T>) -> io::Result<Option<T>> {
        match result {
            Ok(value) => Ok(Some(value)),
            Err(error) if !self.native && error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn decode_row<'de, T: DeserializeOwned>(
        path: &Path,
        id: impl std::fmt::Display,
        row: impl serde::Deserializer<'de, Error = serde_json::Error>,
    ) -> io::Result<T> {
        T::deserialize(row).map_err(|error| {
            io::Error::new(
                ErrorKind::InvalidData,
                format!("{} row {id}: {error}", path.display()),
            )
        })
    }
}

pub(super) fn numbered_entries<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: DeserializeOwned,
{
    value_entries_from(Value::deserialize(deserializer)?)
        .map_err(serde::de::Error::custom)?
        .into_iter()
        .map(|value| serde_json::from_value(value).map_err(serde::de::Error::custom))
        .collect()
}

pub(super) fn numbered_arrays<'de, D, const N: usize>(
    deserializer: D,
) -> Result<Vec<[u32; N]>, D::Error>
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

pub(super) fn read_json<T: for<'de> Deserialize<'de>>(path: impl AsRef<Path>) -> io::Result<T> {
    let path = path.as_ref();
    let metadata = fs::metadata(path)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))?;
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
