use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    proto::*,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const QUICK_TICKET: u32 = 15013;
const MAX_TASKS: usize = 100_000;
const DAILY_BATTLE_WIN: u32 = 7201;
pub(crate) const DAILY_CHALLENGE_WIN: u32 = 7204;
const LAST_SCENARIO_BEFORE_DAILY_TASKS: u32 = 4;

macro_rules! task_packet {
    ($name:ident, $req:ty, $res:ty, $id:expr) => {
        pub struct $name;
        impl Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $req;
            type Response = $res;
        }
    };
}
task_packet!(Event, Cs20016, Sc20017, 20016);
task_packet!(WeeklySubmit, Cs20106, Sc20107, 20106);
task_packet!(WeeklyBatch, Cs20108, Sc20109, 20108);
task_packet!(WeeklyReward, Cs20110, Sc20111, 20110);
task_packet!(Trigger, Cs20007, Sc20008, 20007);
task_packet!(Update, Cs20009, Sc20010, 20009);
task_packet!(SubmitOne, Cs20005, Sc20006, 20005);
task_packet!(Submit, Cs20011, Sc20012, 20011);
task_packet!(Quick, Cs20013, Sc20014, 20013);

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskState {
    entries: BTreeMap<u32, TaskEntry>,
    #[serde(default)]
    weekly: Option<WeeklyState>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WeeklyState {
    tasks: BTreeMap<u32, u32>,
    pt: u32,
    reward_lv: u32,
    #[serde(default)]
    week_start: u32,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TaskEntry {
    progress: u32,
    accept_time: u32,
    submit_time: u32,
}
impl TaskState {
    pub(crate) fn manual_entry(&self, id: u32, base: &Sc20001) -> Option<(u32, u32, u32)> {
        self.get(id, base)
            .map(|entry| (entry.progress, entry.accept_time, entry.submit_time))
    }

    pub(crate) fn manual_insert(
        &mut self,
        id: u32,
        progress: u32,
        accept_time: u32,
        submit_time: u32,
    ) {
        self.entries.insert(
            id,
            TaskEntry {
                progress,
                accept_time,
                submit_time,
            },
        );
    }

    pub fn valid(&self) -> bool {
        self.entries.len() <= MAX_TASKS
            && !self.entries.contains_key(&0)
            && self
                .weekly
                .as_ref()
                .is_none_or(|w| w.tasks.len() <= MAX_TASKS && !w.tasks.contains_key(&0))
    }
    fn get(&self, id: u32, base: &Sc20001) -> Option<TaskEntry> {
        self.entries.get(&id).cloned().or_else(|| {
            base.info.iter().find(|x| x.id == id).map(|x| TaskEntry {
                progress: x.progress,
                accept_time: x.accept_time,
                submit_time: x.submit_time,
            })
        })
    }

    pub(crate) fn add_manual_tasks(&mut self, ids: &[u32], now: u32) -> Vec<TaskAdd> {
        let mut added = Vec::new();
        for id in ids {
            if self.entries.contains_key(id) {
                continue;
            }
            let entry = TaskEntry {
                progress: 0,
                accept_time: now,
                submit_time: 0,
            };
            self.entries.insert(*id, entry.clone());
            added.push(TaskAdd {
                id: *id,
                progress: 0,
                accept_time: now,
                submit_time: Some(0),
            });
        }
        added
    }

    pub(crate) fn is_finished(&self, id: u32, base: &Sc20001) -> bool {
        self.get(id, base)
            .is_some_and(|entry| entry.submit_time != 0)
    }
}
pub fn project(payload: &[u8], state: &TaskState) -> Option<Vec<u8>> {
    let mut message = Sc20001::decode(payload).ok()?;
    for (&id, entry) in &state.entries {
        message.info.retain(|x| x.id != id);
        message.info.push(Taskinfo {
            id,
            progress: entry.progress,
            accept_time: entry.accept_time,
            submit_time: entry.submit_time,
        });
    }
    Some(message.encode_to_vec())
}
fn number(row: &Value, key: &str) -> u32 {
    row.get(key)
        .and_then(|v| {
            v.as_u64()
                .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
        })
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0)
}
pub(crate) fn awards(row: &Value) -> Vec<Dropinfo> {
    row.get("award_display")
        .cloned()
        .and_then(|v| crate::player::gamedata::value_entries_from(v).ok())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|v| {
            let a = crate::player::gamedata::value_entries_from(v).ok()?;
            Some(Dropinfo {
                r#type: u32::try_from(a.first()?.as_u64()?).ok()?,
                id: u32::try_from(a.get(1)?.as_u64()?).ok()?,
                number: u32::try_from(a.get(2)?.as_u64()?).ok()?,
            })
        })
        .collect()
}
fn initial(ctx: &Ctx<'_>) -> Option<Sc20001> {
    let snapshot = ctx.snapshot?;
    let mut base = Sc20001::decode(snapshot.payload(20001)?).ok()?;
    expire_daily_battle_win(&mut base, ctx.clock.unix_seconds(), snapshot.region());
    Some(base)
}

