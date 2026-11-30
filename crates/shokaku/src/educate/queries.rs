use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::store::StoreError,
    proto::{
        ChildInfo, ChildPlanCell, Cs27010, Cs27012, Cs27014, Cs27016, Sc27011, Sc27013, Sc27015,
        Sc27017,
    },
};
use prost::Message;
use std::collections::BTreeSet;

const INVALID: u32 = 1;

pub struct GetEndings;
impl Packet for GetEndings {
    const REQUEST: u16 = 27010;
    const RESPONSE: u16 = 27011;
    type Request = Cs27010;
    type Response = Sc27011;
}

pub struct SubmitPlans;
impl Packet for SubmitPlans {
    const REQUEST: u16 = 27012;
    const RESPONSE: u16 = 27013;
    type Request = Cs27012;
    type Response = Sc27013;
}

pub struct GetEvents;
impl Packet for GetEvents {
    const REQUEST: u16 = 27014;
    const RESPONSE: u16 = 27015;
    type Request = Cs27014;
    type Response = Sc27015;
}

pub struct TriggerEvent;
impl Packet for TriggerEvent {
    const REQUEST: u16 = 27016;
    const RESPONSE: u16 = 27017;
    type Request = Cs27016;
    type Response = Sc27017;
}

pub fn get_endings(ctx: &Ctx<'_>, commander: Commander, request: Cs27010) -> Option<Sc27011> {
    if request.r#type != 0 {
        return Some(Sc27011 {
            endings: Vec::new(),
            qualifieds: Vec::new(),
        });
    }
    ctx.player_state?.read(Some(commander.0), |document| {
        let mut collection = document.educate_endings.clone().unwrap_or_default();
        if document.educate.is_some() {
            let child = decode_child(document.educate.as_deref()).ok()?;
            collection.unlocked.extend(child.realized_wish);
        }
        Some(Sc27011 {
            endings: collection.completed.into_iter().collect(),
            qualifieds: collection.unlocked.into_iter().collect(),
        })
    })?
}

pub fn submit_plans(ctx: &Ctx<'_>, commander: Commander, request: Cs27012) -> Option<Sc27013> {
    let mut response = Sc27013 {
        result: INVALID,
        plans: Vec::new(),
    };
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let mut child = decode_child(document.educate.as_deref())?;
        if child.is_ending != 0 || !valid_plan_cells(&request.plans) {
            return Err(INVALID);
        }
        child.plans = request.plans.clone();
        document.educate = Some(child.encode_to_vec());
        response.plans = request.plans;
        Ok(())
    })?;
    response.result = store_result(result);
    if response.result != 0 {
        response.plans.clear();
    }
    Some(response)
}

pub fn get_events(ctx: &Ctx<'_>, commander: Commander, request: Cs27014) -> Option<Sc27015> {
    let mut response = Sc27015 {
        result: INVALID,
        events: Vec::new(),
    };
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.r#type != 0 {
            return Err(INVALID);
        }
        let child = decode_child(document.educate.as_deref())?;
        response.events = child.home_events;
        Ok(())
    })?;
    response.result = store_result(result);
    if response.result != 0 {
        response.events.clear();
    }
    Some(response)
}

pub fn trigger_event(ctx: &Ctx<'_>, commander: Commander, request: Cs27016) -> Option<Sc27017> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let mut child = decode_child(document.educate.as_deref())?;
        let Some(index) = child
            .home_events
            .iter()
            .position(|id| *id == request.eventid)
        else {
            return Err(INVALID);
        };
        child.home_events.remove(index);
        document.educate = Some(child.encode_to_vec());
        Ok(())
    })?;
    Some(Sc27017 {
        result: store_result(result),
        drops: Vec::new(),
    })
}

fn decode_child(data: Option<&[u8]>) -> Result<ChildInfo, u32> {
    let bytes = data.ok_or(INVALID)?;
    let child = ChildInfo::decode(bytes).map_err(|_| INVALID)?;
    if !crate::operations::challenge_requests::valid_educate_state(&child.encode_to_vec()) {
        return Err(INVALID);
    }
    Ok(child)
}

fn valid_plan_cells(plans: &[ChildPlanCell]) -> bool {
    let mut occupied = BTreeSet::new();
    plans.iter().all(|cell| {
        if !(1..=6).contains(&cell.day) || !(1..=3).contains(&cell.index) || cell.value.len() > 1 {
            return false;
        }
        if !occupied.insert((cell.day, cell.index)) {
            return false;
        }
        cell.value.first().is_none_or(|value| {
            value.plan_id.unwrap_or_default() != 0
                || value.event_id.unwrap_or_default() != 0
                || value.spec_event_id.unwrap_or_default() != 0
        })
    })
}

fn store_result(result: Result<(), StoreError<u32>>) -> u32 {
    match result {
        Ok(()) => 0,
        Err(StoreError::Rejected(code)) => code,
        Err(StoreError::Persist(_)) => INVALID,
    }
}
