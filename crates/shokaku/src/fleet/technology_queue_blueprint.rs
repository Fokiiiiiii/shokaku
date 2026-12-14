use crate::{
    fleet::technology_research::{
        catchup_activity, catchup_bucket, next_offers, refresh_list, seed_catchup, settle_rewards,
    },
    inventory::ledger::Inventory,
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{
        Cs63011, Cs63013, Cs63015, Cs63200, Sc63012, Sc63014, Sc63016, Sc63201, Technologyinfo,
    },
};
use prost::Message;
use serde::{Deserialize, Serialize};

const INVALID: u32 = 1;
const RESEARCH_POOL_ID: u32 = 2;
const QUEUE_LIMIT: usize = 5;
const BLUEPRINT_COLD_TIME_SECONDS: u32 = 86_400;

pub struct SelectCatchupTarget;
impl Packet for SelectCatchupTarget {
    const REQUEST: u16 = 63011;
    const RESPONSE: u16 = 63012;
    type Request = Cs63011;
    type Response = Sc63012;
}

pub struct JoinResearchQueue;
impl Packet for JoinResearchQueue {
    const REQUEST: u16 = 63013;
    const RESPONSE: u16 = 63014;
    type Request = Cs63013;
    type Response = Sc63014;
}

pub struct FinishResearchQueue;
impl Packet for FinishResearchQueue {
    const REQUEST: u16 = 63015;
    const RESPONSE: u16 = 63016;
    type Request = Cs63015;
    type Response = Sc63016;
}

pub struct StartBlueprintDevelopment;
impl Packet for StartBlueprintDevelopment {
    const REQUEST: u16 = 63200;
    const RESPONSE: u16 = 63201;
    type Request = Cs63200;
    type Response = Sc63201;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchQueueEntry {
    pub id: u32,
    pub finish_time: u32,
}

pub fn select_catchup_target(ctx: &Ctx<'_>, commander: Commander, req: Cs63011) -> Option<Sc63012> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.technology_research.get_or_insert_with(Default::default);
        seed_catchup(state, ctx.snapshot);
        if req.target != 0 {
            let data = ctx.gamedata.ok_or(())?;
            let (group, cap) = catchup_bucket(data, req.version, req.target).ok_or(())?;
            if data.blueprint_strengthen_item(req.target).is_none()
                || state
                    .catchup_counts
                    .get(&req.version)
                    .and_then(|counts| counts.get(&group))
                    .copied()
                    .unwrap_or(0)
                    >= cap
            {
                return Err(());
            }
            state.catchup_counts.entry(req.version).or_default();
        }
        state.catchup_version = if req.target == 0 { 0 } else { req.version };
        state.catchup_target = req.target;
        Ok(())
    })?;
    Some(Sc63012 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

pub fn join_research_queue(ctx: &Ctx<'_>, commander: Commander, req: Cs63013) -> Option<Sc63014> {
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.technology_research.get_or_insert_with(Default::default);
        if req.refresh_id != RESEARCH_POOL_ID
            || state.tech_id != req.tech_id
            || state.refresh_id != req.refresh_id
            || state.finish_time <= now
            || state.queue.len() >= QUEUE_LIMIT
        {
            return Err(());
        }
        state.queue.push(ResearchQueueEntry {
            id: req.tech_id,
            finish_time: state.finish_time,
        });
        state.tech_id = 0;
        state.refresh_id = 0;
        state.finish_time = 0;
        next_offers(state, now, ctx.gamedata);
        Ok(refresh_list(state))
    })?;
    Some(match result {
        Ok(refresh_list) => Sc63014 {
            result: 0,
            refresh_list,
        },
        Err(_) => Sc63014 {
            result: INVALID,
            refresh_list: Vec::new(),
        },
    })
}

pub fn finish_research_queue(
    ctx: &Ctx<'_>,
    commander: Commander,
    _req: Cs63015,
) -> Option<Sc63016> {
    let now = ctx.clock.unix_seconds();
    let snapshot = ctx.snapshot?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.technology_research.get_or_insert_with(Default::default);
        let ready = state
            .queue
            .iter()
            .take_while(|entry| entry.finish_time <= now)
            .count();
        let active_ready = state.tech_id != 0 && state.finish_time <= now;
        if ready == 0 && !active_ready {
            return Err(());
        }
        let inventory = Inventory::starting(snapshot).ok_or(())?;
        let ledger = doc.inventory.get_or_insert_with(Default::default);
        let mut completed: Vec<_> = state.queue.drain(..ready).collect();
        if active_ready {
            completed.push(ResearchQueueEntry {
                id: state.tech_id,
                finish_time: state.finish_time,
            });
            completed.sort_by_key(|entry| entry.finish_time);
            state.tech_id = 0;
            state.refresh_id = 0;
            state.finish_time = 0;
        }
        seed_catchup(state, Some(snapshot));
        let data = ctx.gamedata.ok_or(())?;
        let event = catchup_activity(data, now, &doc.region, snapshot);
        completed
            .into_iter()
            .map(|entry| {
                settle_rewards(
                    state,
                    data,
                    &inventory,
                    ledger,
                    entry.id,
                    entry.finish_time,
                    event.as_ref(),
                )
            })
            .collect::<Result<Vec<_>, _>>()
    })?;
    Some(match result {
        Ok(drops) => Sc63016 { result: 0, drops },
        Err(_) => Sc63016 {
            result: INVALID,
            drops: Vec::new(),
        },
    })
}

