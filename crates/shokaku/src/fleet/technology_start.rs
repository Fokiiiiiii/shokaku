use crate::inventory::ledger::{Cost, DropKind, Inventory};
use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs63001, Sc63002},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const INVALID: u32 = 1;
const RESEARCH_DURATION_SECONDS: u32 = 21_600;

pub struct StartResearch;

impl Packet for StartResearch {
    const REQUEST: u16 = 63001;
    const RESPONSE: u16 = 63002;
    type Request = Cs63001;
    type Response = Sc63002;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechnologyResearchState {
    pub tech_id: u32,
    pub refresh_id: u32,
    pub finish_time: u32,
    #[serde(default)]
    pub focus: u32,
    #[serde(default)]
    pub refreshed_day: u32,
    #[serde(default)]
    pub candidate_cursor: u32,
    #[serde(default)]
    pub offers: Vec<u32>,
    #[serde(default)]
    pub queue: Vec<crate::fleet::technology_queue_blueprint::ResearchQueueEntry>,
    #[serde(default)]
    pub catchup_version: u32,
    #[serde(default)]
    pub catchup_target: u32,
    #[serde(default)]
    pub catchup_selected: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub catchup_counts: BTreeMap<u32, BTreeMap<u32, u32>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub catchup_activity_counts: BTreeMap<u32, u32>,
    #[serde(default)]
    pub blueprint_id: u32,
    #[serde(default)]
    pub blueprint_started_at: u32,
    #[serde(default)]
    pub blueprint_cold_time: u32,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub blueprint_paused: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blueprint_ship: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_ship_id: Option<u32>,
    #[serde(default)]
    pub blueprint_level: u32,
    #[serde(default)]
    pub blueprint_exp: u32,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub unlocked_blueprint_ships: std::collections::BTreeMap<u32, Vec<u8>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub blueprint_ids: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub task_progress: BTreeMap<u32, u32>,
    #[serde(default)]
    pub blueprint_pursued_count: u32,
    #[serde(default)]
    pub blueprint_pursued_ur_count: u32,
    #[serde(default)]
    pub blueprint_pursued_day: u32,
}

impl TechnologyResearchState {
    pub(crate) fn has_active_ship(&self) -> bool {
        self.active_ship_id.is_some() || self.blueprint_ship.is_some()
    }
    pub(crate) fn unlocked(&self, group: u32) -> bool {
        self.blueprint_ids.contains_key(&group)
            || self.unlocked_blueprint_ships.contains_key(&group)
    }

    pub(crate) fn unlocked_rows<'a>(
        &'a self,
        rows: &'a BTreeMap<u32, crate::ship::rows::Row>,
    ) -> BTreeMap<u32, &'a Vec<u8>> {
        self.unlocked_blueprint_ships
            .iter()
            .map(|(&id, b)| (id, b))
            .chain(
                self.blueprint_ids
                    .iter()
                    .filter_map(|(&group, id)| Some((group, &rows.get(id)?.body))),
            )
            .collect()
    }
    pub(crate) fn blueprint_ships(&self) -> impl Iterator<Item = &Vec<u8>> {
        self.blueprint_ship
            .iter()
            .chain(self.unlocked_blueprint_ships.values())
    }

    pub(crate) fn migrate_blueprint_ship(&mut self) {
        if let Some(id) = self.active_ship_id.take() {
            self.blueprint_ids.entry(self.blueprint_id).or_insert(id);
            self.blueprint_id = 0;
            self.blueprint_started_at = 0;
            self.blueprint_level = 0;
            self.blueprint_exp = 0;
        }
        if let Some(bytes) = self.blueprint_ship.take() {
            self.unlocked_blueprint_ships
                .entry(self.blueprint_id)
                .or_insert(bytes);
            self.blueprint_id = 0;
            self.blueprint_started_at = 0;
            self.blueprint_level = 0;
            self.blueprint_exp = 0;
        }
    }

    pub fn valid(&self) -> bool {
        ((self.tech_id == 0 && self.refresh_id == 0 && self.finish_time == 0)
            || (self.tech_id != 0 && self.refresh_id != 0 && self.finish_time != 0))
            && self.offers.len() <= 5
            && self.offers.iter().all(|id| *id != 0)
            && self.queue.len() <= 5
            && self.queue.iter().all(|entry| entry.id != 0)
            && ((self.catchup_version == 0 && self.catchup_target == 0)
                || (self.catchup_version != 0 && self.catchup_target != 0))
            && ((self.blueprint_id == 0 && self.blueprint_started_at == 0)
                || self.blueprint_id != 0)
            && self
                .blueprint_ship
                .as_ref()
                .is_none_or(|ship| ship.len() <= 131_072)
            && self.unlocked_blueprint_ships.len() + self.blueprint_ids.len() <= 300
            && self
                .unlocked_blueprint_ships
                .values()
                .all(|ship| ship.len() <= 131_072)
            && self.task_progress.len() <= 1000
            && self.task_progress.iter().all(|(id, _)| *id != 0)
    }
}