fn same_task_day(accepted: u32, now: u32, region: crate::login::Region) -> bool {
    let anchor = i64::from(crate::login::monday_reference(region));
    let day = |time| (i64::from(time) - anchor).div_euclid(86_400);
    day(accepted) == day(now)
}

fn expire_daily_battle_win(message: &mut Sc20001, now: u32, region: crate::login::Region) {
    message.info.retain(|entry| {
        !matches!(entry.id, DAILY_BATTLE_WIN | DAILY_CHALLENGE_WIN)
            || same_task_day(entry.accept_time, now, region)
    });
}

pub(crate) fn project_at(
    payload: &[u8],
    state: Option<&TaskState>,
    now: u32,
    region: crate::login::Region,
) -> Option<Vec<u8>> {
    let mut payload =
        state.map_or_else(|| Some(payload.to_vec()), |state| project(payload, state))?;
    if let Ok(mut message) = Sc20001::decode(payload.as_slice()) {
        let count = message.info.len();
        expire_daily_battle_win(&mut message, now, region);
        if message.info.len() != count {
            payload = message.encode_to_vec();
        }
    }
    Some(payload)
}

pub(crate) fn record_daily_battle_win(
    ctx: &Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    challenge: bool,
) -> Option<DailyBattleWin> {
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let (id, subtype) = if challenge {
        (DAILY_CHALLENGE_WIN, 186)
    } else {
        (DAILY_BATTLE_WIN, 20)
    };
    let row = data.tasks.get(&id)?;
    let target = number(row, "target_num");
    if number(row, "sub_type") != subtype || target == 0 {
        return None;
    }
    let base = Sc20001::decode(snapshot.payload(20001)?).ok()?;
    let state = doc.tasks.get_or_insert_with(TaskState::default);
    if !challenge
        && (1..=LAST_SCENARIO_BEFORE_DAILY_TASKS).any(|id| {
            data.tasks
                .get(&id)
                .is_some_and(|row| number(row, "type") == 1)
                && state
                    .get(id, &base)
                    .is_some_and(|entry| entry.submit_time == 0)
        })
    {
        return None;
    }
    let now = ctx.clock.unix_seconds();
    let previous = state.get(id, &base);
    let current = previous
        .as_ref()
        .filter(|entry| same_task_day(entry.accept_time, now, snapshot.region()));
    if current.is_some_and(|entry| entry.submit_time != 0 || entry.progress >= target) {
        return None;
    }
    let entry = TaskEntry {
        progress: current.map_or(1, |entry| entry.progress + 1),
        accept_time: current.map_or(now, |entry| entry.accept_time),
        submit_time: 0,
    };
    let update = if current.is_some() {
        DailyBattleWin::Progress(TaskProgress {
            id,
            progress: entry.progress,
        })
    } else {
        DailyBattleWin::Added {
            task: task_add(id, &entry),
            replace: previous.is_some(),
        }
    };
    state.entries.insert(id, entry);
    Some(update)
}

pub(crate) enum DailyBattleWin {
    Progress(TaskProgress),
    Added { task: TaskAdd, replace: bool },
}

impl DailyBattleWin {
    pub(crate) fn with_pushes(self, reply: Reply<Sc40004>) -> Reply<Sc40004> {
        match self {
            Self::Progress(progress) => reply.with_push(
                20002,
                &Sc20002 {
                    info: vec![progress],
                },
            ),
            Self::Added { task, replace } => {
                let mut reply = reply;
                if replace {
                    let mut remove = crate::wire::WireMessage::default();
                    remove.set_varint(1, u64::from(task.id));
                    reply.pushes.push(crate::network::router::Push {
                        packet_id: 20004,
                        payload: remove.encode(),
                    });
                }
                reply.with_push(20003, &Sc20003 { info: vec![task] })
            }
        }
    }
}

fn claimable_today(id: u32, state: &TaskState, now: u32, region: crate::login::Region) -> bool {
    !matches!(id, DAILY_BATTLE_WIN | DAILY_CHALLENGE_WIN)
        || state
            .entries
            .get(&id)
            .is_none_or(|entry| same_task_day(entry.accept_time, now, region))
}
fn inv(ctx: &Ctx<'_>) -> Option<Inventory> {
    let s = ctx.snapshot?;
    Inventory::from_login(s.payload(11003)?, s.payload(15001)?)
}
fn task_add(id: u32, entry: &TaskEntry) -> TaskAdd {
    TaskAdd {
        id,
        progress: entry.progress,
        accept_time: entry.accept_time,
        submit_time: Some(entry.submit_time),
    }
}

