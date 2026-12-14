use redb::{Database, ReadableDatabase, ReadableTable, TableDefinition, TableHandle};
use serde_json::{Map, Value};
use std::{
    io,
    path::{Path, PathBuf},
};

pub type Fields = Map<String, Value>;

pub fn dump_file(path: &Path) -> io::Result<Fields> {
    dump(&redb::ReadOnlyDatabase::open(path).map_err(error)?)
}
const META: TableDefinition<&str, &[u8]> = TableDefinition::new("db_meta");
const BALANCES: [(&str, &str); 2] = [
    ("resources_current", "resources"),
    ("items_current", "items"),
];

const ROWS: [(&str, &str); 9] = [
    ("trophies_current", "trophies"),
    ("activities_current", "activity_rows"),
    ("collection_awards_current", "collection_award_rows"),
    ("equipment_current", "equipment"),
    ("collection_groups_current", "collection_groups"),
    ("chapter_best_times", "chapter_auto_records"),
    ("ships_current", "ship_rows"),
    ("chapters_current", "chapter_progress"),
    ("equipment_skins_current", "equipment_skin_rows"),
];

const NESTED: [(&str, &str, &str); 3] = [
    ("tasks_current", "tasks", "entries"),
    ("spweapons_current", "spweapons", "weapons"),
    ("spweapon_owners", "spweapons", "owners"),
];

fn split(key: &str, fields: &Fields) -> bool {
    match key {
        "tasks" => fields
            .get("tasks")
            .is_some_and(|v| v.get("order").is_some()),
        "spweapons" => fields
            .get("equipment_layout")
            .is_some_and(|v| v["weapons"] == true),
        _ => false,
    }
}

fn write_rows(
    tx: &redb::WriteTransaction,
    def: TableDefinition<&str, &[u8]>,
    prior: Option<&Fields>,
    rows: &Fields,
) -> io::Result<()> {
    let mut table = tx.open_table(def).map_err(error)?;
    if let Some(prior) = prior {
        for id in prior.keys().filter(|id| !rows.contains_key(*id)) {
            table.remove(id.as_str()).map_err(error)?;
        }
    }
    for (id, row) in rows {
        if prior.and_then(|v| v.get(id)) != Some(row) {
            table
                .insert(id.as_str(), serde_json::to_vec(row)?.as_slice())
                .map_err(error)?;
        }
    }
    Ok(())
}

pub fn path(input: &Path) -> PathBuf {
    if input
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
    {
        input.with_extension("redb")
    } else {
        input.to_owned()
    }
}

fn error(err: impl std::error::Error + Send + Sync + 'static) -> io::Error {
    io::Error::other(err)
}

fn retry<T>(mut open: impl FnMut() -> Result<T, redb::DatabaseError>) -> io::Result<T> {
    for wait in [2, 5, 10, 20, 50, 100, 200] {
        match open() {
            Err(redb::DatabaseError::DatabaseAlreadyOpen) => {
                std::thread::sleep(std::time::Duration::from_millis(wait));
            }
            other => return other.map_err(error),
        }
    }
    open().map_err(error)
}

pub fn open(path: &Path) -> io::Result<Database> {
    retry(|| Database::open(path))
}

pub fn dump(db: &impl ReadableDatabase) -> io::Result<Fields> {
    let tx = db.begin_read().map_err(error)?;
    let mut result = Fields::new();
    for handle in tx.list_tables().map_err(error)? {
        let name = handle.name();
        let table = tx
            .open_table(TableDefinition::<&str, &[u8]>::new(name))
            .map_err(error)?;
        let mut entries = Fields::new();
        for entry in table.iter().map_err(error)? {
            let (key, value) = entry.map_err(error)?;
            entries.insert(key.value().into(), serde_json::from_slice(value.value())?);
        }
        result.insert(name.into(), Value::Object(entries));
    }
    Ok(result)
}

