use shokaku::inventory::ledger::{Delta, DropKind, Inventory, Ledger};
use shokaku::player::database;
use std::collections::{BTreeMap, BTreeSet};
use std::{fs, io, path::Path};

thread_local! {
    static INITIAL: std::cell::RefCell<BTreeMap<std::path::PathBuf, Inventory>> = const {std::cell::RefCell::new(BTreeMap::new())};
}

pub fn initial(state: &Path, snapshot: &Path) {
    if database::path(state).exists() {
        return;
    }
    if let Ok(snapshot) =
        shokaku::login::snapshot::Snapshot::load(snapshot, shokaku::login::Region::Jp, 190001)
        && let (Some(player), Some(items)) = (snapshot.payload(11003), snapshot.payload(15001))
        && let Some(base) = Inventory::import_packets(player, items)
    {
        INITIAL.with_borrow_mut(|m| m.insert(state.to_owned(), base));
    }
}

pub fn grant_item(doc: &mut shokaku::player::document::PlayerDocument, id: u32) {
    let ledger = doc.inventory.as_ref().unwrap();
    doc.inventory = Some(
        ledger
            .current
            .as_ref()
            .unwrap()
            .grant(
                ledger,
                &[shokaku::inventory::ledger::Drop {
                    kind: DropKind::Item,
                    id,
                    count: 1,
                }],
            )
            .unwrap(),
    );
}

fn differences(base: &Inventory, current: &Inventory) -> io::Result<Ledger> {
    let base = serde_json::to_value(base)?;
    let current = serde_json::to_value(current)?;
    let mut deltas = Vec::new();
    for (name, kind) in [("resources", DropKind::Resource), ("items", DropKind::Item)] {
        let before = base[name].as_object().unwrap();
        let after = current[name].as_object().unwrap();
        let ids: BTreeSet<u32> = before
            .keys()
            .chain(after.keys())
            .map(|k| k.parse().unwrap())
            .collect();
        for id in ids {
            let key = id.to_string();
            let amount = after.get(&key).and_then(|v| v.as_i64()).unwrap_or(0)
                - before.get(&key).and_then(|v| v.as_i64()).unwrap_or(0);
            if amount != 0 {
                deltas.push(Delta {
                    kind: kind.clone(),
                    id,
                    amount,
                });
            }
        }
    }
    Ok(Ledger {
        deltas,
        current: None,
    })
}

pub fn current(path: impl AsRef<Path>) -> io::Result<shokaku::player::document::PlayerDocument> {
    let fields = database::inspect(path.as_ref())?.ok_or(io::ErrorKind::NotFound)?;
    Ok(serde_json::from_value(serde_json::Value::Object(fields))?)
}

pub fn read(path: impl AsRef<Path>) -> io::Result<Vec<u8>> {
    let path = path.as_ref();
    if let Some(mut fields) = database::inspect(path)? {
        if let Some(base) = INITIAL.with_borrow(|m| m.get(path).cloned())
            && let Some(current) = fields.get("inventory").and_then(|v| v.get("current"))
        {
            let ledger = differences(&base, &serde_json::from_value(current.clone())?)?;
            fields.remove("item_layout");
            if ledger.deltas.is_empty() {
                fields.remove("inventory");
            } else {
                fields.insert("inventory".into(), serde_json::to_value(ledger)?);
            }
        }
        return Ok(serde_json::to_vec(&fields)?);
    }
    fs::read(path)
}

pub fn write(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> io::Result<()> {
    let path = path.as_ref();
    if let Some(previous) = database::inspect(path)? {
        let mut fields: database::Fields = serde_json::from_slice(contents.as_ref())?;
        if previous
            .get("inventory")
            .is_some_and(|v| v.get("current").is_some())
            && let Some(base) = INITIAL.with_borrow(|m| m.get(path).cloned())
        {
            let ledger: Ledger = fields
                .get("inventory")
                .cloned()
                .map(serde_json::from_value)
                .transpose()?
                .unwrap_or_default();
            let current = base.effective(&ledger);
            fields.insert("inventory".into(), serde_json::json!({"current":current}));
        }
        for key in ["fleet_groups", "backyard", "game_room_push", "item_layout"] {
            if !fields.contains_key(key)
                && let Some(value) = previous.get(key)
            {
                fields.insert(key.into(), value.clone());
            }
        }
        let db = redb::Database::open(database::path(path)).map_err(io::Error::other)?;
        return database::update(&db, Some(&previous), &fields);
    }
    fs::write(path, contents)
}
