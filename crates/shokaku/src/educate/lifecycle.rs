use crate::{
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::store::StoreError,
    proto::{
        ChildDrop, ChildItem, ChildTask, Cs27019, Cs27023, Cs27027, Cs27029, Sc27020, Sc27024,
        Sc27028, Sc27030,
    },
};
use prost::Message;

const INVALID: u32 = 1;
fn target_tasks(id: u32) -> Option<std::ops::RangeInclusive<u32>> {
    let (first, count) = match id {
        1..=4 => (1001 + 10 * (id - 1), 7),
        11 => (2001, 7),
        12 => (2011, 7),
        13 => (2031, 7),
        14 => (2021, 7),
        21..=24 => (3001 + 10 * (id - 21), 10),
        31..=36 | 41..=46 | 51..=56 => (
            4001 + 20 * (id % 10 - 1),
            if id % 10 == 1 { 12 } else { 13 },
        ),
        _ => return None,
    };
    Some(first..=first + count - 1)
}

#[derive(Clone, PartialEq, Message)]
struct TargetTasks {
    #[prost(message, repeated, tag = "1")]
    tasks: Vec<ChildTask>,
}

pub struct SetTarget;
impl Packet for SetTarget {
    const REQUEST: u16 = 27019;
    const RESPONSE: u16 = 27020;
    type Request = Cs27019;
    type Response = Sc27020;
}

pub struct SubmitTask;
impl Packet for SubmitTask {
    const REQUEST: u16 = 27023;
    const RESPONSE: u16 = 27024;
    type Request = Cs27023;
    type Response = Sc27024;
}

pub struct TriggerSpecEvent;
impl Packet for TriggerSpecEvent {
    const REQUEST: u16 = 27027;
    const RESPONSE: u16 = 27028;
    type Request = Cs27027;
    type Response = Sc27028;
}

pub struct Reset;
impl Packet for Reset {
    const REQUEST: u16 = 27029;
    const RESPONSE: u16 = 27030;
    type Request = Cs27029;
    type Response = Sc27030;
}

pub fn set_target(ctx: &Ctx<'_>, commander: Commander, request: Cs27019) -> Option<Sc27020> {
    set_target_with_pushes(ctx, commander, request).map(|reply| reply.response)
}

pub(crate) fn set_target_with_pushes(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs27019,
) -> Option<Reply<Sc27020>> {
    let mut tasks = Vec::new();
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let ids = target_tasks(request.id).ok_or(INVALID)?;
        let mut child = child(document)?;
        if child.is_ending != 0 {
            return Err(INVALID);
        }
        if child.target == request.id {
            return Ok(());
        }
        if let Some(previous) = target_tasks(child.target) {
            child.tasks.retain(|task| !previous.contains(&task.id));
        }
        child.target = request.id;
        child.had_target_stage_award = 0;
        tasks = ids.map(|id| ChildTask { id, progress: 0 }).collect();
        child.tasks.extend(tasks.iter().cloned());
        document.educate = Some(child.encode_to_vec());
        Ok(())
    })?;
    let result = store_result(result);
    let reply = Reply::from(Sc27020 { result });
    Some(if result == 0 && !tasks.is_empty() {
        reply.with_push(27021, &TargetTasks { tasks })
    } else {
        reply
    })
}

pub fn submit_task(ctx: &Ctx<'_>, commander: Commander, request: Cs27023) -> Option<Sc27024> {
    let mut response = Sc27024 {
        result: INVALID,
        awards: Vec::new(),
    };
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let Some((_, system, required, drop_type, drop_id, amount)) =
            crate::educate::task_rewards::TASK_REWARDS
                .iter()
                .find(|(id, _, _, _, _, _)| *id == request.id)
        else {
            return Err(INVALID);
        };
        if request.system != *system {
            return Err(INVALID);
        }
        let mut child = child(document)?;
        if child.is_ending != 0 {
            return Err(INVALID);
        }
        if request.system == 2
            && !child
                .tasks
                .iter()
                .any(|task| task.id == request.id && task.progress >= *required)
        {
            return Err(INVALID);
        }
        child.tasks.retain(|task| task.id != request.id);
        let award = ChildDrop {
            r#type: *drop_type,
            id: *drop_id,
            number: *amount as i32,
        };
        apply_task_award(&mut child, &award);
        response.awards.push(award);
        document.educate = Some(child.encode_to_vec());
        Ok(())
    })?;
    response.result = store_result(result);
    if response.result != 0 {
        response.awards.clear();
    }
    Some(response)
}

