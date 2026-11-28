use crate::{
    inventory::ledger::{Drop, DropKind, Inventory},
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    proto::*,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub struct Update;
impl Packet for Update {
    const REQUEST: u16 = 20209;
    const RESPONSE: u16 = 20210;
    type Request = Cs20209;
    type Response = Sc20210;
    fn valid_payload(payload: &[u8]) -> bool {
        use crate::packet::Required;
        crate::wire::WireMessage::parse(payload).is_some_and(|wire| {
            wire.repeated(1).all(|v| {
                v.as_bytes()
                    .is_some_and(|b| crate::wire::has_fields(b, ActTaskUpdate::REQUIRED))
            })
        })
    }
}

pub struct Submit;
impl Packet for Submit {
    const REQUEST: u16 = 20205;
    const RESPONSE: u16 = 20206;
    type Request = Cs20205;
    type Response = Sc20206;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Progress {
    entries: BTreeMap<u32, BTreeMap<u32, u32>>,
    #[serde(default)]
    finished: BTreeMap<u32, Vec<u32>>,
}
impl Progress {
    pub fn valid(&self) -> bool {
        self.entries.len() <= 100_000
            && self
                .entries
                .iter()
                .all(|(id, tasks)| *id != 0 && tasks.len() <= 100_000 && !tasks.contains_key(&0))
            && self.entries.values().map(BTreeMap::len).sum::<usize>() <= 100_000
            && self.finished.len() <= 100_000
            && self
                .finished
                .iter()
                .all(|(id, tasks)| *id != 0 && tasks.len() <= 100_000 && !tasks.contains(&0))
    }

    pub(crate) fn complete(&mut self, activity: u32, task: u32) -> bool {
        let tasks = self.finished.entry(activity).or_default();
        if tasks.contains(&task) {
            return false;
        }
        tasks.push(task);
        true
    }
}
pub fn project(payload: &[u8], progress: &Progress) -> Option<Vec<u8>> {
    let mut message = Sc20201::decode(payload).ok()?;
    for activity in &mut message.info {
        if let Some(finished) = progress.finished.get(&activity.act_id) {
            for id in finished {
                if !activity.finish_ids.contains(id) {
                    activity.finish_ids.push(*id);
                }
                activity.tasks.retain(|task| task.id != *id);
            }
        }
        if let Some(entries) = progress.entries.get(&activity.act_id) {
            for task in &mut activity.tasks {
                if let Some(value) = entries.get(&task.id) {
                    task.progress = *value;
                }
            }
        }
    }
    Some(message.encode_to_vec())
}
fn apply(
    state: &mut Progress,
    base: &Sc20201,
    rows: &BTreeMap<u32, serde_json::Value>,
    updates: &[ActTaskUpdate],
) -> Result<(), ()> {
    for update in updates {
        let activity = base
            .info
            .iter()
            .find(|v| v.act_id == update.act_id)
            .ok_or(())?;
        let task = activity
            .tasks
            .iter()
            .find(|v| v.id == update.task_id)
            .ok_or(())?;
        let row = rows.get(&task.id).ok_or(())?;
        let subtype = row
            .get("sub_type")
            .and_then(|v| {
                v.as_u64()
                    .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
            })
            .unwrap_or(0);
        if !(2001..3000).contains(&subtype) || activity.finish_ids.contains(&task.id) {
            return Err(());
        }
        let entries = state.entries.entry(update.act_id).or_default();
        let previous = entries.get(&task.id).copied().unwrap_or(task.progress);
        let value = match update.mode {
            0 => update.progress,
            1 => previous.saturating_add(update.progress),
            _ => return Err(()),
        };
        entries.insert(task.id, value);
    }
    if !state.valid() {
        return Err(());
    }
    Ok(())
}
fn open_at(activities: &Sc11200, id: u32, now: u32) -> bool {
    activities
        .activity_list
        .iter()
        .any(|activity| activity.id == id && (activity.stop_time == 0 || activity.stop_time > now))
}

pub(crate) fn activity_open(ctx: &Ctx<'_>, id: u32) -> bool {
    ctx.snapshot
        .and_then(|snapshot| snapshot.payload(11200))
        .and_then(|payload| Sc11200::decode(payload).ok())
        .is_some_and(|activities| open_at(&activities, id, ctx.clock.unix_seconds()))
}

fn contains_id(value: &serde_json::Value, id: u32) -> bool {
    match value {
        serde_json::Value::Array(values) => values.iter().any(|value| contains_id(value, id)),
        serde_json::Value::Object(values) => values.values().any(|value| contains_id(value, id)),
        serde_json::Value::Number(number) => number.as_u64() == Some(u64::from(id)),
        serde_json::Value::String(text) => {
            text.parse::<u32>() == Ok(id)
                || serde_json::from_str::<serde_json::Value>(text)
                    .ok()
                    .is_some_and(|value| !value.is_string() && contains_id(&value, id))
        }
        _ => false,
    }
}

fn group_open(group: &serde_json::Value, task: u32, start: u32, now: u32, anchor: u32) -> bool {
    if !group
        .get("task_group")
        .is_some_and(|tasks| contains_id(tasks, task))
    {
        return false;
    }
    if group.get("is_ontime").and_then(|v| v.as_u64()) != Some(1) {
        return true;
    }
    let monday = i64::from(start) - (i64::from(start) - i64::from(anchor)).rem_euclid(604_800);
    let elapsed = (i64::from(now) - monday).max(0) as u64;
    let week = elapsed.div_ceil(604_800);
    group
        .get("group_mask")
        .and_then(|v| v.as_u64())
        .is_some_and(|mask| mask <= week)
}

pub(crate) fn task_open(ctx: &Ctx<'_>, activity: u32, task: u32) -> bool {
    if !activity_open(ctx, activity) {
        return false;
    }
    let Some(data) = ctx.gamedata else {
        return false;
    };
    let Some(config) = data.activity_template(activity) else {
        return false;
    };
    let Some(snapshot) = ctx.snapshot else {
        return false;
    };
    let anchor = crate::login::monday_reference(snapshot.region());
    let now = ctx.clock.unix_seconds();
    let time = config
        .get("time")
        .and_then(|v| crate::player::gamedata::value_entries_from(v.clone()).ok());
    if let Some(time) = &time
        && time.first().and_then(|v| v.as_str()) == Some("timer")
    {
        let start = time
            .get(1)
            .and_then(|v| crate::island::config::timestamp(v.clone(), anchor));
        let end = time
            .get(2)
            .and_then(|v| crate::island::config::timestamp(v.clone(), anchor));
        if start.is_some_and(|start| now < start) || end.is_some_and(|end| now >= end) {
            return false;
        }
    }
    let Some(ids) = config.get("config_data") else {
        return false;
    };
    let kind = config.get("type").and_then(|v| v.as_u64());
    if kind != Some(54) {
        return matches!(kind, Some(13 | 89 | 100 | 121 | 130 | 132)) && contains_id(ids, task);
    }
    let start = time
        .as_ref()
        .and_then(|time| time.get(1))
        .and_then(|time| crate::island::config::timestamp(time.clone(), anchor))
        .unwrap_or(0);
    crate::player::gamedata::value_entries_from(ids.clone())
        .ok()
        .is_some_and(|groups| {
            groups
                .iter()
                .filter_map(|id| id.as_u64())
                .filter_map(|id| u32::try_from(id).ok())
                .filter_map(|id| data.world_config("battlepass_task_group", id))
                .any(|group| group_open(group, task, start, ctx.clock.unix_seconds(), anchor))
        })
}

pub fn update(ctx: &Ctx<'_>, commander: Commander, request: Cs20209) -> Option<Sc20210> {
    let base = Sc20201::decode(ctx.snapshot?.payload(20201)?).ok()?;
    let data = ctx.gamedata?;
    if request
        .progressinfo
        .iter()
        .any(|update| !task_open(ctx, update.act_id, update.task_id))
    {
        return Some(Sc20210 { result: 1 });
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.activity_task_progress.clone().unwrap_or_default();
        apply(&mut state, &base, &data.tasks, &request.progressinfo)?;
        doc.activity_task_progress = Some(state);
        Ok::<_, ()>(())
    })?;
    Some(Sc20210 {
        result: u32::from(result.is_err()),
    })
}

fn task_awards(row: &serde_json::Value) -> Option<Vec<Dropinfo>> {
    let value = row.get("award_display")?.clone();
    let values = match value {
        serde_json::Value::String(value) => {
            serde_json::from_str::<serde_json::Value>(&value).ok()?
        }
        other => other,
    };
    values
        .as_array()?
        .iter()
        .map(|entry| {
            let fields = entry.as_array()?;
            Some(Dropinfo {
                r#type: u32::try_from(fields.first()?.as_u64()?).ok()?,
                id: u32::try_from(fields.get(1)?.as_u64()?).ok()?,
                number: u32::try_from(fields.get(2)?.as_u64()?).ok()?,
            })
        })
        .collect()
}

fn row_number(row: &serde_json::Value, key: &str) -> u32 {
    row.get(key)
        .and_then(|value| {
            value
                .as_u64()
                .or_else(|| value.as_str().and_then(|s| s.parse().ok()))
        })
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(0)
}

pub fn submit(ctx: &Ctx<'_>, commander: Commander, request: Cs20205) -> Option<Reply<Sc20206>> {
    let data = ctx.gamedata?;
    if request
        .task_ids
        .iter()
        .any(|&id| !task_open(ctx, request.act_id, id))
    {
        return Some(Reply::from(Sc20206 {
            result: 1,
            award_list: vec![],
        }));
    }
    let base = Sc20201::decode(ctx.snapshot?.payload(20201)?).ok()?;
    let inventory =
        Inventory::from_login(ctx.snapshot?.payload(11003)?, ctx.snapshot?.payload(15001)?)?;
    let Some(activity) = base
        .info
        .iter()
        .find(|entry| entry.act_id == request.act_id)
    else {
        return Some(Reply::from(Sc20206 {
            result: 1,
            award_list: vec![],
        }));
    };
    let mut unique = request.task_ids.clone();
    unique.sort_unstable();
    unique.dedup();
    if request.task_ids.is_empty()
        || unique.len() != request.task_ids.len()
        || request.task_ids.iter().any(|id| {
            activity.tasks.iter().all(|task| task.id != *id)
                || activity.finish_ids.contains(id)
                || !data.tasks.contains_key(id)
        })
    {
        return Some(Reply::from(Sc20206 {
            result: 1,
            award_list: vec![],
        }));
    }
    let selected: Option<Vec<_>> = request
        .task_ids
        .iter()
        .map(|id| data.tasks.get(id).and_then(task_awards))
        .collect();
    let Some(selected) = selected else {
        return Some(Reply::from(Sc20206 {
            result: 1,
            award_list: vec![],
        }));
    };
    let awards: Vec<Dropinfo> = selected.into_iter().flatten().collect();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut progress = doc.activity_task_progress.clone().unwrap_or_default();
        let mut ledger = doc.inventory.clone().unwrap_or_default();
        let mut removed = Vec::new();
        for id in &request.task_ids {
            let task = activity
                .tasks
                .iter()
                .find(|task| task.id == *id)
                .ok_or(())?;
            let current = progress
                .entries
                .get(&request.act_id)
                .and_then(|entries| entries.get(id))
                .copied()
                .unwrap_or(task.progress);
            let target = row_number(data.tasks.get(id).ok_or(())?, "target_num");
            if current < target || !progress.complete(request.act_id, *id) {
                return Err(());
            }
            removed.push(ActTask {
                id: *id,
                progress: current,
            });
        }
        let drops: Vec<_> = awards
            .iter()
            .filter(|drop| matches!(drop.r#type, 1 | 2))
            .map(|drop| Drop {
                kind: DropKind::from_lua(drop.r#type),
                id: drop.id,
                count: u64::from(drop.number),
            })
            .collect();
        ledger = inventory.grant(&ledger, &drops).map_err(|_| ())?;
        if !progress.valid() {
            return Err(());
        }
        doc.activity_task_progress = Some(progress);
        doc.inventory = Some(ledger);
        Ok::<_, ()>(removed)
    })?;
    match result {
        Ok(tasks) => Some(
            Reply::from(Sc20206 {
                result: 0,
                award_list: awards,
            })
            .with_push(
                20204,
                &Sc20204 {
                    info: vec![ActTaskList {
                        act_id: request.act_id,
                        tasks,
                    }],
                },
            ),
        ),
        Err(_) => Some(Reply::from(Sc20206 {
            result: 1,
            award_list: vec![],
        })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cruise_task_groups_follow_server_week() {
        let group = serde_json::json!({"task_group": {"1": {"1": 12, "2": 13}}, "is_ontime": 1, "group_mask": 2});
        let anchor = crate::login::monday_reference(crate::login::Region::Jp);
        assert!(!group_open(
            &group,
            12,
            anchor + 86400,
            anchor + 604800,
            anchor
        ));
        assert!(group_open(
            &group,
            12,
            anchor + 86400,
            anchor + 604801,
            anchor
        ));
        assert!(!group_open(
            &group,
            14,
            anchor + 86400,
            anchor + 604801,
            anchor
        ));
    }

    #[test]
    fn activity_task_expiry_uses_request_time() {
        let activities = Sc11200 {
            activity_list: vec![Activityinfo {
                id: 7,
                stop_time: 100,
                ..Default::default()
            }],
            hx_list: vec![],
        };
        assert!(open_at(&activities, 7, 99));
        assert!(!open_at(&activities, 7, 100));
        assert!(!open_at(&activities, 8, 99));
        let mut unlimited = activities;
        unlimited.activity_list[0].stop_time = 0;
        assert!(open_at(&unlimited, 7, u32::MAX));
    }

    #[test]
    fn activity_task_progress_persists_and_projects() {
        let base = Sc20201 {
            info: vec![ActTaskInitList {
                act_id: 7,
                tasks: vec![ActTask { id: 9, progress: 2 }],
                finish_ids: vec![],
            }],
        };
        let rows = BTreeMap::from([(9, serde_json::json!({"sub_type": 2010}))]);
        let mut state = Progress::default();
        apply(
            &mut state,
            &base,
            &rows,
            &[ActTaskUpdate {
                act_id: 7,
                task_id: 9,
                mode: 1,
                progress: 3,
            }],
        )
        .unwrap();
        let restored: Progress =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        let projected = Sc20201::decode(
            project(&base.encode_to_vec(), &restored)
                .unwrap()
                .as_slice(),
        )
        .unwrap();
        assert_eq!(projected.info[0].tasks[0].progress, 5);
    }

    #[test]
    fn quick_finished_activity_tasks_stay_claimed_after_login_projection() {
        let base = Sc20201 {
            info: vec![ActTaskInitList {
                act_id: 7,
                tasks: vec![ActTask { id: 9, progress: 2 }],
                finish_ids: vec![],
            }],
        };
        let mut state = Progress::default();
        assert!(state.complete(7, 9));
        assert!(!state.complete(7, 9));
        let restored: Progress =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        let projected = Sc20201::decode(
            project(&base.encode_to_vec(), &restored)
                .unwrap()
                .as_slice(),
        )
        .unwrap();
        assert!(projected.info[0].tasks.is_empty());
        assert_eq!(projected.info[0].finish_ids, vec![9]);
    }
}