pub fn trigger(ctx: &Ctx<'_>, commander: Commander, request: Cs20007) -> Option<Sc20008> {
    let data = ctx.gamedata?;
    let base = initial(ctx)?;
    let now = ctx.clock.unix_seconds().max(1);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if !data.tasks.contains_key(&request.id) {
            return Err(());
        }
        let state = doc.tasks.get_or_insert_with(TaskState::default);
        let entry = state
            .get(request.id, &base)
            .filter(|e| e.submit_time == 0)
            .unwrap_or(TaskEntry {
                progress: 0,
                accept_time: now,
                submit_time: 0,
            });
        state.entries.insert(request.id, entry.clone());
        Ok(task_add(request.id, &entry))
    })?;
    Some(match result {
        Ok(task) => Sc20008 {
            result: 0,
            task: Some(task),
        },
        Err(_) => Sc20008 {
            result: 1,
            task: None,
        },
    })
}
pub fn update(ctx: &Ctx<'_>, commander: Commander, request: Cs20009) -> Option<Sc20010> {
    let data = ctx.gamedata?;
    let base = initial(ctx)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.tasks.clone().unwrap_or_default();
        for info in &request.progressinfo {
            let row = data.tasks.get(&info.id).ok_or(())?;
            let subtype = number(row, "sub_type");
            let mut entry = state.get(info.id, &base).ok_or(())?;
            if !(2001..3000).contains(&subtype) || entry.submit_time != 0 {
                return Err(());
            }
            entry.progress = match info.mode {
                0 => info.progress,
                1 => entry.progress.saturating_add(info.progress),
                _ => return Err(()),
            }
            .min(number(row, "target_num"));
            state.entries.insert(info.id, entry);
        }
        doc.tasks = Some(state);
        Ok::<_, ()>(())
    })?;
    Some(Sc20010 {
        result: u32::from(result.is_err()),
    })
}
fn claim(
    state: &mut TaskState,
    base: &Sc20001,
    rows: &BTreeMap<u32, Value>,
    ids: &[u32],
    now: u32,
    quick: bool,
) -> (Vec<u32>, Vec<Dropinfo>, Vec<TaskAdd>) {
    let mut claimed = Vec::new();
    let mut drops = Vec::new();
    let mut added = Vec::new();
    for &id in ids {
        let Some(row) = rows.get(&id) else { continue };
        let Some(mut entry) = state.get(id, base) else {
            continue;
        };
        if entry.submit_time != 0
            || (!quick && entry.progress < number(row, "target_num"))
            || claimed.contains(&id)
        {
            continue;
        }
        entry.submit_time = now.max(1);
        state.entries.insert(id, entry);
        claimed.push(id);
        drops.extend(awards(row));
        let next = row.get("next_task").and_then(Value::as_str).unwrap_or("0");
        let next: Vec<u32> = if next.starts_with('[') {
            serde_json::from_str(next).unwrap_or_default()
        } else {
            next.parse().ok().into_iter().collect()
        };
        for next in next {
            if next != 0 && rows.contains_key(&next) && state.get(next, base).is_none() {
                let entry = TaskEntry {
                    progress: 0,
                    accept_time: now,
                    submit_time: 0,
                };
                added.push(task_add(next, &entry));
                state.entries.insert(next, entry);
            }
        }
    }
    (claimed, drops, added)
}