fn apply_task_award(child: &mut crate::proto::ChildInfo, award: &ChildDrop) {
    match award.r#type {
        2 => match award.id {
            1 => child.money = child.money.saturating_add_signed(award.number).min(99_999),
            2 => child.mood = child.mood.saturating_add_signed(award.number).min(100),
            3 => child.site_number = child.site_number.saturating_add_signed(award.number),
            4 => child.favor.exp = child.favor.exp.saturating_add_signed(award.number),
            _ => {}
        },
        3 => {
            if let Some(item) = child.items.iter_mut().find(|item| item.id == award.id) {
                item.num = item.num.saturating_add_signed(award.number);
            } else if award.number > 0 {
                child.items.push(ChildItem {
                    id: award.id,
                    num: award.number as u32,
                });
            }
        }
        _ => {}
    }
}

pub fn trigger_spec_event(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs27027,
) -> Option<Sc27028> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let Some(event) = ctx
            .gamedata
            .and_then(|data| data.world_config("child_event_special", request.spec_events_id))
        else {
            return Err(INVALID);
        };
        let event_type = event
            .get("type")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0);
        if request.spec_events_id == 0 || event_type == 1 {
            return Err(INVALID);
        }
        let mut child = child(document)?;
        if child.is_ending != 0
            || child.spec_events.contains(&request.spec_events_id)
            || !special_event_time_open(event.get("date"), &child.cur_time)
            || event
                .get("child_attr2")
                .and_then(serde_json::Value::as_u64)
                .is_some_and(|expected| {
                    expected != 0 && expected != u64::from(educate_personality(&child))
                })
        {
            return Err(INVALID);
        }
        child.spec_events.push(request.spec_events_id);
        document.educate = Some(child.encode_to_vec());
        Ok(())
    })?;
    Some(Sc27028 {
        result: store_result(result),
        drops: Vec::new(),
    })
}

pub(super) fn educate_personality(child: &crate::proto::ChildInfo) -> u32 {
    [201, 202, 203]
        .into_iter()
        .rev()
        .max_by_key(|id| {
            child
                .attrs
                .iter()
                .find(|attr| attr.id == *id)
                .map_or(0, |attr| attr.val)
        })
        .unwrap_or_default()
}

pub(super) fn special_event_time_open(
    date: Option<&serde_json::Value>,
    time: &crate::proto::ChildTime,
) -> bool {
    let Some(bounds) = date.and_then(serde_json::Value::as_array) else {
        return true;
    };
    if bounds.len() < 2 {
        return true;
    }
    let point = |value: &serde_json::Value, end: bool| {
        let values = value.as_array()?;
        let month = u32::try_from(values.first()?.as_u64()?).ok()?;
        let week = values
            .get(1)
            .and_then(serde_json::Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())
            .unwrap_or(if end { 4 } else { 1 });
        let day = values
            .get(2)
            .and_then(serde_json::Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())
            .unwrap_or(if end { 7 } else { 1 });
        Some((month, week, day))
    };
    let (Some(start), Some(end)) = (point(&bounds[0], false), point(&bounds[1], true)) else {
        return true;
    };
    let current = (time.month, time.week, time.day);
    start <= current && current <= end
}

pub fn reset(ctx: &Ctx<'_>, commander: Commander, request: Cs27029) -> Option<Sc27030> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.r#type != 1 {
            return Err(INVALID);
        }
        restart_run(document, true)
    })?;
    Some(Sc27030 {
        result: store_result(result),
    })
}

pub(super) fn restart_run(
    document: &mut crate::player::document::PlayerDocument,
    next_run: bool,
) -> Result<(), u32> {
    if document.educate.is_none() && !next_run {
        document.educate =
            Some(crate::operations::challenge_requests::initial_child().encode_to_vec());
        return Ok(());
    }
    let previous = child(document)?;
    let mut fresh = crate::operations::challenge_requests::initial_child();
    fresh.new_game_plus_count = previous
        .new_game_plus_count
        .saturating_add(u32::from(next_run));
    fresh.user_name = previous.user_name;
    fresh.memorys = previous.memorys;
    fresh.polaroids = previous.polaroids;
    fresh.ending_buy_count = previous.ending_buy_count;
    fresh.memory_buy_count = previous.memory_buy_count;
    fresh.polaroid_buy_count = previous.polaroid_buy_count;
    fresh.is_special_secretary_valid = previous.is_special_secretary_valid;
    super::preserve_legacy_endings(document, previous.realized_wish);
    document.educate = Some(fresh.encode_to_vec());
    Ok(())
}

fn child(
    document: &crate::player::document::PlayerDocument,
) -> Result<crate::proto::ChildInfo, u32> {
    let data = document.educate.as_deref().ok_or(INVALID)?;
    let value = crate::proto::ChildInfo::decode(data).map_err(|_| INVALID)?;
    if !crate::operations::challenge_requests::valid_educate_state(&value.encode_to_vec()) {
        return Err(INVALID);
    }
    Ok(value)
}

fn store_result(result: Result<(), StoreError<u32>>) -> u32 {
    match result {
        Ok(()) => 0,
        Err(StoreError::Rejected(code)) => code,
        Err(StoreError::Persist(_)) => INVALID,
    }
}
