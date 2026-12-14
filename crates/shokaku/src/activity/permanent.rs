use crate::{
    network::router::{Commander, Ctx, Reply, Router},
    proto::{
        Activityinfo, Cs11202, Cs11204, Cs11206, Cs11208, Cs11214, Cs11216, Sc11201, Sc11203,
        Sc11205, Sc11207, Sc11209, Sc11215, Sc11217,
    },
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const MAX_ACTIVITIES: usize = 4096;
const MAX_VOTE_GROUPS: usize = 4096;
const MAX_FLEET_BYTES: usize = 64 * 1024;

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PermanentState {
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub imported_running: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub finished: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub running: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fleets: BTreeMap<u32, Vec<u8>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub votes: BTreeMap<u32, BTreeMap<u32, u32>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub operations: BTreeMap<u32, BTreeMap<u32, u32>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub vote_rounds: BTreeMap<u32, BTreeMap<u32, u32>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub operation_activities: BTreeMap<u32, Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boss_rush: Option<super::boss_rush::Run>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub progress: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rerun_activities: BTreeMap<u32, Vec<u8>>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub rerun_finished: BTreeSet<u32>,
    #[serde(default)]
    pub rerun_timer_id: u32,
    #[serde(default)]
    pub rerun_activity_id: u32,
}

impl PermanentState {
    pub(crate) fn import_list(
        doc: &mut crate::player::document::PlayerDocument,
        bytes: &[u8],
    ) -> Option<()> {
        if doc.activity_permanent.is_some() {
            return Some(());
        }
        let packet = crate::proto::Sc11210::decode(bytes).ok()?;
        if packet.permanent_now == [0]
            && packet.permanent_activity.is_empty()
            && packet.progress.is_empty()
            && packet.encode_to_vec() == bytes
        {
            doc.empty_permanent_list = true;
            return Some(());
        }
        let running: BTreeSet<_> = packet
            .permanent_now
            .into_iter()
            .filter(|id| *id != 0)
            .collect();
        let state = Self {
            finished: packet
                .permanent_activity
                .into_iter()
                .filter(|id| *id != 0)
                .collect(),
            imported_running: running.clone(),
            running,
            progress: packet
                .progress
                .into_iter()
                .filter(|r| r.key != 0)
                .map(|r| (r.key, r.value))
                .collect(),
            ..Default::default()
        };
        if !state.valid() {
            return None;
        }
        let canonical = state.list().encode_to_vec();
        if canonical != bytes {
            doc.login_wire_forms
                .insert(11210, crate::login::wire_form::Form::new(bytes, &canonical));
        }
        doc.activity_permanent = Some(state);
        Some(())
    }
    pub(crate) fn list(&self) -> crate::proto::Sc11210 {
        crate::proto::Sc11210 {
            permanent_activity: self.finished.iter().copied().collect(),
            permanent_now: self.running.iter().copied().collect(),
            progress: self
                .progress
                .iter()
                .map(|(&key, &value)| crate::proto::Kvdata { key, value })
                .collect(),
        }
    }
    pub fn valid(&self) -> bool {
        self.finished.len() <= MAX_ACTIVITIES
            && self.running.len() <= MAX_ACTIVITIES
            && self.finished.iter().all(|id| *id != 0)
            && self
                .running
                .iter()
                .all(|id| *id != 0 && !self.finished.contains(id))
            && self.fleets.len() <= MAX_ACTIVITIES
            && self.fleets.iter().all(|(&id, bytes)| {
                id != 0
                    && !bytes.is_empty()
                    && bytes.len() <= MAX_FLEET_BYTES
                    && crate::proto::Activityinfo::decode(bytes.as_slice())
                        .is_ok_and(|info| info.id == id)
            })
            && self.votes.len() <= MAX_ACTIVITIES
            && self.votes.iter().all(|(&id, rows)| {
                id != 0 && rows.len() <= MAX_VOTE_GROUPS && rows.keys().all(|group| *group != 0)
            })
            && self.operations.len() <= MAX_ACTIVITIES
            && self
                .operations
                .iter()
                .all(|(&id, rows)| id != 0 && rows.len() <= 256 && rows.keys().all(|cmd| *cmd != 0))
            && self.vote_rounds.len() <= MAX_ACTIVITIES
            && self.vote_rounds.iter().all(|(&id, rows)| {
                id != 0 && rows.len() <= MAX_VOTE_GROUPS && !rows.contains_key(&0)
            })
            && self.operation_activities.len() <= MAX_ACTIVITIES
            && self.operation_activities.iter().all(|(&id, bytes)| {
                id != 0
                    && bytes.len() <= MAX_FLEET_BYTES
                    && Activityinfo::decode(bytes.as_slice()).is_ok_and(|info| info.id == id)
            })
            && self.progress.len() <= MAX_ACTIVITIES
            && self.progress.keys().all(|id| *id != 0)
            && self.rerun_activities.len() <= MAX_ACTIVITIES
            && self.rerun_activities.iter().all(|(&id, bytes)| {
                id != 0
                    && !bytes.is_empty()
                    && bytes.len() <= MAX_FLEET_BYTES
                    && Activityinfo::decode(bytes.as_slice()).is_ok_and(|info| info.id == id)
            })
            && self.rerun_finished.len() <= MAX_ACTIVITIES
            && self.rerun_finished.iter().all(|id| *id != 0)
            && (self.rerun_timer_id != 0 || self.rerun_activity_id == 0)
            && (self.rerun_activity_id == 0
                || self.rerun_finished.contains(&self.rerun_activity_id))
    }
}

pub struct Operation;
pub struct EditFleet;
pub struct Start;
pub struct End;
pub struct ActivateRerun;
pub struct RecordProgress;

macro_rules! packet {
    ($name:ident, $req:ty, $res:ty, $request:literal, $response:literal) => {
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $request;
            const RESPONSE: u16 = $response;
            type Request = $req;
            type Response = $res;
        }
    };
}

