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
const ENDING_PERSONALITIES: [Option<u32>; 11] = [
    Some(201),
    Some(201),
    Some(201),
    Some(203),
    Some(203),
    Some(203),
    Some(202),
    Some(202),
    Some(202),
    None,
    None,
];
const ENDING_CONDITIONS: &[&[(u32, u32)]] = &[
    &[(103, 3000), (101, 1600), (301, 320)],
    &[(104, 3000), (102, 1600), (304, 240)],
    &[(104, 4000), (302, 320)],
    &[(103, 3000), (104, 1600), (301, 240), (302, 80)],
    &[(104, 3000), (101, 1600), (303, 320)],
    &[(102, 3000), (104, 1600), (304, 320)],
    &[(101, 4000), (305, 320)],
    &[(102, 3000), (103, 1600), (306, 320)],
    &[(101, 3000), (102, 1600), (306, 240), (305, 80)],
    &[(101, 1000), (102, 1000), (103, 1000), (104, 1000)],
    &[],
];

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
    let child = ctx
        .player_state?
        .read(Some(commander.0), |document| {
            document
                .educate
                .as_deref()
                .map(|data| decode_child(Some(data)))
                .transpose()
        })?
        .ok()?;
    let Some(child) = child else {
        return Some(Sc27011 {
            endings: Vec::new(),
            qualifieds: Vec::new(),
        });
    };
    let qualifieds = ENDING_CONDITIONS
        .iter()
        .enumerate()
        .filter(|(index, conditions)| {
            conditions.iter().all(|(id, required)| {
                child
                    .attrs
                    .iter()
                    .find(|attr| attr.id == *id)
                    .is_some_and(|attr| attr.val >= *required)
            }) && ENDING_PERSONALITIES[*index]
                .is_none_or(|personality| personality_matches(&child, personality))
        })
        .map(|(index, _)| index as u32 + 1)
        .collect();
    Some(Sc27011 {
        endings: child.realized_wish,
        qualifieds,
    })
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

fn personality_matches(child: &ChildInfo, expected: u32) -> bool {
    let personality = [201, 202, 203]
        .into_iter()
        .max_by_key(|id| {
            child
                .attrs
                .iter()
                .find(|attr| attr.id == *id)
                .map_or(0, |attr| attr.val)
        })
        .unwrap_or_default();
    expected == personality
}

fn store_result(result: Result<(), StoreError<u32>>) -> u32 {
    match result {
        Ok(()) => 0,
        Err(StoreError::Rejected(code)) => code,
        Err(StoreError::Persist(_)) => INVALID,
    }
}
