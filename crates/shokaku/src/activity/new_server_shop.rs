use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default, Deserialize, Serialize)]
pub struct Purchases {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub counts: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub selections: BTreeMap<u32, BTreeSet<u32>>,
}

impl Purchases {
    pub fn valid(&self) -> bool {
        self.counts.len() <= 2048
            && self.selections.len() <= 2048
            && self.counts.iter().all(|(id, count)| *id > 0 && *count > 0)
            && self
                .selections
                .iter()
                .all(|(id, items)| *id > 0 && items.len() <= 256)
    }
}