pub fn start(ctx: &Ctx<'_>, commander: Commander, req: Cs63001) -> Option<Sc63002> {
    let state = ctx.player_state?;
    let now = ctx.clock.unix_seconds();
    if req.tech_id == 0 || req.refresh_id == 0 {
        return Some(Sc63002 {
            result: INVALID,
            time: 0,
        });
    }
    let rows = ctx
        .gamedata
        .and_then(|data| data.world_table("technology_data_template"));
    if rows.is_some_and(|rows| !rows.is_empty() && !rows.contains_key(&req.tech_id)) {
        return Some(Sc63002 {
            result: INVALID,
            time: 0,
        });
    }
    let config = rows.and_then(|rows| rows.get(&req.tech_id));
    let (duration, costs) = config
        .map(research_costs)
        .unwrap_or((RESEARCH_DURATION_SECONDS, Vec::new()));
    let inventory = ctx.snapshot.and_then(Inventory::starting);
    let result = state.write(Some(commander.0), |doc| {
        if doc
            .technology_research
            .as_ref()
            .is_some_and(|research| research.tech_id != 0)
        {
            return Err(());
        }
        let mut research = doc.technology_research.take().unwrap_or_default();
        if !research.offers.is_empty()
            && (req.refresh_id != 2 || !research.offers.contains(&req.tech_id))
        {
            return Err(());
        }
        if !costs.is_empty() {
            let ledger = doc.inventory.get_or_insert_with(Default::default);
            *ledger = inventory
                .as_ref()
                .ok_or(())?
                .spend(ledger, &costs)
                .map_err(|_| ())?;
        }
        research.tech_id = req.tech_id;
        research.refresh_id = req.refresh_id;
        let finish_time = research
            .queue
            .iter()
            .map(|entry| entry.finish_time)
            .max()
            .unwrap_or(now)
            .max(now)
            .saturating_add(duration);
        research.finish_time = finish_time;
        doc.technology_research = Some(research);
        Ok(finish_time)
    })?;
    Some(Sc63002 {
        result: if result.is_ok() { 0 } else { INVALID },
        time: result.unwrap_or(0),
    })
}

fn research_costs(row: &serde_json::Value) -> (u32, Vec<Cost>) {
    let duration = row
        .get("time")
        .and_then(serde_json::Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(RESEARCH_DURATION_SECONDS);
    let entries: Vec<&serde_json::Value> = match row.get("consume") {
        Some(serde_json::Value::Array(entries)) => entries.iter().collect(),
        Some(serde_json::Value::Object(entries)) => entries.values().collect(),
        _ => Vec::new(),
    };
    let costs = entries
        .into_iter()
        .filter_map(|entry| {
            let field = |index: usize| {
                entry
                    .as_array()
                    .and_then(|v| v.get(index))
                    .or_else(|| {
                        entry
                            .as_object()
                            .and_then(|v| v.get(&(index + 1).to_string()))
                    })
                    .and_then(serde_json::Value::as_u64)
            };
            Some(Cost {
                kind: DropKind::from_lua(u32::try_from(field(0)?).ok()?),
                id: u32::try_from(field(1)?).ok()?,
                count: field(2)?,
            })
        })
        .collect();
    (duration, costs)
}

#[cfg(test)]
mod config_tests {
    use super::*;
    #[test]
    fn research_start_uses_configured_duration_and_cost() {
        let row = serde_json::json!({"time": 7200, "consume": {"1": {"1": 2, "2": 15001, "3": 3}}});
        let (duration, costs) = research_costs(&row);
        assert_eq!(duration, 7200);
        assert_eq!(
            costs,
            vec![Cost {
                kind: DropKind::Item,
                id: 15001,
                count: 3
            }]
        );
    }
}
