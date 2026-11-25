use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartedCommission {
    pub finish_time: u32,
    pub ship_id_list: Vec<u32>,
}

pub fn valid(state: &BTreeMap<u32, StartedCommission>) -> bool {
    state.len() <= 1024
        && state.iter().all(|(id, event)| {
            *id != 0
                && event.finish_time != 0
                && !event.ship_id_list.is_empty()
                && event.ship_id_list.len() <= 6
                && event.ship_id_list.iter().all(|ship| *ship != 0)
        })
}
