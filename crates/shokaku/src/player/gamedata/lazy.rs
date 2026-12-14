use super::Catalog;
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap},
    path::PathBuf,
    sync::{Arc, OnceLock},
};

type Rows = BTreeMap<u32, Value>;

#[derive(Debug)]
struct Slot {
    required: bool,
    rows: OnceLock<Option<Rows>>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct LazyTables {
    root: Arc<PathBuf>,
    slots: Arc<HashMap<&'static str, Slot>>,
}

impl LazyTables {
    pub(super) fn new(root: PathBuf, required: &[&'static str], optional: &[&'static str]) -> Self {
        let slot = |required| Slot {
            required,
            rows: OnceLock::new(),
        };
        let slots = required
            .iter()
            .map(|&name| (name, slot(true)))
            .chain(optional.iter().map(|&name| (name, slot(false))))
            .collect();
        Self {
            root: Arc::new(root),
            slots: Arc::new(slots),
        }
    }

    pub(crate) fn get(&self, name: &str) -> Option<&Rows> {
        let slot = self.slots.get(name)?;
        slot.rows
            .get_or_init(|| self.read(name, slot.required))
            .as_ref()
    }

    fn read(&self, name: &str, required: bool) -> Option<Rows> {
        let catalog = Catalog::new(&self.root);
        if !required && !catalog.path(name).is_file() {
            return None;
        }
        match catalog.values(name) {
            Ok(rows) => Some(rows),
            Err(error) => {
                eprintln!("gamedata: {name}: {error}");
                required.then(Rows::new)
            }
        }
    }
}