pub fn start_blueprint_development(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: Cs63200,
) -> Option<Sc63201> {
    let now = ctx.clock.unix_seconds();
    let valid_blueprint = ctx.gamedata.is_some_and(|data| {
        data.ship_group(req.blueprint_id).is_some() && data.is_blueprint(req.blueprint_id)
    });
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if !valid_blueprint {
            return Err(());
        }
        let state = doc.technology_research.get_or_insert_with(Default::default);
        state.migrate_blueprint_ship();
        if state.blueprint_id != 0
            || state.blueprint_cold_time > now
            || state.unlocked(req.blueprint_id)
        {
            return Err(());
        }
        state.blueprint_id = req.blueprint_id;
        state.blueprint_started_at = now;
        state.blueprint_paused.remove(&req.blueprint_id);
        state.blueprint_cold_time = now.saturating_add(BLUEPRINT_COLD_TIME_SECONDS);
        Ok(())
    })?;
    Some(Sc63201 {
        result: if result.is_ok() { 0 } else { INVALID },
        time: if result.is_ok() { now } else { 0 },
    })
}

pub fn queue_projection(
    state: &crate::fleet::technology_start::TechnologyResearchState,
) -> Vec<Technologyinfo> {
    state
        .queue
        .iter()
        .map(|entry| Technologyinfo {
            id: entry.id,
            time: entry.finish_time,
        })
        .collect()
}

pub fn catchup_projection(
    state: &crate::fleet::technology_start::TechnologyResearchState,
) -> crate::proto::Technologycatchup {
    crate::proto::Technologycatchup {
        version: state.catchup_version,
        target: state.catchup_target,
        pursuings: {
            let mut counts = state.catchup_counts.clone();
            if state.catchup_version != 0 {
                counts.entry(state.catchup_version).or_default();
            }
            counts
                .iter()
                .map(|(&version, counts)| crate::proto::Techpursuing {
                    version,
                    number: counts.get(&0).copied().unwrap_or(0),
                    dr_numbers: counts
                        .iter()
                        .filter(|&(&id, _)| id != 0)
                        .map(|(&id, &number)| crate::proto::DrNumber { id, number })
                        .collect(),
                })
                .collect()
        },
    }
}

pub fn blueprint_projection(
    state: &crate::fleet::technology_start::TechnologyResearchState,
) -> Option<crate::proto::Bluprintinfo> {
    (state.blueprint_id != 0).then_some(crate::proto::Bluprintinfo {
        id: state.blueprint_id,
        ship_id: state
            .active_ship_id
            .or_else(|| {
                state
                    .blueprint_ship
                    .as_ref()
                    .and_then(|bytes| crate::proto::Shipinfo::decode(bytes.as_slice()).ok())
                    .map(|ship| ship.id)
            })
            .unwrap_or(0),
        start_time: state.blueprint_started_at,
        blue_print_level: state.blueprint_level,
        exp: state.blueprint_exp,
        start_duration: Some(0),
    })
}

pub(crate) fn project_blueprints(
    packet: &mut crate::proto::Sc63100,
    state: &crate::fleet::technology_start::TechnologyResearchState,
    rows: &std::collections::BTreeMap<u32, crate::ship::rows::Row>,
) {
    use crate::proto::{Bluprintinfo, Shipinfo};
    let active = blueprint_projection(state).into_iter();
    let unlocked = state
        .unlocked_rows(rows)
        .into_iter()
        .filter_map(|(id, bytes)| {
            let ship = Shipinfo::decode(bytes.as_slice()).ok()?;
            let strength = ship.strength_list.first();
            Some(Bluprintinfo {
                id,
                ship_id: ship.id,
                blue_print_level: strength.map_or(0, |row| row.id),
                exp: strength.map_or(0, |row| row.exp),
                ..Default::default()
            })
        });
    let paused = state
        .blueprint_paused
        .iter()
        .map(|(&id, &duration)| Bluprintinfo {
            id,
            start_duration: Some(duration),
            ..Default::default()
        });
    for row in paused.chain(active).chain(unlocked) {
        if let Some(existing) = packet.blueprint_list.iter_mut().find(|r| r.id == row.id) {
            *existing = row;
        } else {
            packet.blueprint_list.push(row);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fleet::technology_start::TechnologyResearchState;

    #[test]
    fn queue_and_blueprint_projections_keep_saved_state() {
        let state = TechnologyResearchState {
            queue: vec![ResearchQueueEntry {
                id: 23,
                finish_time: 500,
            }],
            catchup_version: 4,
            catchup_target: 29901,
            blueprint_id: 900302,
            blueprint_started_at: 100,
            ..Default::default()
        };
        assert_eq!(queue_projection(&state)[0].id, 23);
        assert_eq!(catchup_projection(&state).version, 4);
        assert_eq!(blueprint_projection(&state).unwrap().start_time, 100);
    }
}
