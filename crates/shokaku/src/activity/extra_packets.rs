use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const MAX_PAINT_GROUPS: usize = 512;
const MAX_CELLS_PER_GROUP: usize = 4096;
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityExtraState {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub coloring: BTreeMap<u64, BTreeMap<u64, u32>>,
}

pub fn valid_state(state: &ActivityExtraState) -> bool {
    state.coloring.len() <= MAX_PAINT_GROUPS
        && state.coloring.values().map(BTreeMap::len).sum::<usize>() <= MAX_PAINT_GROUPS * 16
        && state.coloring.iter().all(|(group, cells)| {
            *group != 0
                && cells.len() <= MAX_CELLS_PER_GROUP
                && cells.iter().all(|(cell, color)| *cell != 0 && *color != 0)
        })
}