fn selected_awards(row: &Value, chosen: &[Dropinfo]) -> Option<Vec<Dropinfo>> {
    if chosen.is_empty() {
        return None;
    }
    let options = row
        .get("award_choice")
        .cloned()
        .and_then(|value| match value {
            Value::String(value) => serde_json::from_str::<Vec<Vec<Vec<u32>>>>(&value).ok(),
            value => serde_json::from_value::<Vec<Vec<Vec<u32>>>>(value).ok(),
        })?;
    options.into_iter().find_map(|option| {
        (option.len() == chosen.len()
            && option.iter().zip(chosen).all(|(drop, chosen)| {
                drop.len() >= 3
                    && drop[0] == chosen.r#type
                    && drop[1] == chosen.id
                    && drop[2] == chosen.number
            }))
        .then(|| {
            option
                .into_iter()
                .filter_map(|drop| {
                    Some(Dropinfo {
                        r#type: *drop.first()?,
                        id: *drop.get(1)?,
                        number: *drop.get(2)?,
                    })
                })
                .collect()
        })
    })
}
fn apply_drops(
    inv: &Inventory,
    ledger: &crate::inventory::ledger::Ledger,
    awards: &[Dropinfo],
) -> Result<crate::inventory::ledger::Ledger, ()> {
    let drops: Vec<_> = awards
        .iter()
        .filter(|a| a.r#type == 1 || a.r#type == 2)
        .map(|a| Drop {
            kind: DropKind::from_lua(a.r#type),
            id: a.id,
            count: u64::from(a.number),
        })
        .collect();
    inv.grant(ledger, &drops).map_err(|_| ())
}

pub fn submit_one(ctx: &Ctx<'_>, commander: Commander, request: Cs20005) -> Option<Reply<Sc20006>> {
    let data = ctx.gamedata?;
    if crate::dorm3d::weekly::config(data).is_some_and(|(id, _, _)| id == request.id) {
        let claimed = ctx.player_state?.write(Some(commander.0), |doc| {
            if !request.choice_award.is_empty() {
                return Err(());
            }
            let mut state = doc.dorm3d.clone().unwrap_or_default();
            let drops = crate::dorm3d::weekly::claim(ctx, &mut state).ok_or(())?;
            doc.dorm3d = Some(state);
            Ok::<_, ()>(drops)
        })?;
        return Some(Reply::from(match claimed {
            Ok(award_list) => Sc20006 {
                result: 0,
                award_list,
            },
            Err(_) => Sc20006 {
                result: 1,
                award_list: vec![],
            },
        }));
    }
    let base = initial(ctx)?;
    let region = ctx.snapshot?.region();
    let inventory = inv(ctx)?;
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let row = data.tasks.get(&request.id).ok_or(())?;
        let mut state = doc.tasks.clone().unwrap_or_default();
        if !claimable_today(request.id, &state, now, region)
            || !crate::guild::weekly_technology::claimable_private_task(doc, request.id, now)
        {
            return Err(());
        }
        let mut ledger = doc.inventory.clone().unwrap_or_default();
        match number(row, "sub_type") {
            1000 | 1002 => {
                let kind = if number(row, "sub_type") == 1000 {
                    DropKind::Item
                } else {
                    DropKind::Resource
                };
                ledger = inventory
                    .spend(
                        &ledger,
                        &[Cost {
                            kind,
                            id: number(row, "target_id"),
                            count: u64::from(number(row, "target_num")),
                        }],
                    )
                    .map_err(|_| ())?;
                let mut entry = state.get(request.id, &base).ok_or(())?;
                entry.progress = number(row, "target_num");
                state.entries.insert(request.id, entry);
            }
            _ => {}
        }
        let (ids, mut drops, added) =
            claim(&mut state, &base, &data.tasks, &[request.id], now, false);
        if ids.is_empty() {
            return Err(());
        }
        if !request.choice_award.is_empty() {
            drops = selected_awards(row, &request.choice_award).ok_or(())?;
        }
        if let Some(reflux) = doc.reflux.as_mut() {
            drops.extend(crate::login::reflux::claim_task_rewards(
                data, reflux, &ids, now,
            ));
        }
        crate::guild::weekly_technology::record_task_claim(doc, &ids, now);
        crate::fleet::tactical_lessons::record_finished_tasks(
            doc.handbook
                .get_or_insert_with(crate::fleet::tactical_lessons::HandbookState::default),
            data,
            &ids,
        );
        ledger = apply_drops(&inventory, &ledger, &drops)?;
        doc.tasks = Some(state);
        doc.inventory = Some(ledger);
        Ok::<_, ()>((drops, added))
    })?;
    let mut reply = match result {
        Ok((award_list, added)) => {
            let mut reply = Reply::from(Sc20006 {
                result: 0,
                award_list,
            });
            if !added.is_empty() {
                reply = reply.with_push(20003, &Sc20003 { info: added });
            }
            reply
        }
        Err(_) => Reply::from(Sc20006 {
            result: 1,
            award_list: vec![],
        }),
    };
    reply.pushes.shrink_to_fit();
    Some(reply)
}

pub fn submit(ctx: &Ctx<'_>, commander: Commander, request: Cs20011) -> Option<Reply<Sc20012>> {
    let data = ctx.gamedata?;
    let base = initial(ctx)?;
    let region = ctx.snapshot?.region();
    let inventory = inv(ctx)?;
    let now = ctx.clock.unix_seconds();
    let dorm_task = crate::dorm3d::weekly::config(data).map(|(id, _, _)| id);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.tasks.clone().unwrap_or_default();
        let ids: Vec<_> = request
            .id_list
            .iter()
            .copied()
            .filter(|id| {
                Some(*id) != dorm_task
                    && claimable_today(*id, &state, now, region)
                    && crate::guild::weekly_technology::claimable_private_task(doc, *id, now)
            })
            .collect();
        let mut ledger = doc.inventory.clone().unwrap_or_default();
        for id in &ids {
            let Some(row) = data.tasks.get(id) else {
                continue;
            };
            let kind = match number(row, "sub_type") {
                1000 => DropKind::Item,
                1002 => DropKind::Resource,
                _ => continue,
            };
            let Some(mut entry) = state.get(*id, &base) else {
                continue;
            };
            if entry.submit_time != 0 {
                continue;
            }
            let cost = Cost {
                kind,
                id: number(row, "target_id"),
                count: u64::from(number(row, "target_num")),
            };
            ledger = inventory.spend(&ledger, &[cost]).map_err(|_| ())?;
            entry.progress = number(row, "target_num");
            state.entries.insert(*id, entry);
        }
        let (ids, mut drops, added) = claim(&mut state, &base, &data.tasks, &ids, now, false);
        if let Some(reflux) = doc.reflux.as_mut() {
            drops.extend(crate::login::reflux::claim_task_rewards(
                data, reflux, &ids, now,
            ));
        }
        crate::fleet::tactical_lessons::record_finished_tasks(
            doc.handbook
                .get_or_insert_with(crate::fleet::tactical_lessons::HandbookState::default),
            data,
            &ids,
        );
        let ledger = apply_drops(&inventory, &ledger, &drops)?;
        crate::guild::weekly_technology::record_task_claim(doc, &ids, now);
        doc.tasks = Some(state);
        doc.inventory = Some(ledger);
        let mut ids = ids;
        if let Some(id) = dorm_task.filter(|id| request.id_list.contains(id)) {
            let mut state = doc.dorm3d.clone().unwrap_or_default();
            if let Some(awards) = crate::dorm3d::weekly::claim(ctx, &mut state) {
                doc.dorm3d = Some(state);
                ids.push(id);
                drops.extend(awards);
            }
        }
        Ok::<_, ()>((ids, drops, added))
    })?;
    let (id_list, award_list, added) = result.unwrap_or_default();
    let mut reply = Reply::from(Sc20012 {
        id_list,
        award_list,
    });
    if !added.is_empty() {
        reply = reply.with_push(20003, &Sc20003 { info: added });
    }
    Some(reply)
}

