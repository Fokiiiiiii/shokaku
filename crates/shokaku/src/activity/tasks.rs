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
mod wire_rows;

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wire: Option<Vec<wire_rows::Slot>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dorm_ref: Option<(u32, u32)>,
    entries: BTreeMap<u32, TaskEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    order: Option<Vec<u32>>,
    #[serde(default)]
    weekly: Option<WeeklyState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    weekly_order: Option<Vec<u32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    core_reward_limit: Option<CoreRewardLimit>,
}
#[derive(Clone, Serialize, Deserialize)]
struct CoreRewardLimit {
    month: u32,
    amount: u32,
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
    pub(crate) fn store_dorm_task(&mut self, id: u32) {
        if self.order.is_some()
            && let Some(e) = self.entries.remove(&id)
        {
            self.dorm_ref = Some((id, e.accept_time));
        }
    }
    pub(crate) fn login_packet(
        &self,
        doc: &crate::player::document::PlayerDocument,
        data: Option<&crate::player::gamedata::GameData>,
        now: u32,
        region: crate::login::Region,
    ) -> Option<Vec<u8>> {
        let order = self.order.as_ref()?;
        let stored = doc.dorm3d.as_ref().and_then(|s| s.weekly_task.as_ref());
        let id = data
            .and_then(crate::dorm3d::weekly::config)
            .map(|t| t.0)
            .or_else(|| stored.map(|t| t.id));
        let weekly = id
            .filter(|id| stored.is_some() || !self.entries.contains_key(id))
            .map(|id| {
                let base = self
                    .entries
                    .get(&id)
                    .map(|e| Taskinfo {
                        id,
                        progress: e.progress,
                        accept_time: e.accept_time,
                        submit_time: e.submit_time,
                    })
                    .or_else(|| {
                        self.dorm_ref
                            .filter(|(key, _)| *key == id)
                            .map(|(_, stamp)| Taskinfo {
                                id,
                                accept_time: stamp,
                                ..Default::default()
                            })
                    });
                crate::dorm3d::weekly::packet_entry(stored, base.as_ref(), id, now, region)
            });
        let mut info = Vec::new();
        let mut remaining: BTreeSet<_> = self.entries.keys().copied().collect();
        if let Some((id, _)) = self.dorm_ref {
            remaining.insert(id);
        }
        for id in order {
            remaining.remove(id);
        }
        let mut sent = false;
        for id in order.iter().copied().chain(remaining) {
            if let Some(w) = weekly.as_ref().filter(|w| w.id == id) {
                info.push(w.clone());
                sent = true;
            } else if let Some(e) = self.entries.get(&id) {
                info.push(Taskinfo {
                    id,
                    progress: e.progress,
                    accept_time: e.accept_time,
                    submit_time: e.submit_time,
                });
            }
        }
        if !sent && let Some(w) = weekly {
            info.push(w);
        }
        let mut packet = Sc20001 { info };
        expire_daily_battle_win(&mut packet, now, region);
        Some(self.encode_entries(packet, Some((now, region))))
    }
    pub(crate) fn take_legacy_limit(&mut self) -> Option<(u32, u32)> {
        self.core_reward_limit.take().map(|r| (r.month, r.amount))
    }
    pub(crate) fn legacy_limit(&self, month: u32) -> u32 {
        self.core_reward_limit
            .as_ref()
            .filter(|r| r.month == month)
            .map_or(0, |r| r.amount)
    }
    pub(crate) fn import_weekly(&mut self, payload: &[u8]) -> Option<()> {
        let packet = Sc20101::decode(payload).ok()?;
        if self.weekly.is_some() {
            return Some(());
        }
        if packet.encode_to_vec() != payload {
            return None;
        }
        let order: Vec<_> = packet.info.task.iter().map(|task| task.id).collect();
        let weekly = weekly_from_info(packet.info);
        if order.len() != weekly.tasks.len()
            || order.len() > MAX_TASKS
            || weekly.tasks.contains_key(&0)
        {
            return None;
        }
        self.weekly = Some(weekly);
        self.weekly_order = Some(order);
        Some(())
    }

