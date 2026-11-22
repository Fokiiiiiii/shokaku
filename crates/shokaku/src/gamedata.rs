use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct GameSetEntry {
    pub key_value: i64,
    #[serde(default)]
    pub description: Option<String>,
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
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SkinTemplate {
    #[serde(skip)]
    pub id: u32,
    pub ship_group: u32,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ItemStatistics {
    #[serde(skip)]
    pub id: u32,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize)]
struct ShipTemplate {
    group_type: u32,
}

#[derive(Clone, Debug)]
pub struct GameData {
    templates: BTreeMap<u32, ShipTemplate>,
    gamesets: BTreeMap<String, GameSetEntry>,
    ships: BTreeMap<u32, ShipStatistics>,
    skins: BTreeMap<u32, SkinTemplate>,
    items: BTreeMap<u32, ItemStatistics>,
}

impl GameData {
    pub fn load(dir: impl AsRef<Path>) -> io::Result<GameData> {
        let dir = dir.as_ref();
        let gamesets = read_json(dir.join("gameset.json"))?;
        let mut ships: BTreeMap<u32, ShipStatistics> =
            read_json(dir.join("ship_data_statistics.json"))?;
        let mut skins: BTreeMap<u32, SkinTemplate> =
            read_json(dir.join("ship_skin_template.json"))?;
        let mut items: BTreeMap<u32, ItemStatistics> =
            read_json(dir.join("item_data_statistics.json"))?;
        for (id, row) in &mut ships {
            row.id = *id;
        }
        for (id, row) in &mut skins {
            row.id = *id;
        }
        for (id, row) in &mut items {
            row.id = *id;
        }
        let templates = match read_json(dir.join("ship_data_template.json")) {
            Ok(value) => value,
            Err(error) if error.kind() == ErrorKind::NotFound => BTreeMap::new(),
            Err(error) => return Err(error),
        };
        Ok(GameData {
            templates,
            gamesets,
            ships,
            skins,
            items,
        })
    }

    pub fn ship_group(&self, id: u32) -> Option<u32> {
        self.templates.get(&id).map(|value| value.group_type)
    }
    pub fn gameset(&self, key: &str) -> Option<&GameSetEntry> {
        self.gamesets.get(key)
    }
    pub fn ship(&self, id: u32) -> Option<&ShipStatistics> {
        self.ships.get(&id)
    }
    pub fn skin(&self, id: u32) -> Option<&SkinTemplate> {
        self.skins.get(&id)
    }
    pub fn item(&self, id: u32) -> Option<&ItemStatistics> {
        self.items.get(&id)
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
    serde_json::from_slice(&bytes).map_err(|error| io::Error::new(ErrorKind::InvalidData, error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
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
            r#"{"rename":{"key_value":86400,"description":""}}"#,
        );
        dir.write(
            "ship_data_statistics.json",
            r#"{"10":{"name":"Ship","nationality":107,"type":2,"rarity":5}}"#,
        );
        dir.write(
            "ship_skin_template.json",
            r#"{"20":{"name":"Skin","ship_group":10}}"#,
        );
        dir.write("item_data_statistics.json", r#"{"30":{"name":"Item"}}"#);
        dir
    }

    #[test]
    fn loads_rows_and_lookups() {
        let dir = fixture();
        let data = GameData::load(&dir.0).unwrap();
        assert_eq!(data.gameset("rename").unwrap().key_value, 86400);
        assert_eq!(data.ship(10).unwrap().nationality, 107);
        assert_eq!(data.ship(10).unwrap().kind, Some(2));
        assert_eq!(data.skin(20).unwrap().ship_group, 10);
        assert_eq!(data.item(30).unwrap().name, "Item");
        assert!(data.item(99).is_none());
    }

    #[test]
    fn missing_file_is_error() {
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
}
