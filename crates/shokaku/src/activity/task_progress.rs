use crate::{
    inventory::ledger::{Drop, DropKind, Inventory},
    login::snapshot::Snapshot,
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::gamedata::GameData,
    proto::*,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    record: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    order: Option<Vec<(u32, Vec<u32>)>>,
    entries: BTreeMap<u32, BTreeMap<u32, u32>>,
    #[serde(default)]
    finished: BTreeMap<u32, Vec<u32>>,
}
impl Progress {
    pub(crate) fn imported(&self) -> bool {
        self.order.is_some() || self.record.is_some()
    }
    pub(crate) fn import(&mut self, bytes: &[u8]) -> Option<()> {
        let packet = Sc20201::decode(bytes).ok()?;
        if packet.encode_to_vec() != bytes {
            return self.import_record(bytes);
        }
        let mut next = self.clone();
        let mut order = Vec::new();
        let mut activities = BTreeSet::new();
        for activity in packet.info {
            if !activities.insert(activity.act_id) || activity.act_id == 0 {
                return self.import_record(bytes);
            }
            let mut done = activity.finish_ids;
            for id in next.finished.remove(&activity.act_id).unwrap_or_default() {
                if !done.contains(&id) {
                    done.push(id);
                }
            }
            let entries = next.entries.entry(activity.act_id).or_default();
            let mut ids = Vec::new();
            let mut unique = BTreeSet::new();
            for task in activity.tasks {
                if !unique.insert(task.id) {
                    return self.import_record(bytes);
                }
                if !done.contains(&task.id) {
                    ids.push(task.id);
                    entries.entry(task.id).or_insert(task.progress);
                }
            }
            next.finished.insert(activity.act_id, done);
            order.push((activity.act_id, ids));
        }
        next.order = Some(order);
        if !next.valid() {
            return self.import_record(bytes);
        }
        *self = next;
        Some(())
    }

    fn import_record(&mut self, bytes: &[u8]) -> Option<()> {
        let mut packet = Sc20201::decode(bytes).ok()?;
        let changed = !self.entries.is_empty() || !self.finished.is_empty();
        project_progress(&mut packet, self);
        self.take_record_values(&packet);
        self.order = None;
        self.record = Some(if changed {
            packet.encode_to_vec()
        } else {
            bytes.to_vec()
        });
        Some(())
    }
    fn take_record_values(&mut self, packet: &Sc20201) {
        for row in &packet.info {
            self.finished.remove(&row.act_id);
            if let Some(tasks) = self.entries.get_mut(&row.act_id) {
                for t in &row.tasks {
                    tasks.remove(&t.id);
                }
            }
        }
        self.entries.retain(|_, v| !v.is_empty());
    }
    pub(crate) fn wire_packet(&self) -> Option<Vec<u8>> {
        self.record
            .clone()
            .or_else(|| Some(self.packet()?.encode_to_vec()))
    }
    pub(crate) fn packet(&self) -> Option<Sc20201> {
        if let Some(bytes) = &self.record {
            return Sc20201::decode(bytes.as_slice()).ok();
        }

        let info = self
            .order
            .as_ref()?
            .iter()
            .map(|(act_id, ids)| {
                let tasks = ids
                    .iter()
                    .map(|&id| {
                        Some(ActTask {
                            id,
                            progress: *self.entries.get(act_id)?.get(&id)?,
                        })
                    })
                    .collect::<Option<_>>()?;
                Some(ActTaskInitList {
                    act_id: *act_id,
                    tasks,
                    finish_ids: self.finished.get(act_id).cloned().unwrap_or_default(),
                })
            })
            .collect::<Option<_>>()?;
        Some(Sc20201 { info })
    }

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
        if let Some(bytes) = &mut self.record {
            let Ok(mut packet) = Sc20201::decode(bytes.as_slice()) else {
                return false;
            };
            let mut found = false;
            for row in packet.info.iter_mut().filter(|r| r.act_id == activity) {
                if row.finish_ids.contains(&task) {
                    return false;
                }
                row.finish_ids.push(task);
                row.tasks.retain(|t| t.id != task);
                found = true;
            }
            if found {
                *bytes = packet.encode_to_vec();
                return true;
            }
        }
        let tasks = self.finished.entry(activity).or_default();
        if tasks.contains(&task) {
            return false;
        }
        tasks.push(task);
        if let Some(order) = &mut self.order
            && let Some((_, ids)) = order.iter_mut().find(|(id, _)| *id == activity)
        {
            ids.retain(|id| *id != task);
        }
        true
    }
}
pub fn project(payload: &[u8], progress: &Progress) -> Option<Vec<u8>> {
    let mut message = Sc20201::decode(payload).ok()?;
    project_progress(&mut message, progress);
    Some(message.encode_to_vec())
}

