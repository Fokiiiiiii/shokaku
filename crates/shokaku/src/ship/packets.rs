use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::proto;

const MAX_BUILD_QUEUE: usize = 10;
pub const BUILDING_TIME: u32 = 1_500;
const MAX_EQUIP_SLOTS: u32 = 6;
const MAX_RETIRED_SHIPS: usize = 65_536;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildEntry {
    pub finish_time: u32,
    pub build_id: u32,
}

pub fn build_projection(
    state: &[BuildEntry],
    baseline: &[proto::Buildinfo],
    updates: &std::collections::BTreeMap<u32, u32>,
) -> Vec<proto::Buildinfo> {
    baseline
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let mut entry = entry.clone();
            if let Some(finish_time) = updates.get(&(index as u32 + 1)) {
                entry.finish_time = *finish_time;
            }
            entry
        })
        .chain(state.iter().map(|entry| proto::Buildinfo {
            time: BUILDING_TIME,
            finish_time: entry.finish_time,
            build_id: entry.build_id,
        }))
        .collect()
}

pub fn valid_state(
    equipment: &BTreeMap<u32, BTreeMap<u32, u32>>,
    retired: &BTreeSet<u32>,
    builds: &[BuildEntry],
) -> bool {
    equipment.len() <= MAX_RETIRED_SHIPS
        && equipment.iter().all(|(&ship, slots)| {
            ship != 0
                && slots.len() <= MAX_EQUIP_SLOTS as usize
                && slots.keys().all(|pos| (1..=MAX_EQUIP_SLOTS).contains(pos))
                && slots.values().all(|id| *id != 0)
        })
        && retired.len() <= MAX_RETIRED_SHIPS
        && !retired.contains(&0)
        && builds.len() <= MAX_BUILD_QUEUE
        && builds.iter().all(|b| (1..=17).contains(&b.build_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persisted_equipment_retirement_and_build_state_is_bounded() {
        assert!(valid_state(&BTreeMap::new(), &BTreeSet::new(), &[]));
        let mut equipment = BTreeMap::new();
        equipment.insert(10, BTreeMap::from([(1, 20)]));
        assert!(valid_state(&equipment, &BTreeSet::new(), &[]));
        equipment.get_mut(&10).unwrap().insert(0, 21);
        assert!(!valid_state(&equipment, &BTreeSet::new(), &[]));
        assert!(!valid_state(&BTreeMap::new(), &BTreeSet::from([0]), &[]));
    }
}
