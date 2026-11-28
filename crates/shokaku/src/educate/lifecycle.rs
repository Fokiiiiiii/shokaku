use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::store::StoreError,
    proto::{
        ChildDrop, ChildItem, Cs27019, Cs27023, Cs27027, Cs27029, Sc27020, Sc27024, Sc27028,
        Sc27030,
    },
};
use prost::Message;

const INVALID: u32 = 1;
const TARGET_IDS: &[u32] = &[
    1, 2, 3, 4, 11, 12, 13, 14, 21, 22, 23, 24, 31, 32, 33, 34, 35, 36, 41, 42, 43, 44, 45, 46, 51,
    52, 53, 54, 55, 56,
];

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
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if !TARGET_IDS.contains(&request.id) {
            return Err(INVALID);
        }
        let mut child = child(document)?;
        if child.is_ending != 0 {
            return Err(INVALID);
        }
        child.target = request.id;
        document.educate = Some(child.encode_to_vec());
        Ok(())
    })?;
    Some(Sc27020 {
        result: store_result(result),
    })
}

pub fn submit_task(ctx: &Ctx<'_>, commander: Commander, request: Cs27023) -> Option<Sc27024> {
    let mut response = Sc27024 {
        result: INVALID,
        awards: Vec::new(),
    };
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let Some((_, system, _, drop_type, drop_id, amount)) =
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
        child.tasks.retain(|task| task.id != request.id);
        if request.system == 2 {
            child.had_target_stage_award = 1;
        }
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
        if request.spec_events_id == 0 {
            return Err(INVALID);
        }
        let mut child = child(document)?;
        if child.is_ending != 0 {
            return Err(INVALID);
        }
        if !child.spec_events.contains(&request.spec_events_id) {
            child.spec_events.push(request.spec_events_id);
        }
        child.home_events.retain(|id| *id != request.spec_events_id);
        document.educate = Some(child.encode_to_vec());
        Ok(())
    })?;
    Some(Sc27028 {
        result: store_result(result),
        drops: Vec::new(),
    })
}

pub fn reset(ctx: &Ctx<'_>, commander: Commander, request: Cs27029) -> Option<Sc27030> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.r#type != 1 {
            return Err(INVALID);
        }
        let previous = child(document)?;
        let mut fresh = crate::operations::challenge_requests::initial_child();
        fresh.new_game_plus_count = previous.new_game_plus_count.saturating_add(1);
        document.educate = Some(fresh.encode_to_vec());
        Ok(())
    })?;
    Some(Sc27030 {
        result: store_result(result),
    })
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
