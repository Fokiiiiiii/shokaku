use crate::{
    network::router::{Commander, Ctx, Router},
    packet::Packet,
    proto::{Cs26111, Friendscore, Sc11003, Sc26112},
};
use prost::Message;

pub struct FriendRank;

impl Packet for FriendRank {
    const REQUEST: u16 = 26111;
    const RESPONSE: u16 = 26112;
    type Request = Cs26111;
    type Response = Sc26112;
}

pub fn router(router: Router) -> Router {
    router.authed::<FriendRank, _>(rank)
}

fn rank(ctx: &Ctx<'_>, commander: Commander, req: Cs26111) -> Option<Sc26112> {
    let player = ctx
        .snapshot
        .and_then(|snapshot| snapshot.frame(11003))
        .and_then(|frame| Sc11003::decode(frame.payload.as_slice()).ok());
    let ranks = ctx.player_state?.read(Some(commander.0), |doc| {
        let Some(score) = doc
            .mini_games
            .as_ref()
            .into_iter()
            .flat_map(|state| state.hubs.values())
            .flat_map(|hub| hub.maxscores.iter())
            .find(|score| score.game_id == req.gameid)
        else {
            return Vec::new();
        };
        let name = doc
            .commander
            .as_ref()
            .and_then(|commander| commander.name.clone())
            .or_else(|| player.as_ref().map(|player| player.name.clone()))
            .unwrap_or_default();
        let mut display = player
            .as_ref()
            .and_then(|player| player.display.clone())
            .unwrap_or_default();
        if let Some(skin) = doc
            .commander
            .as_ref()
            .and_then(|commander| commander.flagship_skin_id)
        {
            display.skin = skin;
        }
        if let Some(attire) = &doc.attire {
            if let Some(id) = attire.icon_frame {
                display.icon_frame = id;
            }
            if let Some(id) = attire.chat_frame {
                display.chat_frame = id;
            }
        }
        vec![Friendscore {
            id: doc.commander_id,
            name,
            score: score.first,
            display,
            time_data: score.second,
        }]
    })?;
    Some(Sc26112 { ranks })
}
