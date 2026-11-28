use crate::{
    fleet::technology_start::TechnologyResearchState,
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{
        Cs63003, Cs63005, Cs63007, Cs63009, Dropinfo, Sc63004, Sc63006, Sc63008, Sc63010,
        Technologyinfo, Technologyrefresh,
    },
};

const INVALID: u32 = 1;
const RESEARCH_POOL_ID: u32 = 2;
const REFRESH_TYPE: u32 = 1;
const SERVER_DAY_OFFSET_SECONDS: u32 = 8 * 60 * 60;
const MAX_FOCUS: u32 = 9;
const FINISH_REWARD_COINS: u32 = 1_000;
const OFFER_CANDIDATES: [u32; 15] = [1, 2, 3, 4, 11, 12, 13, 14, 15, 16, 17, 18, 21, 22, 23];

pub struct FinishResearch;
impl Packet for FinishResearch {
    const REQUEST: u16 = 63003;
    const RESPONSE: u16 = 63004;
    type Request = Cs63003;
    type Response = Sc63004;
}

pub struct StopResearch;
impl Packet for StopResearch {
    const REQUEST: u16 = 63005;
    const RESPONSE: u16 = 63006;
    type Request = Cs63005;
    type Response = Sc63006;
}

pub struct RefreshResearch;
impl Packet for RefreshResearch {
    const REQUEST: u16 = 63007;
    const RESPONSE: u16 = 63008;
    type Request = Cs63007;
    type Response = Sc63008;
}

pub struct SetResearchFocus;
impl Packet for SetResearchFocus {
    const REQUEST: u16 = 63009;
    const RESPONSE: u16 = 63010;
    type Request = Cs63009;
    type Response = Sc63010;
}

pub(crate) fn next_offers(state: &mut TechnologyResearchState, seed: u32) -> Vec<u32> {
    let mut candidates = OFFER_CANDIDATES;
    let mut random = seed ^ state.candidate_cursor.wrapping_mul(0x9e37_79b9);
    if random == 0 {
        random = 0xa341_316c;
    }
    for index in (1..candidates.len()).rev() {
        random ^= random << 13;
        random ^= random >> 17;
        random ^= random << 5;
        candidates.swap(index, random as usize % (index + 1));
    }
    let offers = candidates[..5].to_vec();
    state.candidate_cursor = state.candidate_cursor.wrapping_add(1);
    state.offers = offers.clone();
    offers
}

pub(crate) fn refresh_list(state: &TechnologyResearchState) -> Vec<Technologyrefresh> {
    if state.offers.is_empty() {
        return Vec::new();
    }
    vec![Technologyrefresh {
        id: RESEARCH_POOL_ID,
        target: state.focus,
        technologys: state
            .offers
            .iter()
            .map(|id| Technologyinfo { id: *id, time: 0 })
            .collect(),
    }]
}

pub fn finish(ctx: &Ctx<'_>, commander: Commander, req: Cs63003) -> Option<Sc63004> {
    let now = ctx.clock.unix_seconds();
    let snapshot = ctx.snapshot?;
    let resources = &snapshot.frame(11003)?.payload;
    let items = &snapshot.frame(15001)?.payload;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.technology_research.get_or_insert_with(Default::default);
        if state.tech_id != req.tech_id
            || state.refresh_id != req.refresh_id
            || state.finish_time == 0
            || state.finish_time > now
        {
            return Err(());
        }
        let inventory =
            crate::inventory::ledger::Inventory::from_login(resources, items).ok_or(())?;
        let ledger = doc.inventory.get_or_insert_with(Default::default);
        *ledger = inventory
            .grant(
                ledger,
                &[crate::inventory::ledger::Drop {
                    kind: crate::inventory::ledger::DropKind::Resource,
                    id: 1,
                    count: u64::from(FINISH_REWARD_COINS),
                }],
            )
            .map_err(|_| ())?;
        state.tech_id = 0;
        state.refresh_id = 0;
        state.finish_time = 0;
        next_offers(state, now);
        Ok(refresh_list(state))
    })?;
    Some(match result {
        Ok(refresh_list) => Sc63004 {
            result: 0,
            common_list: vec![Dropinfo {
                r#type: 1,
                id: 1,
                number: FINISH_REWARD_COINS,
            }],
            refresh_list,
            drop_list: Vec::new(),
            catchup_list: Vec::new(),
            catchupact_list: Vec::new(),
        },
        Err(_) => Sc63004 {
            result: INVALID,
            common_list: Vec::new(),
            refresh_list: Vec::new(),
            drop_list: Vec::new(),
            catchup_list: Vec::new(),
            catchupact_list: Vec::new(),
        },
    })
}

pub fn stop(ctx: &Ctx<'_>, commander: Commander, req: Cs63005) -> Option<Sc63006> {
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.technology_research.get_or_insert_with(Default::default);
        if state.tech_id != req.tech_id
            || state.refresh_id != req.refresh_id
            || state.finish_time == 0
            || state.finish_time <= now
        {
            return Err(());
        }
        state.tech_id = 0;
        state.refresh_id = 0;
        state.finish_time = 0;
        Ok(())
    })?;
    Some(Sc63006 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

pub fn refresh(ctx: &Ctx<'_>, commander: Commander, req: Cs63007) -> Option<Sc63008> {
    let now = ctx.clock.unix_seconds();
    let today = now.saturating_add(SERVER_DAY_OFFSET_SECONDS) / 86_400;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.technology_research.get_or_insert_with(Default::default);
        if req.r#type != REFRESH_TYPE
            || state.tech_id != 0
            || (state.refreshed_day != 0 && state.refreshed_day == today)
        {
            return Err(());
        }
        state.refreshed_day = today;
        next_offers(state, now);
        Ok(refresh_list(state))
    })?;
    Some(match result {
        Ok(refresh_list) => Sc63008 {
            result: 0,
            refresh_list,
        },
        Err(_) => Sc63008 {
            result: INVALID,
            refresh_list: Vec::new(),
        },
    })
}

pub fn set_focus(ctx: &Ctx<'_>, commander: Commander, req: Cs63009) -> Option<Sc63010> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if req.id != RESEARCH_POOL_ID || req.target > MAX_FOCUS {
            return Err(());
        }
        let state = doc.technology_research.get_or_insert_with(Default::default);
        state.focus = req.target;
        Ok(())
    })?;
    Some(Sc63010 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offer_rotation_is_deterministic_and_persisted_in_state() {
        let mut state = TechnologyResearchState::default();
        let first = next_offers(&mut state, 1_700_000_000);
        let second = next_offers(&mut state, 1_700_000_000);
        assert_eq!(first.len(), 5);
        assert_eq!(second.len(), 5);
        assert!(first.iter().all(|id| OFFER_CANDIDATES.contains(id)));
        assert!(second.iter().all(|id| OFFER_CANDIDATES.contains(id)));
        assert_eq!(refresh_list(&state)[0].target, 0);
    }
}