pub fn quick(ctx: &Ctx<'_>, commander: Commander, request: Cs20013) -> Option<Reply<Sc20014>> {
    let data = ctx.gamedata?;
    if crate::dorm3d::weekly::config(data).is_some_and(|(id, _, _)| id == request.id) {
        return Some(Reply::from(Sc20014 {
            result: 1,
            award_list: vec![],
        }));
    }
    let base = initial(ctx)?;
    let inventory = inv(ctx)?;
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let row = data.tasks.get(&request.id).ok_or(())?;
        let cost = number(row, "quick_finish");
        if cost == 0 || cost != request.item_cost {
            return Err(());
        }
        let mut state = doc.tasks.clone().unwrap_or_default();
        let (ids, mut drops, added) =
            claim(&mut state, &base, &data.tasks, &[request.id], now, true);
        if ids.is_empty() {
            return Err(());
        }
        if let Some(reflux) = doc.reflux.as_mut() {
            drops.extend(crate::login::reflux::claim_task_rewards(
                data, reflux, &ids, now,
            ));
        }
        crate::fleet::tactical_lessons::record_finished_tasks(
            doc.handbook
                .get_or_insert_with(crate::fleet::tactical_lessons::HandbookState::default),
            data,
            &ids,
        );
        let ledger = inventory
            .spend(
                &doc.inventory.clone().unwrap_or_default(),
                &[Cost {
                    kind: DropKind::Item,
                    id: QUICK_TICKET,
                    count: u64::from(cost),
                }],
            )
            .map_err(|_| ())?;
        let ledger = apply_drops(&inventory, &ledger, &drops)?;
        doc.tasks = Some(state);
        doc.inventory = Some(ledger);
        Ok::<_, ()>((drops, added))
    })?;
    let mut reply = match result {
        Ok((award_list, added)) => {
            let mut r = Reply::from(Sc20014 {
                result: 0,
                award_list,
            });
            if !added.is_empty() {
                r = r.with_push(20003, &Sc20003 { info: added });
            }
            r
        }
        Err(_) => Reply::from(Sc20014 {
            result: 1,
            award_list: vec![],
        }),
    };
    reply.pushes.shrink_to_fit();
    Some(reply)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn task_progress_claim_and_next_survive_projection() {
        let base = Sc20001 {
            info: vec![Taskinfo {
                id: 1,
                progress: 3,
                accept_time: 1,
                submit_time: 0,
            }],
        };
        let rows = BTreeMap::from([
            (
                1,
                serde_json::json!({"target_num":3,"next_task":"[2,3]","award_display":[[2, 9, 4]]}),
            ),
            (2, serde_json::json!({})),
            (3, serde_json::json!({})),
        ]);
        let mut state = TaskState::default();
        let (ids, rewards, next) = claim(&mut state, &base, &rows, &[1], 42, false);
        assert_eq!(ids, [1]);
        assert_eq!(rewards[0].number, 4);
        assert_eq!(next.iter().map(|task| task.id).collect::<Vec<_>>(), [2, 3]);
        let restored: TaskState =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        let projected = Sc20001::decode(
            project(&base.encode_to_vec(), &restored)
                .unwrap()
                .as_slice(),
        )
        .unwrap();
        assert_eq!(
            projected
                .info
                .iter()
                .find(|t| t.id == 1)
                .unwrap()
                .submit_time,
            42
        );
        assert!(projected.info.iter().any(|t| t.id == 2));
        assert!(
            claim(&mut state, &base, &rows, &[1], 43, false)
                .0
                .is_empty()
        );
    }

    #[test]
    fn daily_battle_win_task_expires_at_the_region_day_boundary() {
        let region = crate::login::Region::Jp;
        let midnight = crate::login::monday_reference(region);
        let base = Sc20001::default().encode_to_vec();
        let mut state = TaskState::default();
        state.manual_insert(DAILY_BATTLE_WIN, 3, midnight - 1, 0);
        let visible = |now| {
            let projected = project_at(&base, Some(&state), now, region).unwrap();
            Sc20001::decode(projected.as_slice()).unwrap().info
        };
        assert_eq!(visible(midnight - 1)[0].progress, 3);
        assert!(visible(midnight).is_empty());
        assert!(!claimable_today(DAILY_BATTLE_WIN, &state, midnight, region));
    }

    #[test]
    fn selectable_task_award_must_match_a_configured_option() {
        let row = serde_json::json!({
            "award_choice": [[[2, 10, 1], [1, 3, 50]], [[2, 11, 2]]]
        });
        let chosen = vec![
            Dropinfo {
                r#type: 2,
                id: 10,
                number: 1,
            },
            Dropinfo {
                r#type: 1,
                id: 3,
                number: 50,
            },
        ];
        let selected = selected_awards(&row, &chosen).unwrap();
        assert_eq!(selected, chosen);
        assert!(
            selected_awards(
                &row,
                &[Dropinfo {
                    r#type: 2,
                    id: 10,
                    number: 2,
                }]
            )
            .is_none()
        );
    }
}

