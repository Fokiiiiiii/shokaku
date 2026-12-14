use crate::{
    login::{Region, monday_reference},
    network::router::Ctx,
    player::{
        document::{Dorm3dState, Dorm3dWeeklyTask},
        gamedata::GameData,
    },
    proto::{Dropinfo, Sc20001, TaskProgress, Taskinfo},
};
use prost::Message;
use serde_json::Value;

pub(crate) fn day(now: u32, region: Region) -> u32 {
    let anchor = i64::from(monday_reference(region));
    ((anchor + 43_200).div_euclid(86_400) + (i64::from(now) - anchor).div_euclid(86_400)).max(0)
        as u32
}

pub(crate) fn week(now: u32, region: Region) -> u32 {
    (day(now, region) + 3) / 7
}

pub(crate) fn region(ctx: &Ctx<'_>) -> Region {
    ctx.snapshot
        .map_or(Region::Jp, |snapshot| snapshot.region())
}

pub(crate) fn vigor_used(state: &Dorm3dState, now: u32, region: Region) -> u32 {
    let saved_week = if state.vigor_week == 0 && state.daily_vigor_day != 0 {
        state.daily_vigor_day.saturating_add(3) / 7
    } else {
        state.vigor_week
    };
    if saved_week != 0 && saved_week == week(now, region) {
        state.daily_vigor_used
    } else {
        0
    }
}

pub(crate) fn config(data: &GameData) -> Option<(u32, &Value, u32)> {
    let id = data.dorm3d_setting("drom3d_weekly_task")?;
    let row = data
        .dorm3d("task_data_template", id)
        .or_else(|| data.tasks.get(&id))?;
    (row.get("sub_type")?.as_u64()? == 500).then_some((
        id,
        row,
        u32::try_from(row.get("target_num")?.as_u64()?).ok()?,
    ))
}

fn current(
    stored: Option<&Dorm3dWeeklyTask>,
    base: Option<&Taskinfo>,
    id: u32,
    now: u32,
    region: Region,
) -> Dorm3dWeeklyTask {
    let current_week = week(now, region);
    if let Some(task) = stored.filter(|task| task.id == id) {
        if task.week == current_week {
            return task.clone();
        }
    } else if let Some(info) = base.filter(|info| {
        let stamp = info.accept_time.max(info.submit_time);
        stamp != 0 && week(stamp, region) == current_week
    }) {
        return Dorm3dWeeklyTask {
            id,
            progress: info.progress,
            submitted: info.submit_time,
            week: current_week,
            ..Default::default()
        };
    }
    Dorm3dWeeklyTask {
        id,
        week: current_week,
        ..Default::default()
    }
}

fn task(ctx: &Ctx<'_>, state: &Dorm3dState, id: u32) -> Dorm3dWeeklyTask {
    let base = ctx
        .snapshot
        .and_then(|s| s.payload(20001))
        .and_then(|bytes| Sc20001::decode(bytes).ok());
    current(
        state.weekly_task.as_ref(),
        base.as_ref()
            .and_then(|base| base.info.iter().find(|task| task.id == id)),
        id,
        ctx.clock.unix_seconds(),
        region(ctx),
    )
}

pub(crate) fn advance(ctx: &Ctx<'_>, state: &mut Dorm3dState) -> Option<TaskProgress> {
    let (id, _, target) = config(ctx.gamedata?)?;
    let mut task = task(ctx, state, id);
    let today = day(ctx.clock.unix_seconds(), region(ctx));
    if task.submitted != 0 || task.progress >= target || task.last_day == today {
        return None;
    }
    task.last_day = today;
    task.progress += 1;
    let progress = task.progress;
    state.weekly_task = Some(task);
    Some(TaskProgress { id, progress })
}

pub(crate) fn claim(ctx: &Ctx<'_>, state: &mut Dorm3dState) -> Option<Vec<Dropinfo>> {
    let (id, row, target) = config(ctx.gamedata?)?;
    let mut task = task(ctx, state, id);
    if task.submitted != 0 || task.progress < target {
        return None;
    }
    let drops = crate::activity::tasks::awards(row);
    if drops.is_empty() {
        return None;
    }
    for drop in &drops {
        if drop.r#type != 27 || drop.id == 0 || drop.number == 0 {
            return None;
        }
        super::room_and_favor_progress::grant_gift(ctx, state, drop.id, drop.number)?;
    }
    task.submitted = ctx.clock.unix_seconds().max(1);
    state.weekly_task = Some(task);
    Some(drops)
}

pub(crate) fn project(
    payload: &[u8],
    baseline: &[u8],
    state: Option<&Dorm3dState>,
    configured: Option<u32>,
    now: u32,
    region: Region,
) -> Option<Vec<u8>> {
    let stored = state.and_then(|state| state.weekly_task.as_ref());
    let Some(id) = configured.or_else(|| stored.map(|task| task.id)) else {
        return Some(payload.to_vec());
    };
    let baseline = Sc20001::decode(baseline).ok()?;
    let base = baseline.info.iter().find(|info| info.id == id);
    if stored.is_none() && base.is_some() {
        return Some(payload.to_vec());
    }
    let info = packet_entry(stored, base, id, now, region);
    let mut message = Sc20001::decode(payload).ok()?;
    if let Some(entry) = message.info.iter_mut().find(|entry| entry.id == id) {
        *entry = info;
    } else {
        message.info.push(info);
    }
    Some(message.encode_to_vec())
}

pub(crate) fn packet_entry(
    stored: Option<&Dorm3dWeeklyTask>,
    base: Option<&Taskinfo>,
    id: u32,
    now: u32,
    region: Region,
) -> Taskinfo {
    let task = current(stored, base, id, now, region);
    Taskinfo {
        id,
        progress: task.progress,
        accept_time: base
            .map(|info| info.accept_time)
            .filter(|&stamp| stamp != 0 && week(stamp, region) == task.week)
            .unwrap_or_else(|| crate::activity::tasks::week_start(now, region)),
        submit_time: task.submitted,
    }
}