    pub(crate) fn weekly_packet(&self) -> Option<Vec<u8>> {
        let weekly = self.weekly.as_ref()?;
        let mut info = weekly_info(weekly);
        if let Some(order) = &self.weekly_order {
            info.task = order
                .iter()
                .map(|&id| {
                    Some(WeeklyTask {
                        id,
                        progress: *weekly.tasks.get(&id)?,
                    })
                })
                .collect::<Option<_>>()?;
        }
        Some(Sc20101 { info }.encode_to_vec())
    }

    pub(crate) fn imported(&self) -> bool {
        self.order.is_some()
    }
    pub(crate) fn has_weekly(&self) -> bool {
        self.weekly.is_some()
    }

    pub(crate) fn import(previous: Option<&Self>, payload: &[u8]) -> Option<Self> {
        let base = Sc20001::decode(payload).ok()?;
        if base.encode_to_vec() != payload {
            return Self::import_wire(previous, payload);
        }
        let mut state = previous.cloned().unwrap_or_default();
        let mut order = Vec::new();
        let mut seen = BTreeSet::new();
        for task in base.info {
            if task.id == 0 || !seen.insert(task.id) {
                return Self::import_wire(previous, payload);
            }
            if let std::collections::btree_map::Entry::Vacant(entry) = state.entries.entry(task.id)
            {
                order.push(task.id);
                entry.insert(TaskEntry {
                    progress: task.progress,
                    accept_time: task.accept_time,
                    submit_time: task.submit_time,
                });
            }
        }
        state.order = Some(order);
        state.valid().then_some(state)
    }

    fn set_entry(&mut self, id: u32, entry: TaskEntry) {
        self.remove_slots(id);
        if let Some(order) = &mut self.order {
            order.retain(|n| *n != id);
        }
        self.entries.insert(id, entry);
    }

    pub(crate) fn packet(&self) -> Option<Vec<u8>> {
        Some(self.encode_entries(self.packet_state()?, None))
    }
    fn packet_state(&self) -> Option<Sc20001> {
        let order = self.order.as_ref()?;
        let first: BTreeSet<_> = order.iter().copied().collect();
        let info = order
            .iter()
            .chain(self.entries.keys().filter(|id| !first.contains(id)))
            .filter(|id| self.entries.contains_key(id))
            .map(|id| {
                let entry = self.entries.get(id)?;
                Some(Taskinfo {
                    id: *id,
                    progress: entry.progress,
                    accept_time: entry.accept_time,
                    submit_time: entry.submit_time,
                })
            })
            .collect::<Option<_>>()?;
        Some(Sc20001 { info })
    }