fn weekly_base(ctx: &Ctx<'_>) -> Option<WeeklyState> {
    let info = Sc20101::decode(ctx.snapshot?.payload(20101)?).ok()?.info;
    Some(WeeklyState {
        tasks: info.task.into_iter().map(|t| (t.id, t.progress)).collect(),
        pt: info.pt,
        reward_lv: info.reward_lv,
        week_start: week_start(ctx.clock.unix_seconds(), ctx.snapshot?.region()),
    })
}

pub(crate) fn week_start(now: u32, region: crate::login::Region) -> u32 {
    let anchor = i64::from(crate::login::monday_reference(region));
    let now = i64::from(now);
    (anchor + (now - anchor).div_euclid(604_800) * 604_800).max(0) as u32
}

fn current_week(
    mut weekly: WeeklyState,
    now: u32,
    region: crate::login::Region,
    level: u32,
) -> WeeklyState {
    let week = week_start(now, region);
    if weekly.week_start != 0 && weekly.week_start < week {
        const CHAINS: &[(u32, u32)] = &[
            (10001, 1),
            (10011, 1),
            (10021, 8),
            (10031, 40),
            (10041, 1),
            (10051, 1),
            (10061, 1),
            (10071, 30),
            (10081, 1),
            (10091, 1),
            (10101, 10),
            (10111, 1),
            (10121, 12),
            (10131, 15),
            (10141, 1),
            (10151, 10),
        ];
        weekly.tasks = CHAINS
            .iter()
            .filter(|(_, required)| *required <= level)
            .map(|(id, _)| (*id, 0))
            .collect();
        weekly.pt = 0;
        weekly.reward_lv = 0;
    }
    weekly.week_start = week;
    weekly
}

pub fn project_weekly(
    payload: &[u8],
    state: &TaskState,
    now: u32,
    region: crate::login::Region,
    level: u32,
) -> Option<Vec<u8>> {
    let mut message = Sc20101::decode(payload).ok()?;
    if let Some(weekly) = &state.weekly {
        let weekly = current_week(weekly.clone(), now, region, level);
        message.info.task = weekly
            .tasks
            .iter()
            .map(|(&id, &progress)| WeeklyTask { id, progress })
            .collect();
        message.info.pt = weekly.pt;
        message.info.reward_lv = weekly.reward_lv;
    }
    Some(message.encode_to_vec())
}

pub(crate) fn record_chapter_clears(
    ctx: &Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    stages: &BTreeSet<u32>,
) -> Vec<TaskProgress> {
    const CLEAR_STAGE: u32 = 1020;
    let (Some(data), Some(base)) = (ctx.gamedata, initial(ctx)) else {
        return Vec::new();
    };
    if stages.is_empty() {
        return Vec::new();
    }
    let state = doc.tasks.get_or_insert_with(TaskState::default);
    let ids: BTreeSet<_> = base
        .info
        .iter()
        .map(|task| task.id)
        .chain(state.entries.keys().copied())
        .collect();
    let mut updated = Vec::new();
    for id in ids {
        let Some(row) = data.tasks.get(&id) else {
            continue;
        };
        if number(row, "sub_type") == CLEAR_STAGE
            && stages.contains(&number(row, "target_id"))
            && let Some(mut entry) = state.get(id, &base)
            && entry.submit_time == 0
            && entry.progress < number(row, "target_num")
        {
            entry.progress += 1;
            updated.push(TaskProgress {
                id,
                progress: entry.progress,
            });
            state.entries.insert(id, entry);
        }
    }
    updated
}