packet!(Operation, Cs11202, Sc11203, 11202, 11203);
packet!(EditFleet, Cs11204, Sc11205, 11204, 11205);
packet!(Start, Cs11206, Sc11207, 11206, 11207);
packet!(End, Cs11208, Sc11209, 11208, 11209);
packet!(ActivateRerun, Cs11214, Sc11215, 11214, 11215);
packet!(RecordProgress, Cs11216, Sc11217, 11216, 11217);

fn state_mut(doc: &mut crate::player::document::PlayerDocument) -> &mut PermanentState {
    doc.activity_permanent
        .get_or_insert_with(PermanentState::default)
}

pub fn operation(ctx: &Ctx<'_>, commander: Commander, req: Cs11202) -> Option<Reply<Sc11203>> {
    crate::gm::event::operation(ctx, commander, &req)
        .or_else(|| super::operations::route(ctx, commander, req))
}

fn edit_fleet(ctx: &Ctx<'_>, commander: Commander, req: Cs11204) -> Option<Sc11205> {
    let mut ship_ids = BTreeSet::new();
    let valid_groups = req.group_list.len() <= 6
        && req.group_list.iter().all(|group| {
            group.id > 0
                && group.ship_list.len() <= 6
                && group.commanders.len() <= 2
                && group
                    .ship_list
                    .iter()
                    .all(|id| *id > 0 && ship_ids.insert(*id))
                && group.commanders.iter().all(|cat| cat.id > 0)
        });
    let snapshot = ctx.snapshot?;
    let state = ctx.player_state?;
    let owned = state.read(Some(commander.0), |doc| {
        crate::login::roster::Roster::new(snapshot, ctx.grant, doc)
            .owned_ids()
            .clone()
    })?;
    let running = state.read(Some(commander.0), |doc| {
        doc.activity_permanent
            .as_ref()
            .is_some_and(|value| value.running.contains(&req.activity_id))
    })? || snapshot
        .payload(11200)
        .and_then(|payload| crate::proto::Sc11200::decode(payload).ok())
        .is_some_and(|info| {
            info.activity_list
                .iter()
                .any(|activity| activity.id == req.activity_id)
        });
    let okay = running && valid_groups && ship_ids.iter().all(|id| owned.contains(id));
    let result = if okay {
        state
            .write(Some(commander.0), |doc| {
                let state = state_mut(doc);
                let mut fleet = state
                    .fleets
                    .get(&req.activity_id)
                    .and_then(|bytes| Activityinfo::decode(bytes.as_slice()).ok())
                    .unwrap_or(Activityinfo {
                        id: req.activity_id,
                        stop_time: 0,
                        ..Default::default()
                    });
                fleet.group_list = req.group_list.clone();
                let bytes = fleet.encode_to_vec();
                if bytes.len() > MAX_FLEET_BYTES {
                    return Err(());
                }
                state.fleets.insert(req.activity_id, bytes);
                Ok::<_, ()>(())
            })?
            .is_ok()
    } else {
        false
    };
    Some(Sc11205 {
        activity_id: req.activity_id,
        result: u32::from(!result),
    })
}

