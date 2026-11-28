use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs11021, Sc11022},
};

const INVALID_OPERATION: u32 = 1;
const DATABASE_ERROR: u32 = 11;

pub struct CancelCommonFlag;

impl Packet for CancelCommonFlag {
    const REQUEST: u16 = 11021;
    const RESPONSE: u16 = 11022;
    type Request = Cs11021;
    type Response = Sc11022;
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs11021) -> Option<Sc11022> {
    if request.flag_id == 0 {
        return Some(Sc11022 {
            result: INVALID_OPERATION,
        });
    }
    let Some(state) = ctx.player_state else {
        return Some(Sc11022 {
            result: DATABASE_ERROR,
        });
    };
    let result = state.write(Some(commander.0), |doc| {
        let profile = doc
            .main_profile
            .get_or_insert_with(crate::player::profile::MainProfileState::default);
        profile.common_flags.remove(&request.flag_id);
        profile.cancelled_common_flags.insert(request.flag_id);
        if profile.valid() { Ok(()) } else { Err(()) }
    });
    let result = match result {
        Some(Ok(())) => 0,
        Some(Err(crate::player::store::StoreError::Rejected(()))) => INVALID_OPERATION,
        Some(Err(crate::player::store::StoreError::Persist(_))) | None => DATABASE_ERROR,
    };
    Some(Sc11022 { result })
}