pub fn event(ctx: &Ctx<'_>, commander: Commander, request: Cs20016) -> Option<Sc20017> {
    let base = initial(ctx)?;
    let data = ctx.gamedata?;
    ctx.player_state?
        .write(Some(commander.0), |doc| {
            let state = doc.tasks.get_or_insert_with(TaskState::default);
            let ids: std::collections::BTreeSet<_> = base
                .info
                .iter()
                .map(|t| t.id)
                .chain(state.entries.keys().copied())
                .collect();
            for id in ids {
                let Some(row) = data.tasks.get(&id) else {
                    continue;
                };
                if number(row, "sub_type") != request.event_type
                    || number(row, "target_id") != request.event_target
                {
                    continue;
                }
                if let Some(mut entry) = state.get(id, &base)
                    && entry.submit_time == 0
                {
                    entry.progress = entry
                        .progress
                        .saturating_add(request.event_count)
                        .min(number(row, "target_num"));
                    state.entries.insert(id, entry);
                }
            }
            Ok::<_, ()>(())
        })?
        .ok()?;
    Some(Sc20017 { result: 0 })
}

fn claim_weekly(
    state: &mut WeeklyState,
    rows: &BTreeMap<u32, Value>,
    ids: &[u32],
) -> Result<(u32, Vec<WeeklyTask>), ()> {
    let mut next = Vec::new();
    let mut pt = 0u32;
    for id in ids {
        let row = rows.get(id).ok_or(())?;
        let progress = state.tasks.remove(id).ok_or(())?;
        if progress < number(row, "target_num") {
            return Err(());
        }
        let award = row
            .get("award_display")
            .cloned()
            .and_then(|v| crate::player::gamedata::value_entries_from(v).ok())
            .ok_or(())?;
        pt = pt.saturating_add(
            award
                .get(2)
                .and_then(Value::as_u64)
                .and_then(|v| u32::try_from(v).ok())
                .ok_or(())?,
        );
        let next_id = id + 1;
        if next_id / 10 == id / 10 && rows.contains_key(&next_id) {
            state.tasks.insert(next_id, progress);
            next.push(WeeklyTask {
                id: next_id,
                progress,
            });
        }
    }
    if ids.is_empty() {
        return Err(());
    }
    state.pt = state.pt.saturating_add(pt);
    Ok((pt, next))
}

fn weekly_claim(
    ctx: &Ctx<'_>,
    commander: Commander,
    ids: &[u32],
) -> Option<Result<(u32, Vec<WeeklyTask>), ()>> {
    let base = weekly_base(ctx)?;
    let level = Sc11003::decode(ctx.snapshot?.payload(11003)?).ok()?.level;
    let region = ctx.snapshot?.region();
    let data = ctx.gamedata?;
    ctx.player_state?
        .write(Some(commander.0), |doc| {
            let mut state = doc.tasks.clone().unwrap_or_default();
            let mut weekly = current_week(
                state.weekly.clone().unwrap_or(base),
                ctx.clock.unix_seconds(),
                region,
                level,
            );
            let result = claim_weekly(&mut weekly, &data.weekly_tasks, ids)?;
            state.weekly = Some(weekly);
            doc.tasks = Some(state);
            Ok::<_, ()>(result)
        })
        .map(|r| r.map_err(|_| ()))
}

pub fn weekly_submit(ctx: &Ctx<'_>, commander: Commander, request: Cs20106) -> Option<Sc20107> {
    Some(match weekly_claim(ctx, commander, &[request.id])? {
        Ok((_, next)) => Sc20107 {
            result: 0,
            next: next.into_iter().next(),
        },
        Err(()) => Sc20107 {
            result: 1,
            next: None,
        },
    })
}
pub fn weekly_batch(ctx: &Ctx<'_>, commander: Commander, request: Cs20108) -> Option<Sc20109> {
    Some(match weekly_claim(ctx, commander, &request.id)? {
        Ok((pt, next)) => Sc20109 {
            result: 0,
            pt,
            next,
        },
        Err(()) => Sc20109 {
            result: 1,
            pt: 0,
            next: vec![],
        },
    })
}
pub fn weekly_reward(ctx: &Ctx<'_>, commander: Commander, _request: Cs20110) -> Option<Sc20111> {
    let base = weekly_base(ctx)?;
    let level = Sc11003::decode(ctx.snapshot?.payload(11003)?).ok()?.level;
    let region = ctx.snapshot?.region();
    let data = ctx.gamedata?;
    let inventory = inv(ctx)?;
    let targets = crate::player::gamedata::value_entries_from(
        data.gameset("weekly_target")?.description.clone()?,
    )
    .ok()?;
    let rewards = crate::player::gamedata::value_entries_from(
        data.gameset("weekly_drop_client")?.description.clone()?,
    )
    .ok()?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.tasks.clone().unwrap_or_default();
        let mut weekly = current_week(
            state.weekly.clone().unwrap_or(base),
            ctx.clock.unix_seconds(),
            region,
            level,
        );
        let index = targets
            .iter()
            .position(|v| v.as_u64() == Some(u64::from(weekly.reward_lv)))
            .map_or(0, |n| n + 1);
        let target = targets
            .get(index)
            .and_then(Value::as_u64)
            .and_then(|v| u32::try_from(v).ok())
            .ok_or(())?;
        if weekly.pt < target {
            return Err(());
        }
        let entries =
            crate::player::gamedata::value_entries_from(rewards.get(index).ok_or(())?.clone())
                .map_err(|_| ())?;
        let mut award_list = Vec::new();
        for entry in entries {
            let v = crate::player::gamedata::value_entries_from(entry).map_err(|_| ())?;
            let n = |i: usize| {
                v.get(i)
                    .and_then(Value::as_u64)
                    .and_then(|x| u32::try_from(x).ok())
                    .ok_or(())
            };
            award_list.push(Dropinfo {
                r#type: n(0)?,
                id: n(1)?,
                number: n(2)?,
            });
        }
        if award_list
            .iter()
            .any(|award| award.r#type != 1 && award.r#type != 2)
        {
            return Err(());
        }
        let ledger = apply_drops(
            &inventory,
            &doc.inventory.clone().unwrap_or_default(),
            &award_list,
        )?;
        weekly.reward_lv = target;
        state.weekly = Some(weekly);
        doc.inventory = Some(ledger);
        doc.tasks = Some(state);
        Ok::<_, ()>(award_list)
    })?;
    Some(match result {
        Ok(award_list) => Sc20111 {
            result: 0,
            award_list,
        },
        Err(_) => Sc20111 {
            result: 1,
            award_list: vec![],
        },
    })
}

