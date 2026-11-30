use super::child_state::{INVALID, decode_child, store_result};
use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{ChildPlanCell, Cs27012, Sc27013},
};
use prost::Message;
use std::collections::BTreeSet;

pub struct SubmitPlans;
impl Packet for SubmitPlans {
    const REQUEST: u16 = 27012;
    const RESPONSE: u16 = 27013;
    type Request = Cs27012;
    type Response = Sc27013;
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