fn initialize_activity(id: u32, activity_type: u64, now: u32) -> Activityinfo {
    let mut info = Activityinfo {
        id,
        stop_time: 0,
        ..Default::default()
    };
    match activity_type {
        18 => info.data1 = Some(now),
        74 => info.data2 = Some(now),
        _ => {}
    }
    info
}

fn start(ctx: &Ctx<'_>, commander: Commander, req: Cs11206) -> Option<Reply<Sc11207>> {
    let state = ctx.player_state?;
    let Some(config) = ctx.gamedata?.permanent_activity(req.activity_id) else {
        return Some(Sc11207 { result: 1 }.into());
    };
    let group = config
        .get("activity_group")
        .and_then(|v| v.as_u64())
        .unwrap_or_default() as u32;
    if !(1..=2999).contains(&group) || ctx.gamedata?.activity_template(req.activity_id).is_none() {
        return Some(Sc11207 { result: 1 }.into());
    }
    let stored = state.write(Some(commander.0), |doc| {
        let state = state_mut(doc);
        if state.finished.contains(&req.activity_id)
            || state.running.iter().any(|id| {
                let other_group = ctx
                    .gamedata
                    .and_then(|data| data.permanent_activity(*id))
                    .and_then(|row| row.get("activity_group"))
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or_default() as u32;
                same_type(group, other_group)
            })
        {
            return Err(());
        }
        state.running.insert(req.activity_id);
        state.imported_running.remove(&req.activity_id);
        let activity_type = ctx
            .gamedata
            .and_then(|data| data.activity_template(req.activity_id))
            .and_then(|row| row.get("type"))
            .and_then(|value| value.as_u64())
            .unwrap_or_default();
        let mut info =
            initialize_activity(req.activity_id, activity_type, ctx.clock.unix_seconds());
        if let Some(bytes) = state.fleets.get(&req.activity_id)
            && let Ok(saved) = Activityinfo::decode(bytes.as_slice())
        {
            info.group_list = saved.group_list;
        }
        state.fleets.insert(req.activity_id, info.encode_to_vec());
        Ok::<_, ()>(info)
    })?;
    let Ok(info) = stored else {
        return Some(Sc11207 { result: 1 }.into());
    };
    Some(Reply::from(Sc11207 { result: 0 }).with_push(
        11201,
        &Sc11201 {
            activity_info: info,
        },
    ))
}

fn same_type(a: u32, b: u32) -> bool {
    matches!((a, b), (1..=1999, 1..=1999) | (2000..=2999, 2000..=2999))
}

fn end(ctx: &Ctx<'_>, commander: Commander, req: Cs11208) -> Option<Sc11209> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = state_mut(doc);
        if !(req.r#typ == 1 || req.r#typ == 2) || !state.running.remove(&req.activity_id) {
            return Err(());
        }
        if req.r#typ == 1 {
            state.finished.insert(req.activity_id);
        }
        Ok::<_, ()>(())
    })?;
    Some(Sc11209 {
        result: u32::from(result.is_err()),
    })
}