#[cfg(test)]
mod weekly_tests {
    use super::*;
    #[test]
    fn weekly_claim_carries_progress_and_projects() {
        let rows = BTreeMap::from([
            (
                10001,
                serde_json::json!({"target_num": 1, "award_display": [8,59012,10]}),
            ),
            (
                10002,
                serde_json::json!({"target_num": 5, "award_display": [8,59012,20]}),
            ),
        ]);
        let mut weekly = WeeklyState {
            tasks: BTreeMap::from([(10001, 5)]),
            pt: 0,
            reward_lv: 0,
            week_start: 0,
        };
        let (pt, next) = claim_weekly(&mut weekly, &rows, &[10001]).unwrap();
        assert_eq!(pt, 10);
        assert_eq!(next[0].id, 10002);
        assert_eq!(next[0].progress, 5);
        let state = TaskState {
            entries: BTreeMap::new(),
            weekly: Some(weekly),
        };
        let state: TaskState =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        let base = Sc20101 {
            info: WeeklyInfo {
                task: vec![],
                pt: 0,
                reward_lv: 0,
            },
        };
        let projected = Sc20101::decode(
            project_weekly(
                &base.encode_to_vec(),
                &state,
                0,
                crate::login::Region::Jp,
                1,
            )
            .unwrap()
            .as_slice(),
        )
        .unwrap();
        assert_eq!(projected.info.pt, 10);
        assert_eq!(projected.info.task[0].id, 10002);
    }

    #[test]
    fn weekly_rollover_resets_progress_and_projects_new_week() {
        let monday = crate::login::monday_reference(crate::login::Region::Jp);
        let state = TaskState {
            entries: BTreeMap::new(),
            weekly: Some(WeeklyState {
                tasks: BTreeMap::from([(10002, 7)]),
                pt: 80,
                reward_lv: 50,
                week_start: monday,
            }),
        };
        let base = Sc20101 {
            info: WeeklyInfo {
                task: vec![],
                pt: 0,
                reward_lv: 0,
            },
        };
        let before = Sc20101::decode(
            project_weekly(
                &base.encode_to_vec(),
                &state,
                monday + 604_799,
                crate::login::Region::Jp,
                8,
            )
            .unwrap()
            .as_slice(),
        )
        .unwrap();
        assert_eq!(before.info.pt, 80);
        let after = Sc20101::decode(
            project_weekly(
                &base.encode_to_vec(),
                &state,
                monday + 604_800,
                crate::login::Region::Jp,
                8,
            )
            .unwrap()
            .as_slice(),
        )
        .unwrap();
        assert_eq!(after.info.pt, 0);
        assert_eq!(after.info.reward_lv, 0);
        assert!(
            after
                .info
                .task
                .iter()
                .any(|task| task.id == 10021 && task.progress == 0)
        );
        assert!(
            !after
                .info
                .task
                .iter()
                .any(|task| task.id == 10031 || task.id == 10002)
        );
    }

    #[test]
    fn single_task_choice_award_must_match_a_configured_option() {
        let row = serde_json::json!({
            "award_display": [[2, 10, 1]],
            "award_choice": "[[[2,11,1]],[[2,12,2]]]"
        });
        let accepted = selected_awards(
            &row,
            &[Dropinfo {
                r#type: 2,
                id: 12,
                number: 2,
            }],
        )
        .unwrap();
        assert_eq!(accepted[0].id, 12);
        assert!(
            selected_awards(
                &row,
                &[Dropinfo {
                    r#type: 2,
                    id: 99,
                    number: 2,
                }]
            )
            .is_none()
        );
    }
}