fn project_progress(message: &mut Sc20201, progress: &Progress) {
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
}

pub(crate) fn login_tasks(
    snapshot: &Snapshot,
    data: &GameData,
    now: u32,
    doc: &crate::player::document::PlayerDocument,
) -> Option<Vec<u8>> {
    let progress = doc.activity_task_progress.as_ref();
    let mut tasks = base_tasks(snapshot, data, now, doc)?;
    if let Some(progress) = progress.filter(|p| !p.imported()) {
        project_progress(&mut tasks, progress);
    }
    Some(tasks.encode_to_vec())
}

pub(crate) fn login_delta(payload: &[u8], initial: &[u8], data: &GameData) -> Option<Vec<u8>> {
    let initial = Sc20201::decode(initial).ok()?;
    let mut delta = crate::wire::WireMessage::parse(payload)?;
    let before = delta.fields.len();
    delta.fields.retain(|field| {
        let Some(row) = (field.tag == 1)
            .then(|| ActTaskList::decode(field.value.as_bytes()?).ok())
            .flatten()
        else {
            return true;
        };
        !is_cruise(data, row.act_id)
            || initial.info.iter().any(|activity| {
                activity.act_id == row.act_id
                    && row.tasks.iter().all(|task| activity.tasks.contains(task))
            })
    });
    Some(if delta.fields.len() == before {
        payload.to_vec()
    } else {
        delta.encode()
    })
}

fn base_tasks(
    snapshot: &Snapshot,
    data: &GameData,
    now: u32,
    doc: &crate::player::document::PlayerDocument,
) -> Option<Sc20201> {
    let current = doc.activity_task_progress.as_ref().filter(|p| p.imported());
    let mut tasks = match current {
        Some(state) => state.packet()?,
        None => Sc20201::decode(snapshot.payload(20201)?).ok()?,
    };
    let stored = doc.activity_packet();
    let activities =
        Sc11200::decode(stored.as_deref().or_else(|| snapshot.payload(11200))?).ok()?;
    let anchor = crate::login::monday_reference(snapshot.region());
    for activity in activities.activity_list {
        if activity.stop_time != 0 && activity.stop_time <= now {
            continue;
        }
        let Some(config) = data.activity_template(activity.id) else {
            continue;
        };
        if row_number(config, "type") != 54 {
            continue;
        }
        let (start, end) = activity_window(config, anchor);
        if start.is_some_and(|start| now < start) || end.is_some_and(|end| now >= end) {
            continue;
        }
        let mut ids = BTreeSet::new();
        for group in cruise_groups(data, config) {
            if group_available(group, start.unwrap_or(0), now, anchor)
                && let Some(tasks) = group.get("task_group")
            {
                collect_ids(tasks, &mut ids);
            }
        }
        ids.retain(|id| data.tasks.contains_key(id));
        if ids.is_empty() {
            continue;
        }
        let index = tasks
            .info
            .iter()
            .position(|entry| entry.act_id == activity.id);
        let entry = if let Some(index) = index {
            &mut tasks.info[index]
        } else {
            tasks.info.push(ActTaskInitList {
                act_id: activity.id,
                finish_ids: current
                    .and_then(|p| p.finished.get(&activity.id))
                    .cloned()
                    .unwrap_or_default(),
                ..Default::default()
            });
            tasks.info.last_mut()?
        };
        for id in entry
            .finish_ids
            .iter()
            .copied()
            .chain(entry.tasks.iter().map(|task| task.id))
        {
            ids.remove(&id);
        }
        entry.tasks.extend(ids.into_iter().map(|id| {
            ActTask {
                id,
                progress: current
                    .and_then(|p| p.entries.get(&activity.id)?.get(&id))
                    .copied()
                    .unwrap_or(0),
            }
        }));
    }
    Some(tasks)
}

