use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::store::StoreError,
    proto::{Cs11401, Sc11402},
};

pub struct ChangeChatRoom;

impl Packet for ChangeChatRoom {
    const REQUEST: u16 = 11401;
    const RESPONSE: u16 = 11402;
    type Request = Cs11401;
    type Response = Sc11402;
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs11401) -> Option<Sc11402> {
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |document| {
        if !valid_room_id(request.room_id) {
            return Err(());
        }
        document.chat_room_id = Some(request.room_id);
        Ok(())
    })?;
    let result = match result {
        Ok(()) => 0,
        Err(StoreError::Rejected(())) | Err(StoreError::Persist(_)) => 1,
    };
    Some(Sc11402 {
        result,
        room_id: request.room_id,
    })
}

const MAX_ROOM_ID: u32 = 99;

fn valid_room_id(room_id: u32) -> bool {
    room_id <= MAX_ROOM_ID
}

#[cfg(test)]
mod tests {
    use super::valid_room_id;

    #[test]
    fn chat_room_bounds_match_the_client_selector() {
        assert!(valid_room_id(0));
        assert!(valid_room_id(99));
        assert!(!valid_room_id(100));
    }
}