    pub(crate) fn import_research(
        &mut self,
        research: &mut crate::fleet::technology_start::TechnologyResearchState,
    ) {
        if self.order.is_some() {
            research.task_progress.retain(|id, progress| {
                let Some(entry) = self.entries.get_mut(id) else {
                    return true;
                };
                if entry.submit_time == 0 {
                    entry.progress = entry.progress.max(*progress);
                }
                false
            });
        }
    }
    pub(crate) fn merge_research_progress(
        &mut self,
        base: &Sc20001,
        research: Option<&crate::fleet::technology_start::TechnologyResearchState>,
    ) {
        for (&id, &progress) in research.into_iter().flat_map(|state| &state.task_progress) {
            if let Some(mut entry) = self.get(id, base)
                && entry.submit_time == 0
                && progress > entry.progress
            {
                entry.progress = progress;
                self.set_entry(id, entry);
            }
        }
    }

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
        self.set_entry(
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

    pub(crate) fn is_finished(&self, id: u32, base: &Sc20001) -> bool {
        self.get(id, base)
            .is_some_and(|entry| entry.submit_time != 0)
    }
}
pub fn project(payload: &[u8], state: &TaskState) -> Option<Vec<u8>> {
    if state.order.is_some() {
        return state.packet();
    }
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
fn initial_for(ctx: &Ctx<'_>, commander: Commander) -> Option<Sc20001> {
    ctx.player_state?
        .read(Some(commander.0), |doc| initial(ctx, doc))?
}
fn initial(ctx: &Ctx<'_>, doc: &crate::player::document::PlayerDocument) -> Option<Sc20001> {
    let snapshot = ctx.snapshot?;
    let mut base = doc
        .tasks
        .as_ref()
        .and_then(TaskState::packet_state)
        .or_else(|| Sc20001::decode(snapshot.payload(20001)?).ok())?;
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
    let payload = state.map_or_else(|| Some(payload.to_vec()), |state| project(payload, state))?;
    expire_payload(payload, now, region)
}

pub(crate) fn expire_payload(
    mut payload: Vec<u8>,
    now: u32,
    region: crate::login::Region,
) -> Option<Vec<u8>> {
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
    let base = doc
        .tasks
        .as_ref()
        .and_then(TaskState::packet_state)
        .or_else(|| Sc20001::decode(snapshot.payload(20001)?).ok())?;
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
    state.set_entry(id, entry);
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
    Inventory::starting(s)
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
    let base = initial_for(ctx, commander)?;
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
        state.set_entry(request.id, entry.clone());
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
    let base = initial_for(ctx, commander)?;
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
            state.set_entry(info.id, entry);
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
        state.set_entry(id, entry);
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
                state.set_entry(next, entry);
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

fn grant_task_ships(
    ctx: &Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    awards: &[Dropinfo],
) -> Result<Vec<Shipinfo>, ()> {
    let mut ships = Vec::new();
    for award in awards.iter().filter(|award| award.r#type == 4) {
        ships.extend(super::operations::grant_reward_ships(
            ctx,
            doc,
            award.id,
            award.number,
        )?);
    }
    Ok(ships)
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
    let base = initial_for(ctx, commander)?;
    let region = ctx.snapshot?.region();
    let inventory = inv(ctx)?;
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let row = data.tasks.get(&request.id).ok_or(())?;
        let mut state = doc.tasks.clone().unwrap_or_default();
        state.merge_research_progress(&base, doc.technology_research.as_ref());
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
                state.set_entry(request.id, entry);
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
    let base = initial_for(ctx, commander)?;
    let region = ctx.snapshot?.region();
    let inventory = inv(ctx)?;
    let now = ctx.clock.unix_seconds();
    let dorm_task = crate::dorm3d::weekly::config(data).map(|(id, _, _)| id);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.tasks.clone().unwrap_or_default();
        state.merge_research_progress(&base, doc.technology_research.as_ref());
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
            state.set_entry(*id, entry);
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
        let ships = grant_task_ships(ctx, doc, &drops)?;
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
        Ok::<_, ()>((ids, drops, added, ships))
    })?;
    let (id_list, award_list, added, ships) = result.unwrap_or_default();
    let mut reply = Reply::from(Sc20012 {
        id_list,
        award_list,
    });
    if !added.is_empty() {
        reply = reply.with_push(20003, &Sc20003 { info: added });
    }
    Some(super::operations::with_ships(reply, ships))
}

pub fn quick(ctx: &Ctx<'_>, commander: Commander, request: Cs20013) -> Option<Reply<Sc20014>> {
    let data = ctx.gamedata?;
    if crate::dorm3d::weekly::config(data).is_some_and(|(id, _, _)| id == request.id) {
        return Some(Reply::from(Sc20014 {
            result: 1,
            award_list: vec![],
        }));
    }
    let base = initial_for(ctx, commander)?;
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

fn weekly_from_info(info: WeeklyInfo) -> WeeklyState {
    WeeklyState {
        tasks: info.task.into_iter().map(|t| (t.id, t.progress)).collect(),
        pt: info.pt,
        reward_lv: info.reward_lv,
        week_start: 0,
    }
}

fn weekly_base(ctx: &Ctx<'_>) -> Option<WeeklyState> {
    Some(weekly_from_info(
        Sc20101::decode(ctx.snapshot?.payload(20101)?).ok()?.info,
    ))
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
    rows: &BTreeMap<u32, Value>,
) -> WeeklyState {
    let week = week_start(now, region);
    if rows.is_empty() {
        return weekly;
    }
    if (weekly.week_start != 0 && weekly.week_start < week)
        || (weekly.tasks.is_empty() && weekly.pt == 0 && weekly.reward_lv == 0)
    {
        weekly.tasks = rows
            .iter()
            .filter(|&(id, row)| *id % 10 == 1 && number(row, "level") <= level)
            .map(|(&id, _)| (id, 0))
            .collect();
        weekly.pt = 0;
        weekly.reward_lv = 0;
    }
    weekly.week_start = week;
    weekly
}

fn weekly_info(weekly: &WeeklyState) -> WeeklyInfo {
    WeeklyInfo {
        task: weekly
            .tasks
            .iter()
            .map(|(&id, &progress)| WeeklyTask { id, progress })
            .collect(),
        pt: weekly.pt,
        reward_lv: weekly.reward_lv,
    }
}

pub(crate) fn project_weekly(
    payload: &[u8],
    state: Option<&TaskState>,
    now: u32,
    region: crate::login::Region,
    level: u32,
    data: Option<&crate::player::gamedata::GameData>,
) -> Option<Vec<u8>> {
    let rows = BTreeMap::new();
    project_weekly_rows(
        payload,
        state,
        now,
        region,
        level,
        data.map_or(&rows, |data| &data.weekly_tasks),
    )
}

fn project_weekly_rows(
    payload: &[u8],
    state: Option<&TaskState>,
    now: u32,
    region: crate::login::Region,
    level: u32,
    rows: &BTreeMap<u32, Value>,
) -> Option<Vec<u8>> {
    let saved = if let Some(state) = state
        && let Some(weekly) = &state.weekly
    {
        if state.weekly_order.is_some() && (rows.is_empty() || !weekly.tasks.is_empty()) {
            return state.weekly_packet();
        }
        weekly.clone()
    } else {
        let message = Sc20101::decode(payload).ok()?;
        if rows.is_empty() || !message.info.task.is_empty() {
            return Some(payload.to_vec());
        }
        weekly_from_info(message.info)
    };
    let weekly = current_week(saved, now, region, level, rows);
    Some(
        Sc20101 {
            info: weekly_info(&weekly),
        }
        .encode_to_vec(),
    )
}

fn weekly_for_doc(
    ctx: &Ctx<'_>,
    state: &TaskState,
    rows: &BTreeMap<u32, Value>,
) -> Option<WeeklyState> {
    let snapshot = ctx.snapshot?;
    Some(current_week(
        state.weekly.clone().or_else(|| weekly_base(ctx))?,
        ctx.clock.unix_seconds(),
        snapshot.region(),
        Sc11003::decode(snapshot.payload(11003)?).ok()?.level,
        rows,
    ))
}

pub(crate) fn record_weekly_progress(
    ctx: &Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    increments: &[(u32, u32)],
) -> Option<crate::network::router::Push> {
    let rows = &ctx.gamedata?.weekly_tasks;
    if rows.is_empty() || increments.iter().all(|&(_, amount)| amount == 0) {
        return None;
    }
    let state = doc.tasks.get_or_insert_with(TaskState::default);
    let mut weekly = weekly_for_doc(ctx, state, rows)?;
    let rollover = state
        .weekly
        .as_ref()
        .is_some_and(|saved| saved.week_start != 0 && saved.week_start < weekly.week_start);
    let mut tasks = Vec::new();
    for (&id, progress) in &mut weekly.tasks {
        let Some(row) = rows.get(&id) else { continue };
        let sub_type = number(row, "sub_type");
        if let Some(&(_, amount)) = increments.iter().find(|&&(kind, _)| kind == sub_type) {
            let updated = progress.saturating_add(amount);
            if updated != *progress {
                *progress = updated;
                tasks.push(WeeklyTask {
                    id,
                    progress: updated,
                });
            }
        }
    }
    let push = if rollover {
        Some(crate::network::router::Push {
            packet_id: 20101,
            payload: Sc20101 {
                info: weekly_info(&weekly),
            }
            .encode_to_vec(),
        })
    } else if tasks.is_empty() {
        None
    } else {
        Some(crate::network::router::Push {
            packet_id: 20102,
            payload: Sc20102 { task: tasks }.encode_to_vec(),
        })
    };
    state.weekly_order = None;
    state.weekly = Some(weekly);
    push
}

pub(crate) fn record_chapter_clears(
    ctx: &Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    stages: &BTreeSet<u32>,
) -> Vec<TaskProgress> {
    const CLEAR_STAGE: u32 = 1020;
    let (Some(data), Some(base)) = (ctx.gamedata, initial(ctx, doc)) else {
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
            state.set_entry(id, entry);
        }
    }
    updated
}

pub fn event(ctx: &Ctx<'_>, commander: Commander, request: Cs20016) -> Option<Sc20017> {
    let base = initial_for(ctx, commander)?;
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
                    state.set_entry(id, entry);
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
    if ids.iter().any(|id| !state.tasks.contains_key(id)) {
        return Err(());
    }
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
    let data = ctx.gamedata?;
    ctx.player_state?
        .write(Some(commander.0), |doc| {
            let mut state = doc.tasks.clone().unwrap_or_default();
            let mut weekly = weekly_for_doc(ctx, &state, &data.weekly_tasks).ok_or(())?;
            let result = claim_weekly(&mut weekly, &data.weekly_tasks, ids)?;
            state.weekly_order = None;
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
pub(crate) fn core_reward_config(data: &crate::player::gamedata::GameData) -> Option<(u32, u32)> {
    let limits = crate::player::gamedata::value_entries_from(
        data.gameset("urpt_chapter_max")?.description.clone()?,
    )
    .ok()?;
    let [id, cap] = limits.as_slice() else {
        return None;
    };
    Some((
        u32::try_from(id.as_u64()?).ok()?,
        u32::try_from(cap.as_u64()?).ok()?,
    ))
}

fn core_reward_count(
    snapshot: &crate::login::snapshot::Snapshot,
    bag: &Sc15001,
    state: Option<&TaskState>,
    id: u32,
    month: u32,
) -> u32 {
    let base = snapshot
        .payload(11000)
        .and_then(|payload| Sc11000::decode(payload).ok())
        .filter(|login| {
            crate::minigame::game_room_settlement::month(login.timestamp, snapshot.region().code())
                == month
        })
        .and_then(|_| bag.limit_list.iter().find(|row| row.id == id))
        .map_or(0, |row| row.count);
    let saved = state
        .and_then(|state| state.core_reward_limit.as_ref())
        .filter(|limit| limit.month == month)
        .map_or(0, |limit| limit.amount);
    base.saturating_add(saved)
}

fn weekly_core_award(
    ctx: &Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    state: &mut TaskState,
    award: &Dropinfo,
) -> Result<Option<Dropinfo>, ()> {
    let data = ctx.gamedata.ok_or(())?;
    let row = data
        .world_config("item_virtual_data_statistics", award.id)
        .ok_or(())?;
    let (id, cap) = core_reward_config(data).ok_or(())?;
    if number(row, "virtual_type") != 20 || number(row, "link_id") != id {
        return Err(());
    }
    let snapshot = ctx.snapshot.ok_or(())?;
    let month = crate::minigame::game_room_settlement::month(
        ctx.clock.unix_seconds(),
        snapshot.region().code(),
    );
    let count = if let Some(rows) = &doc.item_limits {
        rows.get(&id)
            .filter(|r| r.month == month)
            .map_or(0, |r| r.count)
            .saturating_add(state.legacy_limit(month))
    } else {
        let bag = Sc15001::decode(snapshot.payload(15001).ok_or(())?).map_err(|_| ())?;
        core_reward_count(snapshot, &bag, Some(state), id, month)
    };
    let number = award.number.min(cap.saturating_sub(count));
    if number == 0 {
        return Ok(None);
    }
    if doc.store_limit(id, month, count + number).is_some() {
        state.core_reward_limit = None;
        return Ok(Some(Dropinfo {
            r#type: 2,
            id,
            number,
        }));
    }
    let saved = state
        .core_reward_limit
        .get_or_insert(CoreRewardLimit { month, amount: 0 });
    if saved.month != month {
        *saved = CoreRewardLimit { month, amount: 0 };
    }
    saved.amount += number;
    Ok(Some(Dropinfo {
        r#type: 2,
        id,
        number,
    }))
}

pub(crate) fn project_reward_limits(
    payload: &[u8],
    snapshot: &crate::login::snapshot::Snapshot,
    state: Option<&TaskState>,
    data: &crate::player::gamedata::GameData,
    now: u32,
) -> Option<Vec<u8>> {
    let Some((id, _)) = core_reward_config(data) else {
        return Some(payload.to_vec());
    };
    let mut bag = Sc15001::decode(payload).ok()?;
    let month = crate::minigame::game_room_settlement::month(now, snapshot.region().code());
    let count = core_reward_count(snapshot, &bag, state, id, month);
    let previous = bag
        .limit_list
        .iter()
        .find(|row| row.id == id)
        .map_or(0, |row| row.count);
    if count == previous {
        return Some(payload.to_vec());
    }
    bag.limit_list.retain(|row| row.id != id);
    if count != 0 {
        bag.limit_list.push(Iteminfo { id, count });
    }
    let mut wire = shokaku_core::wire::WireMessage::parse(payload)?;
    wire.remove(2);
    wire.fields.extend(
        bag.limit_list
            .into_iter()
            .map(|row| shokaku_core::wire::WireField {
                tag: 2,
                value: shokaku_core::wire::WireValue::LengthDelimited(row.encode_to_vec()),
            }),
    );
    Some(wire.encode())
}

pub fn weekly_reward(
    ctx: &Ctx<'_>,
    commander: Commander,
    _request: Cs20110,
) -> Option<Reply<Sc20111>> {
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
        let mut weekly = weekly_for_doc(ctx, &state, &data.weekly_tasks).ok_or(())?;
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
        let mut inventory_awards = Vec::new();
        for award in &award_list {
            match award.r#type {
                1 | 2 => inventory_awards.push(award.clone()),
                4 => {}
                8 => {
                    if let Some(item) = weekly_core_award(ctx, doc, &mut state, award)? {
                        inventory_awards.push(item);
                    }
                }
                _ => return Err(()),
            }
        }
        let ledger = apply_drops(
            &inventory,
            &doc.inventory.clone().unwrap_or_default(),
            &inventory_awards,
        )?;
        let ships = grant_task_ships(ctx, doc, &award_list)?;
        weekly.reward_lv = target;
        state.weekly_order = None;
        state.weekly = Some(weekly);
        doc.inventory = Some(ledger);
        doc.tasks = Some(state);
        Ok::<_, ()>((award_list, ships))
    })?;
    Some(match result {
        Ok((award_list, ships)) => super::operations::with_ships(
            Sc20111 {
                result: 0,
                award_list,
            }
            .into(),
            ships,
        ),
        Err(_) => Sc20111 {
            result: 1,
            award_list: vec![],
        }
        .into(),
    })
}

#[cfg(test)]
mod weekly_tests {
    use super::*;
    #[test]
    fn jp_weekly_submissions_and_task_ship_rewards_persist() {
        let Some(dir) = std::env::var_os("SHOKAKU_TEST_GAMEDATA") else {
            return;
        };
        let data = crate::player::gamedata::GameData::load(dir).unwrap();
        let clock = crate::network::router::FixedClock(1_780_000_000);
        let now = clock.0;
        let region = crate::login::Region::Jp;
        let snapshot = crate::login::new_account::generate_created(
            crate::login::new_account::NewAccount {
                name: "Player".into(),
                ship_id: 301051,
                account_id: 77,
                now,
            },
            &data,
            region,
        )
        .unwrap();
        let path =
            std::env::temp_dir().join(format!("shokaku-audit-s06-{}.json", std::process::id()));
        std::fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":0,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
        let load = || {
            crate::player::state::PlayerState::load(
                &path,
                region,
                crate::player::commander_lookup::AuthenticatedProfile {
                    account_id: 77,
                    commander_id: 77,
                    level: 1,
                },
                snapshot.owned_ship_ids(),
            )
            .unwrap()
        };
        let player = load();
        let ctx = Ctx {
            player_state: Some(&player),
            grant: None,
            snapshot: Some(&snapshot),
            gamedata: Some(&data),
            clock: &clock,
        };
        let project = |tasks: Option<&TaskState>| {
            Sc20101::decode(
                project_weekly(
                    snapshot.payload(20101).unwrap(),
                    tasks,
                    now,
                    region,
                    1,
                    Some(&data),
                )
                .unwrap()
                .as_slice(),
            )
            .unwrap()
            .info
        };
        let initial = project(None);
        assert!(initial.task.contains(&WeeklyTask {
            id: 10001,
            progress: 0
        }));
        assert!(
            !initial
                .task
                .iter()
                .any(|task| task.id == 10002 || task.id == 10021)
        );
        assert_ne!(
            weekly_submit(&ctx, Commander(77), Cs20106 { id: 10001 })
                .unwrap()
                .result,
            0
        );
        let push = player
            .write(Some(77), |doc| {
                record_weekly_progress(&ctx, doc, &[(20, 5), (23, 1)]).ok_or(())
            })
            .unwrap()
            .ok()
            .unwrap();
        assert_eq!(push.packet_id, 20102);
        assert_eq!(
            Sc20102::decode(push.payload.as_slice()).unwrap().task,
            [
                WeeklyTask {
                    id: 10001,
                    progress: 5
                },
                WeeklyTask {
                    id: 10061,
                    progress: 1
                },
            ]
        );
        let single = weekly_submit(&ctx, Commander(77), Cs20106 { id: 10001 }).unwrap();
        assert_eq!(single.result, 0);
        assert_eq!(
            single.next,
            Some(WeeklyTask {
                id: 10002,
                progress: 5
            })
        );
        let failed = weekly_batch(
            &ctx,
            Commander(77),
            Cs20108 {
                id: vec![10002, 10002],
            },
        )
        .unwrap();
        assert_ne!(failed.result, 0);
        let batch = weekly_batch(
            &ctx,
            Commander(77),
            Cs20108 {
                id: vec![10002, 10061],
            },
        )
        .unwrap();
        assert_eq!((batch.result, batch.pt), (0, 30));
        assert_eq!(batch.next.len(), 2);
        let weekly = player
            .read(Some(77), |doc| project(doc.tasks.as_ref()))
            .unwrap();
        assert_eq!(weekly.pt, 40);
        assert_eq!(
            weekly
                .task
                .iter()
                .find(|task| task.id == 10003)
                .unwrap()
                .progress,
            5
        );

        player
            .write(Some(77), |doc| {
                let state = doc.tasks.as_mut().unwrap();
                let weekly = state.weekly.as_mut().unwrap();
                weekly.pt = 450;
                weekly.reward_lv = 150;
                let row = &data.tasks[&7];
                state.manual_insert(7, number(row, "target_num"), now, 0);
                Ok::<_, ()>(())
            })
            .unwrap()
            .ok()
            .unwrap();
        let submit_task = || submit(&ctx, Commander(77), Cs20011 { id_list: vec![7] }).unwrap();
        let batch = submit_task();
        assert_eq!(batch.response.id_list, [7]);
        assert!(batch.response.award_list.contains(&Dropinfo {
            r#type: 4,
            id: 100001,
            number: 1
        }));
        let read_ship = |pushes: &[crate::network::router::Push]| {
            let packet = pushes.iter().find(|push| push.packet_id == 12042).unwrap();
            let ships = Sc12042::decode(packet.payload.as_slice())
                .unwrap()
                .ship_list;
            assert_eq!(ships.len(), 1);
            assert_eq!(ships[0].template_id, 100001);
            ships[0].id
        };
        let task_ship = read_ship(&batch.pushes);
        assert!(submit_task().response.id_list.is_empty());
        let reward = || weekly_reward(&ctx, Commander(77), Cs20110 { id: 0 }).unwrap();
        let ship_reward = reward();
        assert_eq!(ship_reward.response.result, 0);
        let weekly_ship = read_ship(&ship_reward.pushes);
        assert_ne!(task_ship, weekly_ship);
        let core = reward();
        assert_eq!(core.response.result, 0);
        assert!(core.response.award_list.contains(&Dropinfo {
            r#type: 8,
            id: 59011,
            number: 125
        }));
        drop(player);
        let saved = load();
        let ctx = Ctx {
            player_state: Some(&saved),
            grant: None,
            snapshot: Some(&snapshot),
            gamedata: Some(&data),
            clock: &clock,
        };
        let reward = || weekly_reward(&ctx, Commander(77), Cs20110 { id: 0 }).unwrap();
        saved
            .read(Some(77), |doc| {
                let roster = crate::login::roster::Roster::new(&snapshot, None, doc);
                assert!(
                    roster
                        .owned_ids()
                        .is_superset(&BTreeSet::from([task_ship, weekly_ship]))
                );
                assert_eq!(
                    inv(&ctx)
                        .unwrap()
                        .effective(doc.inventory.as_ref().unwrap())
                        .balance(DropKind::Item, 59010),
                    125
                );
                assert_eq!(project(doc.tasks.as_ref()).reward_lv, 250);
                let bag = project_reward_limits(
                    snapshot.payload(15001).unwrap(),
                    &snapshot,
                    doc.tasks.as_ref(),
                    &data,
                    now,
                )
                .unwrap();
                assert!(
                    Sc15001::decode(bag.as_slice())
                        .unwrap()
                        .limit_list
                        .contains(&Iteminfo {
                            id: 59010,
                            count: 125
                        })
                );
            })
            .unwrap();
        for _ in 0..3 {
            assert_eq!(reward().response.result, 0);
        }
        let second_ship = read_ship(&reward().pushes);
        assert_ne!(second_ship, weekly_ship);
        assert_ne!(reward().response.result, 0);
        let build = crate::ship::build_retire::build_with_weekly(
            &ctx,
            Commander(77),
            Cs12002 {
                id: 2,
                count: 1,
                costtype: 0,
            },
        )
        .unwrap();
        assert_eq!(build.response.result, 0);
        let retire = crate::ship::build_retire::retire_with_weekly(
            &ctx,
            Commander(77),
            Cs12004 {
                ship_id_list: vec![weekly_ship],
            },
        )
        .unwrap();
        assert_eq!(retire.response.result, 0);
        for (push, id) in [(&build.pushes[0], 10041), (&retire.pushes[0], 10141)] {
            assert_eq!(push.packet_id, 20102);
            assert_eq!(
                Sc20102::decode(push.payload.as_slice()).unwrap().task,
                [WeeklyTask { id, progress: 1 }],
            );
        }
        drop(saved);
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_file(path.with_extension("redb")).unwrap();
        std::fs::remove_file(path.with_extension("redb.lock")).unwrap();
    }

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
            ..Default::default()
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
            project_weekly_rows(
                &base.encode_to_vec(),
                Some(&state),
                0,
                crate::login::Region::Jp,
                1,
                &rows,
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
            ..Default::default()
        };
        let base = Sc20101 {
            info: WeeklyInfo {
                task: vec![],
                pt: 0,
                reward_lv: 0,
            },
        };
        let rows = BTreeMap::from([
            (10021, serde_json::json!({"level": 8})),
            (10031, serde_json::json!({"level": 40})),
        ]);
        let before = Sc20101::decode(
            project_weekly_rows(
                &base.encode_to_vec(),
                Some(&state),
                monday + 604_799,
                crate::login::Region::Jp,
                8,
                &rows,
            )
            .unwrap()
            .as_slice(),
        )
        .unwrap();
        assert_eq!(before.info.pt, 80);
        let after = Sc20101::decode(
            project_weekly_rows(
                &base.encode_to_vec(),
                Some(&state),
                monday + 604_800,
                crate::login::Region::Jp,
                8,
                &rows,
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