pub(super) fn available_tasks(ctx: &Ctx<'_>, commander: Commander) -> Option<Sc20201> {
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    ctx.player_state?.read(Some(commander.0), |doc| {
        base_tasks(snapshot, data, ctx.clock.unix_seconds(), doc)
    })?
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
    if let Some(bytes) = state.record.take() {
        let mut packet = Sc20201::decode(bytes.as_slice()).map_err(|_| ())?;
        project_progress(&mut packet, state);
        state.take_record_values(&packet);
        state.record = Some(packet.encode_to_vec());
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

fn collect_ids(value: &Value, ids: &mut BTreeSet<u32>) {
    match value {
        Value::Array(values) => values.iter().for_each(|value| collect_ids(value, ids)),
        Value::Object(values) => values.values().for_each(|value| collect_ids(value, ids)),
        Value::Number(number) => {
            if let Some(id) = number.as_u64().and_then(|id| u32::try_from(id).ok()) {
                ids.insert(id);
            }
        }
        Value::String(text) => {
            if let Ok(id) = text.parse() {
                ids.insert(id);
            } else if let Ok(value) = serde_json::from_str::<Value>(text)
                && !value.is_string()
            {
                collect_ids(&value, ids);
            }
        }
        _ => {}
    }
}

fn group_open(group: &Value, task: u32, start: u32, now: u32, anchor: u32) -> bool {
    group_available(group, start, now, anchor)
        && group
            .get("task_group")
            .is_some_and(|tasks| contains_id(tasks, task))
}

fn group_available(group: &Value, start: u32, now: u32, anchor: u32) -> bool {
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

fn cruise_groups<'a>(data: &'a GameData, config: &Value) -> impl Iterator<Item = &'a Value> {
    config
        .get("config_data")
        .and_then(|ids| crate::player::gamedata::value_entries_from(ids.clone()).ok())
        .into_iter()
        .flatten()
        .filter_map(|id| u32::try_from(id.as_u64()?).ok())
        .filter_map(|id| data.world_config("battlepass_task_group", id))
}

fn activity_window(config: &Value, anchor: u32) -> (Option<u32>, Option<u32>) {
    let Some(time) = config
        .get("time")
        .and_then(|v| crate::player::gamedata::value_entries_from(v.clone()).ok())
        .filter(|time| time.first().and_then(Value::as_str) == Some("timer"))
    else {
        return (None, None);
    };
    let timestamp = |idx| {
        time.get(idx)
            .cloned()
            .and_then(|value| crate::island::config::timestamp(value, anchor))
    };
    (timestamp(1), timestamp(2))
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
    let (start, end) = activity_window(config, anchor);
    if start.is_some_and(|start| now < start) || end.is_some_and(|end| now >= end) {
        return false;
    }
    let Some(ids) = config.get("config_data") else {
        return false;
    };
    let kind = config.get("type").and_then(|v| v.as_u64());
    if kind != Some(54) {
        return matches!(kind, Some(13 | 89 | 100 | 121 | 130 | 132)) && contains_id(ids, task);
    }
    cruise_groups(data, config)
        .any(|group| group_open(group, task, start.unwrap_or(0), now, anchor))
}

pub fn update(ctx: &Ctx<'_>, commander: Commander, request: Cs20209) -> Option<Sc20210> {
    let data = ctx.gamedata?;
    let base = available_tasks(ctx, commander)?;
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

pub(super) fn is_cruise(data: &GameData, activity: u32) -> bool {
    data.activity_template(activity)
        .is_some_and(|row| row_number(row, "type") == 54)
}

pub(super) fn grant_cruise_points(
    data: &GameData,
    doc: &mut crate::player::document::PlayerDocument,
    activity: u32,
    awards: &[Dropinfo],
) -> Result<(), ()> {
    if let Some(id) = is_cruise(data, activity)
        .then(|| data.world_config("battlepass_event_pt", activity))
        .flatten()
        .map(|row| row_number(row, "pt"))
        .filter(|&id| id != 0)
    {
        for drop in awards
            .iter()
            .filter(|drop| drop.r#type == 8 && drop.id == id)
        {
            doc.credit_activity(activity, drop.number).ok_or(())?;
        }
    }
    Ok(())
}

fn submit_avatar(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: &Cs20205,
    config: &Value,
) -> Option<Reply<Sc20206>> {
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let now = ctx.clock.unix_seconds();
    let (start, end) = activity_window(config, crate::login::monday_reference(snapshot.region()));
    let failure = || {
        Reply::from(Sc20206 {
            result: 1,
            award_list: Vec::new(),
        })
    };
    if !activity_open(ctx, request.act_id)
        || start.is_some_and(|t| now < t)
        || end.is_some_and(|t| now >= t)
        || request.task_ids.is_empty()
    {
        return Some(failure());
    }
    let avatar = data.world_config(
        "activity_event_avatarframe",
        row_number(config, "config_id"),
    )?;
    let base = ctx.player_state?.read(Some(commander.0), |doc| {
        doc.activity_task_progress
            .as_ref()
            .and_then(Progress::packet)
            .or_else(|| Sc20201::decode(snapshot.payload(20201)?).ok())
    })??;
    let base = base.info.iter().find(|row| row.act_id == request.act_id);
    let updated = ctx.player_state?.write(Some(commander.0), |doc| {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        let mut total = 0u32;
        let mut state = doc.activity_task_progress.clone().unwrap_or_default();
        for &id in &request.task_ids {
            if id == 0
                || base.is_some_and(|row| row.finish_ids.contains(&id))
                || !state.complete(request.act_id, id)
            {
                return Err(());
            }
            let progress = base
                .and_then(|row| row.tasks.iter().find(|task| task.id == id))
                .map_or(0, |task| task.progress)
                .max(
                    state
                        .entries
                        .get(&request.act_id)
                        .and_then(|tasks| tasks.get(&id))
                        .copied()
                        .unwrap_or(0),
                );
            let row = |name: &str| {
                avatar
                    .get(name)?
                    .as_array()?
                    .iter()
                    .find(|task| task[0].as_u64() == Some(u64::from(id)))
            };
            let award = if let Some(task) = row("task_ship") {
                let group = task[1].as_u64().ok_or(())?;
                let owned = task[2].as_u64() == Some(1)
                    && roster.owned_ids().iter().any(|&id| {
                        roster.ship(id).is_some_and(|ship| {
                            let ship_group = data
                                .ship_template(ship.template_id)
                                .map_or(ship.template_id / 10, |template| template.group_type);
                            u64::from(ship_group) == group
                        })
                    });
                if progress == 0 && !owned {
                    return Err(());
                }
                task[3].as_u64()
            } else if let Some(task) = row("task_level") {
                if u64::from(progress) < task[4].as_u64().ok_or(())? {
                    return Err(());
                }
                task[5].as_u64()
            } else {
                return Err(());
            }
            .and_then(|n| u32::try_from(n).ok())
            .ok_or(())?;
            total = total.checked_add(award).ok_or(())?;
        }
        doc.credit_activity(request.act_id, total).ok_or(())?;
        doc.activity_task_progress = Some(state);
        Ok(())
    })?;
    Some(if updated.is_ok() {
        Sc20206 {
            result: 0,
            award_list: Vec::new(),
        }
        .into()
    } else {
        failure()
    })
}

pub fn submit(ctx: &Ctx<'_>, commander: Commander, request: Cs20205) -> Option<Reply<Sc20206>> {
    let data = ctx.gamedata?;
    if let Some(config) = data
        .activity_template(request.act_id)
        .filter(|row| row_number(row, "type") == 87)
    {
        return submit_avatar(ctx, commander, &request, config);
    }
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
    let base = available_tasks(ctx, commander)?;
    let inventory = Inventory::starting(ctx.snapshot?)?;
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
        grant_cruise_points(data, doc, request.act_id, &awards)?;
        Ok::<_, ()>(removed)
    })?;
    match result {
        Ok(tasks) => {
            let reply = Reply::from(Sc20206 {
                result: 0,
                award_list: awards,
            });
            Some(if is_cruise(data, request.act_id) {
                reply
            } else {
                reply.with_push(
                    20204,
                    &Sc20204 {
                        info: vec![ActTaskList {
                            act_id: request.act_id,
                            tasks,
                        }],
                    },
                )
            })
        }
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