pub fn read(db: &impl ReadableDatabase) -> io::Result<Option<Fields>> {
    let tx = db.begin_read().map_err(error)?;
    let mut result = Fields::new();
    let mut ready = false;
    let mut nested = Vec::new();
    for handle in tx.list_tables().map_err(error)? {
        let name = handle.name();
        let table = tx
            .open_table(TableDefinition::<&str, &[u8]>::new(name))
            .map_err(error)?;
        if let Some((_, kind)) = BALANCES.iter().find(|(table, _)| *table == name) {
            let mut balances = Fields::new();
            for entry in table.iter().map_err(error)? {
                let (key, value) = entry.map_err(error)?;
                balances.insert(key.value().into(), serde_json::from_slice(value.value())?);
            }
            let ledger = result
                .entry("inventory")
                .or_insert_with(|| serde_json::json!({"current":{}}));
            ledger["current"][*kind] = Value::Object(balances);
        } else if let Some((_, field)) = ROWS.iter().find(|(table, _)| *table == name) {
            let mut rows = Fields::new();
            for entry in table.iter().map_err(error)? {
                let (key, value) = entry.map_err(error)?;
                rows.insert(key.value().into(), serde_json::from_slice(value.value())?);
            }
            result.insert(
                (*field).into(),
                if *field == "equipment" {
                    serde_json::json!({"counts": rows})
                } else {
                    Value::Object(rows)
                },
            );
        } else if let Some((_, parent, field)) = NESTED.iter().find(|(table, _, _)| *table == name)
        {
            let mut rows = Fields::new();
            for entry in table.iter().map_err(error)? {
                let (key, value) = entry.map_err(error)?;
                rows.insert(key.value().into(), serde_json::from_slice(value.value())?);
            }
            nested.push((*parent, *field, Value::Object(rows)));
        } else if name == META.name() {
            ready = table
                .get("format")
                .map_err(error)?
                .is_some_and(|v| v.value() == b"1");
            if !ready {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "unknown player database format",
                ));
            }
        } else if let Some(value) = table.get("value").map_err(error)? {
            result.insert(name.into(), serde_json::from_slice(value.value())?);
        }
    }
    for (parent, field, rows) in nested {
        let value = result
            .entry(parent)
            .or_insert_with(|| Value::Object(Fields::new()));
        value[field] = rows;
    }
    if !ready && !result.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "missing player database format",
        ));
    }
    Ok(ready.then_some(result))
}

pub fn update(db: &Database, old: Option<&Fields>, new: &Fields) -> io::Result<()> {
    update_with_login(db, old, new, None)
}

