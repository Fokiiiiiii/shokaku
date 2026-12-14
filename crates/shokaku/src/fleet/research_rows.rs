use crate::{
    player::document::PlayerDocument,
    proto::{Bluprintinfo, Sc63000, Sc63100, Technologycatchup, Technologyinfo, Technologyrefresh},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Serialize, Deserialize)]
pub struct ResearchRows {
    pools: Vec<(u32, u32, Vec<u32>)>,
    catchup: Option<Vec<u8>>,
    blueprint_order: Vec<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    extra_plans: BTreeMap<usize, Vec<u8>>,
    blueprints: BTreeMap<u32, Vec<u8>>,
    initial: Option<Initial>,
}
#[derive(Clone, Serialize, Deserialize)]
struct Initial {
    times: Vec<Vec<u32>>,
    flag: u32,
    queue: Vec<(u32, u32)>,
    cold: u32,
    strengthen: u32,
    ur: u32,
}
impl PlayerDocument {
    pub(crate) fn import_research_rows(&mut self, pools: &[u8], blueprints: &[u8]) -> Option<()> {
        let research = Sc63000::decode(pools).ok()?;
        let plans = Sc63100::decode(blueprints).ok()?;
        if research.encode_to_vec() != pools || plans.encode_to_vec() != blueprints {
            return None;
        }
        let mut records = BTreeMap::new();
        let mut order = Vec::new();
        let mut extra_plans = BTreeMap::new();
        for p in plans.blueprint_list {
            if let std::collections::btree_map::Entry::Vacant(e) = records.entry(p.id) {
                e.insert(p.encode_to_vec());
            } else {
                extra_plans.insert(order.len(), p.encode_to_vec());
            }
            order.push(p.id);
        }
        let mut groups = Vec::new();
        let mut times = Vec::new();
        for pool in research.refresh_list {
            times.push(pool.technologys.iter().map(|o| o.time).collect());
            groups.push((
                pool.id,
                pool.target,
                pool.technologys.into_iter().map(|o| o.id).collect(),
            ));
        }
        self.research_rows = Some(ResearchRows {
            pools: groups,
            catchup: Some(research.catchup.encode_to_vec()),
            blueprint_order: order,
            extra_plans,
            blueprints: records,
            initial: Some(Initial {
                times,
                flag: research.refresh_flag,
                queue: research.queue.into_iter().map(|q| (q.id, q.time)).collect(),
                cold: plans.cold_time,
                strengthen: plans.daily_catchup_strengthen,
                ur: plans.daily_catchup_strengthen_ur,
            }),
        });
        self.take_research_fields();
        Some(())
    }
    pub(crate) fn take_research_fields(&mut self) {
        let (Some(rows), Some(state)) = (&mut self.research_rows, &mut self.technology_research)
        else {
            return;
        };
        rows.initial = None;
        let mut first = true;
        for (id, target, offers) in &mut rows.pools {
            if *id == super::technology_research::RESEARCH_POOL_ID {
                *target = 0;
                if first && !state.offers.is_empty() {
                    offers.clear();
                }
                first = false;
            }
        }
        if state.catchup_selected || state.catchup_version != 0 {
            if !state.catchup_selected
                && let Some(info) = rows
                    .catchup
                    .as_deref()
                    .and_then(|b| Technologycatchup::decode(b).ok())
            {
                super::technology_research::import_catchup(state, info);
                state.catchup_selected = true;
            }
            rows.catchup = None;
        }
        rows.blueprints.retain(|id, _| {
            *id != state.blueprint_id
                && !state.blueprint_paused.contains_key(id)
                && !state.unlocked(*id)
        });
    }
    pub(crate) fn research_packet(&self, now: u32) -> Option<Vec<u8>> {
        let rows = self.research_rows.as_ref()?;
        let mut packet = Sc63000 {
            refresh_list: rows
                .pools
                .iter()
                .enumerate()
                .map(|(index, (id, target, offers))| Technologyrefresh {
                    id: *id,
                    target: *target,
                    technologys: offers
                        .iter()
                        .enumerate()
                        .map(|(i, &id)| Technologyinfo {
                            id,
                            time: rows.initial.as_ref().map_or(0, |p| p.times[index][i]),
                        })
                        .collect(),
                })
                .collect(),
            ..Default::default()
        };
        if let Some(bytes) = &rows.catchup {
            packet.catchup = Technologycatchup::decode(bytes.as_slice()).ok()?;
        }
        if let Some(state) = &self.technology_research {
            packet.queue = super::technology_queue_blueprint::queue_projection(state);
            if rows.catchup.is_none() {
                packet.catchup = super::technology_queue_blueprint::catchup_projection(state);
            }
            super::technology_research::project_research(&mut packet, state, now);
        } else if let Some(initial) = &rows.initial {
            packet.queue = initial
                .queue
                .iter()
                .map(|&(id, time)| Technologyinfo { id, time })
                .collect();
            packet.refresh_flag = initial.flag;
        }
        Some(packet.encode_to_vec())
    }
    pub(crate) fn blueprint_packet(&self, now: u32) -> Option<Vec<u8>> {
        let rows = self.research_rows.as_ref()?;
        let mut packet = Sc63100::default();
        if let Some(state) = &self.technology_research {
            super::technology_queue_blueprint::project_blueprints(
                &mut packet,
                state,
                &self.ship_rows,
            );
            packet.cold_time = state.blueprint_cold_time;
            if state.blueprint_pursued_day == now.saturating_add(8 * 3600) / 86400 {
                packet.daily_catchup_strengthen = state.blueprint_pursued_count;
                packet.daily_catchup_strengthen_ur = state.blueprint_pursued_ur_count;
            }
        } else if let Some(initial) = &rows.initial {
            packet.cold_time = initial.cold;
            packet.daily_catchup_strengthen = initial.strengthen;
            packet.daily_catchup_strengthen_ur = initial.ur;
        }
        let generated = std::mem::take(&mut packet.blueprint_list);
        let mut by_id: BTreeMap<_, _> = generated.iter().map(|r| (r.id, r)).collect();
        for (i, id) in rows.blueprint_order.iter().enumerate() {
            if let Some(body) = rows.extra_plans.get(&i) {
                packet
                    .blueprint_list
                    .push(Bluprintinfo::decode(body.as_slice()).ok()?);
                continue;
            }
            if let Some(current) = by_id.remove(id) {
                packet.blueprint_list.push(current.clone());
            } else if let Some(bytes) = rows.blueprints.get(id) {
                packet
                    .blueprint_list
                    .push(Bluprintinfo::decode(bytes.as_slice()).ok()?);
            }
        }
        packet.blueprint_list.extend(
            generated
                .iter()
                .filter(|r| by_id.contains_key(&r.id))
                .cloned(),
        );
        Some(packet.encode_to_vec())
    }
}