fn activate_rerun(ctx: &Ctx<'_>, commander: Commander, req: Cs11214) -> Option<Reply<Sc11215>> {
    let data = ctx.gamedata?;
    let now = ctx.clock.unix_seconds();
    let region = ctx
        .player_state?
        .read(Some(commander.0), |doc| doc.region.clone())?;
    let Some((timer_id, start, end)) = data
        .activity_rerun_timers()
        .filter_map(|(id, row)| {
            rerun_timer_window(row, &region).map(|(start, end)| (id, start, end))
        })
        .filter(|(_, start, end)| *start <= now && now < *end)
        .min_by_key(|(id, _, _)| *id)
    else {
        return Some(Sc11215 { result: 1 }.into());
    };
    let Some(config) = data.activity_rerun(req.activity_re_id) else {
        return Some(Sc11215 { result: 1 }.into());
    };
    let is_special = config.get("is_special").and_then(serde_json::Value::as_u64) == Some(1);
    let mut infos = Vec::new();
    let mut stops = BTreeMap::new();
    if let Some(activities) = config.get("act_id").and_then(serde_json::Value::as_array) {
        for value in activities {
            let Some(id) = value.as_u64().and_then(|id| u32::try_from(id).ok()) else {
                continue;
            };
            let stop = i64::from(end) + rerun_extra_seconds(config, id);
            if stop <= i64::from(now) || stop > i64::from(u32::MAX) {
                continue;
            }
            let Some(template) = data.activity_template(id) else {
                continue;
            };
            let activity_type = template
                .get("type")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or_default();
            let mut info = initialize_activity(id, activity_type, start);
            info.stop_time = stop as u32;
            infos.push(info);
            stops.insert(id, stop as u32);
        }
    }
    let state_result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = state_mut(doc);
        if infos.is_empty()
            || select_rerun_state(state, req.activity_re_id, timer_id, is_special).is_err()
        {
            return Err(());
        }
        for info in &infos {
            let bytes = info.encode_to_vec();
            if bytes.len() > MAX_FLEET_BYTES {
                return Err(());
            }
            state.rerun_activities.insert(info.id, bytes);
        }
        Ok::<_, ()>(())
    })?;
    let Ok(()) = state_result else {
        return Some(Sc11215 { result: 1 }.into());
    };
    let fleets = ctx.player_state?.read(Some(commander.0), |doc| {
        stops
            .keys()
            .filter_map(|id| {
                doc.activity_permanent
                    .as_ref()?
                    .fleets
                    .get(id)
                    .and_then(|bytes| Activityinfo::decode(bytes.as_slice()).ok())
                    .map(|info| (*id, info.group_list))
            })
            .collect::<BTreeMap<_, _>>()
    })?;
    let mut reply = Reply::from(Sc11215 { result: 0 });
    for mut info in infos {
        info.group_list = fleets.get(&info.id).cloned().unwrap_or_default();
        reply = reply.with_push(
            11201,
            &Sc11201 {
                activity_info: info,
            },
        );
    }
    Some(reply)
}

fn select_rerun_state(
    state: &mut PermanentState,
    activity_re_id: u32,
    timer_id: u32,
    is_special: bool,
) -> Result<(), ()> {
    if activity_re_id == 0
        || (state.rerun_timer_id == timer_id && state.rerun_activity_id != 0)
        || (state.rerun_finished.contains(&activity_re_id) && !is_special)
    {
        return Err(());
    }
    state.rerun_timer_id = timer_id;
    state.rerun_activity_id = activity_re_id;
    state.rerun_finished.insert(activity_re_id);
    Ok(())
}

fn rerun_extra_seconds(config: &serde_json::Value, activity_id: u32) -> i64 {
    config
        .get("act_time")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .find(|row| row.get(0).and_then(serde_json::Value::as_u64) == Some(u64::from(activity_id)))
        .and_then(|row| row.get(1))
        .and_then(serde_json::Value::as_i64)
        .map(|hours| hours.saturating_mul(3600))
        .unwrap_or_default()
}

fn rerun_timer_window(config: &serde_json::Value, region: &str) -> Option<(u32, u32)> {
    let timer = config.get("timer")?.as_array()?;
    Some((
        timer_timestamp(timer.get(1)?, region)?,
        timer_timestamp(timer.get(2)?, region)?,
    ))
}

pub(crate) fn timer_timestamp(value: &serde_json::Value, region: &str) -> Option<u32> {
    let parts = value.as_array()?;
    let (date, time) = if parts.first()?.is_array() {
        (
            parts.first()?.as_array()?.as_slice(),
            parts.get(1)?.as_array()?.as_slice(),
        )
    } else {
        (parts.as_slice(), &[][..])
    };
    let year = i64::try_from(date.first()?.as_u64()?).ok()?;
    let month = i64::try_from(date.get(1)?.as_u64()?).ok()?;
    let day = i64::try_from(date.get(2)?.as_u64()?).ok()?;
    let hour = i64::try_from(
        time.first()
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0),
    )
    .ok()?;
    let minute =
        i64::try_from(time.get(1).and_then(serde_json::Value::as_u64).unwrap_or(0)).ok()?;
    let second =
        i64::try_from(time.get(2).and_then(serde_json::Value::as_u64).unwrap_or(0)).ok()?;
    let adjusted_year = year - i64::from(month <= 2);
    let era = adjusted_year.div_euclid(400);
    let year_of_era = adjusted_year - era * 400;
    let adjusted_month = month + if month > 2 { -3 } else { 9 };
    let day_of_year = (153 * adjusted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146097 + day_of_era - 719468;
    let zone_offset = match region {
        "JP" | "KR" => 9 * 3600,
        "CN" | "TW" => 8 * 3600,
        "EN" => -7 * 3600,
        _ => 0,
    };
    u32::try_from(days * 86400 + hour * 3600 + minute * 60 + second - zone_offset).ok()
}