pub(super) fn update_with_login(
    db: &Database,
    old: Option<&Fields>,
    new: &Fields,
    snapshot: Option<&crate::login::snapshot::Snapshot>,
) -> io::Result<()> {
    if old == Some(new) && snapshot.is_none() {
        return Ok(());
    }
    let tx = db.begin_write().map_err(error)?;
    if let Some(old) = old {
        for key in old.keys().filter(|k| !new.contains_key(*k)) {
            if let Some((name, _)) = ROWS.iter().find(|(_, field)| *field == key) {
                tx.delete_table(TableDefinition::<&str, &[u8]>::new(name))
                    .map_err(error)?;
            }
            if split(key, old) {
                for (table, _, _) in NESTED.iter().filter(|(_, parent, _)| *parent == key) {
                    tx.delete_table(TableDefinition::<&str, &[u8]>::new(table))
                        .map_err(error)?;
                }
            }
            if key == "inventory" && old[key].get("current").is_some() {
                for (table, _) in BALANCES {
                    tx.delete_table(TableDefinition::<&str, &[u8]>::new(table))
                        .map_err(error)?;
                }
                continue;
            }
            tx.delete_table(TableDefinition::<&str, &[u8]>::new(key))
                .map_err(error)?;
        }
    } else {
        tx.open_table(META)
            .map_err(error)?
            .insert("format", b"1".as_slice())
            .map_err(error)?;
    }
    for (key, value) in new {
        if old.and_then(|fields| fields.get(key)) != Some(value) {
            if let Some((name, _)) = ROWS.iter().find(|(_, field)| *field == key)
                && (key != "chapter_auto_records" || new.contains_key("chapter_records_changed"))
                && (key != "equipment" || new.contains_key("equipment_layout"))
                && (key != "chapter_progress" || new.contains_key("chapter_layout"))
            {
                let def = TableDefinition::<&str, &[u8]>::new(name);
                let migrated = tx
                    .delete_table(TableDefinition::<&str, &[u8]>::new(key))
                    .map_err(error)?;
                let prior = old
                    .filter(|_| !migrated)
                    .and_then(|v| v.get(key))
                    .and_then(|v| {
                        if key == "equipment" {
                            v.get("counts")
                        } else {
                            Some(v)
                        }
                    })
                    .and_then(Value::as_object);
                let value = if key == "equipment" {
                    &value["counts"]
                } else {
                    value
                };
                let rows = value
                    .as_object()
                    .ok_or_else(|| io::Error::other("invalid player rows"))?;
                write_rows(&tx, def, prior, rows)?;
                continue;
            }
            if old.is_some_and(|fields| split(key, fields)) && !split(key, new) {
                for (name, _, _) in NESTED.iter().filter(|(_, parent, _)| *parent == key) {
                    tx.delete_table(TableDefinition::<&str, &[u8]>::new(name))
                        .map_err(error)?;
                }
            }
            if split(key, new) {
                let previous = old.filter(|o| split(key, o)).and_then(|o| o.get(key));
                let metadata = |v: &Value| -> Fields {
                    v.as_object()
                        .into_iter()
                        .flatten()
                        .filter(|(k, _)| {
                            !NESTED
                                .iter()
                                .any(|(_, parent, field)| *parent == key && *field == *k)
                        })
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect()
                };
                for (name, _, field) in NESTED.iter().filter(|(_, parent, _)| *parent == key) {
                    let rows = value[*field]
                        .as_object()
                        .ok_or_else(|| io::Error::other("invalid player rows"))?;
                    let prior = previous.and_then(|v| v[*field].as_object());
                    if prior != Some(rows) {
                        write_rows(&tx, TableDefinition::new(name), prior, rows)?;
                    }
                }
                let remaining = metadata(value);
                if previous.is_none_or(|p| metadata(p) != remaining) {
                    let def = TableDefinition::<&str, &[u8]>::new(key);
                    if remaining.is_empty() {
                        tx.delete_table(def).map_err(error)?;
                    } else {
                        tx.open_table(def)
                            .map_err(error)?
                            .insert("value", serde_json::to_vec(&remaining)?.as_slice())
                            .map_err(error)?;
                    }
                }
                continue;
            }
            if key == "inventory" {
                let previous = old
                    .and_then(|doc| doc.get(key))
                    .and_then(|v| v.get("current"));
                if let Some(current) = value.get("current") {
                    if previous.is_none() {
                        tx.delete_table(TableDefinition::<&str, &[u8]>::new(key))
                            .map_err(error)?;
                    }
                    for (name, kind) in BALANCES {
                        let prior = previous.and_then(|v| v[kind].as_object());
                        let next = current[kind].as_object().ok_or_else(|| {
                            io::Error::new(io::ErrorKind::InvalidData, "invalid balances")
                        })?;
                        if prior == Some(next) {
                            continue;
                        }
                        let mut table = tx
                            .open_table(TableDefinition::<&str, &[u8]>::new(name))
                            .map_err(error)?;
                        if let Some(prior) = prior {
                            for id in prior.keys().filter(|id| !next.contains_key(*id)) {
                                table.remove(id.as_str()).map_err(error)?;
                            }
                        }
                        for (id, count) in next {
                            if prior.and_then(|map| map.get(id)) != Some(count) {
                                table
                                    .insert(id.as_str(), serde_json::to_vec(count)?.as_slice())
                                    .map_err(error)?;
                            }
                        }
                    }
                    continue;
                } else if previous.is_some() {
                    for (table, _) in BALANCES {
                        tx.delete_table(TableDefinition::<&str, &[u8]>::new(table))
                            .map_err(error)?;
                    }
                }
            }
            let bytes = serde_json::to_vec(value)?;
            tx.open_table(TableDefinition::<&str, &[u8]>::new(key))
                .map_err(error)?
                .insert("value", bytes.as_slice())
                .map_err(error)?;
        }
    }
    if let Some(snapshot) = snapshot {
        crate::login::tables::save(&tx, snapshot, new)?;
    } else if let Some(old) = old {
        crate::login::tables::release_inputs(&tx, old, new)?;
    }
    tx.commit().map_err(error)
}

pub fn fields(value: &impl serde::Serialize) -> io::Result<Fields> {
    match serde_json::to_value(value)? {
        Value::Object(fields) => Ok(fields),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "expected player document",
        )),
    }
}

pub fn inspect(input: &Path) -> io::Result<Option<Fields>> {
    let path = path(input);
    if !path.try_exists()? {
        return Ok(None);
    }
    read(&retry(|| redb::ReadOnlyDatabase::open(&path))?)
}

pub(super) fn load_existing(input: &Path) -> io::Result<Option<Fields>> {
    let path = path(input);
    if !path.try_exists()? {
        return Ok(None);
    }
    read(&open(&path)?)
}
