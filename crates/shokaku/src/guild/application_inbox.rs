use super::guild_profile::guild_id;
use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{self, Cs60003, Sc60004},
};
use prost::Message;

pub struct GuildRequests;

impl Packet for GuildRequests {
    const REQUEST: u16 = 60003;
    const RESPONSE: u16 = 60004;
    type Request = Cs60003;
    type Response = Sc60004;
}

pub fn requests(ctx: &Ctx<'_>, commander: Commander, request: Cs60003) -> Option<Sc60004> {
    if request.id == 0 {
        return None;
    }
    let request_list = ctx
        .player_state
        .and_then(|state| {
            state.read(Some(commander.0), |doc| {
                if guild_id(doc) != Some(request.id) {
                    return Vec::new();
                }
                doc.guild_incoming
                    .get(&request.id)
                    .into_iter()
                    .flat_map(|incoming| incoming.iter())
                    .filter_map(|(id, bytes)| {
                        proto::MsgInfo::decode(bytes.as_slice())
                            .ok()
                            .filter(|msg| msg.player.id == *id)
                    })
                    .collect()
            })
        })
        .unwrap_or_default();
    Some(Sc60004 { request_list })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::router::FixedClock;

    #[test]
    fn guild_request_lookup_returns_the_empty_list_for_a_valid_guild() {
        let clock = FixedClock(0);
        let ctx = Ctx {
            player_state: None,
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let response = requests(&ctx, Commander(1), crate::proto::Cs60003 { id: 1 }).unwrap();
        assert!(response.request_list.is_empty());
        assert!(requests(&ctx, Commander(1), crate::proto::Cs60003 { id: 0 }).is_none());
    }
}