fn record_progress_state(state: &mut PermanentState, activity_id: u32, progress: u32) {
    let previous = state
        .progress
        .get(&activity_id)
        .copied()
        .unwrap_or_default();
    state.progress.insert(activity_id, previous.max(progress));
}

fn record_progress(ctx: &Ctx<'_>, commander: Commander, req: Cs11216) -> Option<Sc11217> {
    let is_boss_rush_archive = ctx
        .gamedata?
        .permanent_activity(req.act_id)
        .and_then(|row| row.get("activity_group"))
        .and_then(serde_json::Value::as_u64)
        .is_some_and(|group| (2000..=2999).contains(&group));
    let succeeded = if req.act_id == 0 || !is_boss_rush_archive {
        false
    } else {
        ctx.player_state?
            .write(Some(commander.0), |doc| {
                let state = state_mut(doc);
                record_progress_state(state, req.act_id, req.progress);
                Ok::<_, ()>(())
            })?
            .is_ok()
    };
    Some(Sc11217 {
        result: u32::from(!succeeded),
    })
}

pub fn router(router: Router) -> Router {
    router
        .authed_with_pushes::<Operation, _>(operation)
        .authed::<EditFleet, _>(edit_fleet)
        .authed_with_pushes::<Start, _>(start)
        .authed::<End, _>(end)
        .authed_with_pushes::<ActivateRerun, _>(activate_rerun)
        .authed::<RecordProgress, _>(record_progress)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permanent_state_round_trips_running_activity_and_fleet() {
        let info = Activityinfo {
            id: 7001,
            stop_time: 0,
            group_list: vec![crate::proto::Groupinfo {
                id: 1,
                ship_list: vec![1001, 1002],
                commanders: Vec::new(),
            }],
            ..Default::default()
        };
        let state = PermanentState {
            running: BTreeSet::from([7001]),
            fleets: BTreeMap::from([(7001, info.encode_to_vec())]),
            ..Default::default()
        };
        assert!(state.valid());
        let bytes = serde_json::to_vec(&state).unwrap();
        let decoded: PermanentState = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(decoded.running, BTreeSet::from([7001]));
        assert_eq!(
            Activityinfo::decode(decoded.fleets[&7001].as_slice())
                .unwrap()
                .group_list[0]
                .ship_list,
            vec![1001, 1002]
        );
    }

    #[test]
    fn permanent_start_initializes_activity_time() {
        assert_eq!(initialize_activity(1, 18, 123).data1, Some(123));
        assert_eq!(initialize_activity(2, 74, 456).data2, Some(456));
        assert_eq!(initialize_activity(3, 3, 789).data1, None);
    }

    #[test]
    fn permanent_activity_groups_only_allow_one_of_each_type() {
        assert!(same_type(1, 1999));
        assert!(same_type(2000, 2999));
        assert!(!same_type(1, 2000));
        assert!(!same_type(0, 1));
    }

    #[test]
    fn rerun_selection_persists_once_per_period_except_special() {
        let mut state = PermanentState::default();
        assert_eq!(select_rerun_state(&mut state, 7, 1, false), Ok(()));
        assert_eq!(select_rerun_state(&mut state, 8, 1, false), Err(()));
        assert_eq!(select_rerun_state(&mut state, 1, 2, true), Ok(()));
        assert_eq!(select_rerun_state(&mut state, 1, 2, true), Err(()));
        assert_eq!(state.rerun_activity_id, 1);
        assert_eq!(state.rerun_finished, BTreeSet::from([1, 7]));
        assert!(state.valid());
    }

    #[test]
    fn rerun_timer_uses_lua_date_and_time_arrays() {
        let timer = serde_json::json!([
            "timer",
            [[1970, 1, 1], [9, 0, 0]],
            [[1970, 1, 2], [1, 2, 3]]
        ]);
        assert_eq!(timer_timestamp(&timer[1], "JP"), Some(0));
        assert_eq!(timer_timestamp(&timer[2], "JP"), Some(57_723));
    }

    #[test]
    fn permanent_progress_is_monotonic_and_persistable() {
        let mut state = PermanentState::default();
        record_progress_state(&mut state, 7001, 4);
        record_progress_state(&mut state, 7001, 2);
        record_progress_state(&mut state, 7001, 8);
        assert_eq!(state.progress.get(&7001), Some(&8));
        let decoded: PermanentState =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        assert_eq!(decoded.progress, BTreeMap::from([(7001, 8)]));
        assert!(decoded.valid());
    }
}
