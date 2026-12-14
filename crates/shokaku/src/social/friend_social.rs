use crate::{
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::store::StoreError,
    proto::*,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const MAX_FRIENDS: usize = 50;
const RESULT_OK: u32 = 0;
const RESULT_ALREADY_PENDING: u32 = 1;
const RESULT_LIMIT: u32 = 6;
const RESULT_INVALID: u32 = 9;
const MAX_REQUEST_TEXT_CHARS: usize = 20;

pub struct Search;
impl Packet for Search {
    const REQUEST: u16 = 50001;
    const RESPONSE: u16 = 50002;
    type Request = Cs50001;
    type Response = Sc50002;
}

pub struct SendRequest;
impl Packet for SendRequest {
    const REQUEST: u16 = 50003;
    const RESPONSE: u16 = 50004;
    type Request = Cs50003;
    type Response = Sc50004;
}

pub struct AcceptRequest;
impl Packet for AcceptRequest {
    const REQUEST: u16 = 50006;
    const RESPONSE: u16 = 50007;
    type Request = Cs50006;
    type Response = Sc50007;
}

pub struct RejectRequest;
impl Packet for RejectRequest {
    const REQUEST: u16 = 50009;
    const RESPONSE: u16 = 50010;
    type Request = Cs50009;
    type Response = Sc50010;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FriendSocialState {
    #[serde(default)]
    pub friends: Vec<Vec<u8>>,
    #[serde(default)]
    pub requests: Vec<Vec<u8>>,
    #[serde(default)]
    pub outgoing: BTreeSet<u32>,
    #[serde(default)]
    pub blacklist: Vec<Vec<u8>>,
}

impl FriendSocialState {
    pub(crate) fn import(bytes: &[u8]) -> Option<Self> {
        let packet = Sc50000::decode(bytes).ok()?;
        if packet.encode_to_vec() != bytes {
            return None;
        }
        let state = Self {
            friends: packet
                .friend_list
                .iter()
                .map(Message::encode_to_vec)
                .collect(),
            requests: packet
                .request_list
                .iter()
                .map(Message::encode_to_vec)
                .collect(),
            ..Default::default()
        };
        state.valid().then_some(state)
    }
    pub fn valid(&self) -> bool {
        self.friends.len() <= 1024
            && self.requests.len() <= 1024
            && self.outgoing.len() <= 1024
            && self.outgoing.iter().all(|id| *id != 0)
            && self.blacklist.len() <= 1024
            && self.blacklist.iter().all(|bytes| {
                PlayerInfo::decode(bytes.as_slice())
                    .is_ok_and(|player| player.id != 0 && !player.name.is_empty())
            })
            && self.friends.iter().all(|bytes| {
                FriendInfo::decode(bytes.as_slice())
                    .is_ok_and(|info| info.id != 0 && !info.name.is_empty())
            })
            && self.requests.iter().all(|bytes| {
                MsgInfo::decode(bytes.as_slice()).is_ok_and(|info| info.player.id != 0)
            })
    }

    fn from_snapshot(ctx: &Ctx<'_>) -> Option<Self> {
        let snapshot = ctx.snapshot?;
        let mut state = Self::default();
        if let Some(bytes) = snapshot.payload(50000) {
            let login = Sc50000::decode(bytes).ok()?;
            state.friends = login
                .friend_list
                .into_iter()
                .map(|friend| friend.encode_to_vec())
                .collect();
            state.requests = login
                .request_list
                .into_iter()
                .map(|request| request.encode_to_vec())
                .collect();
        }
        Some(state)
    }
}

fn current_player(ctx: &Ctx<'_>, commander: Commander) -> Option<(u32, DetailInfo)> {
    let snapshot = ctx.snapshot?;
    let profile = Sc11003::decode(snapshot.payload(11003)?).ok()?;
    let own_id = ctx
        .player_state?
        .read(Some(commander.0), |doc| doc.commander_id)?;
    if profile.id != own_id || own_id == 0 {
        return None;
    }
    let player = DetailInfo {
        id: profile.id,
        name: profile.name,
        title: 0,
        lv: profile.level,
        ship_count: profile.ship_count,
        collection_count: 0,
        pvp_attack_count: profile.pvp_attack_count,
        pvp_win_count: profile.pvp_win_count,
        collect_attack_count: profile.collect_attack_count,
        attack_count: profile.attack_count,
        win_count: profile.win_count,
        adv: profile.adv,
        online: 0,
        pre_online_time: 0,
        score: 0,
        medal_id: Vec::new(),
        display: profile.display,
    };
    Some((own_id, player))
}

pub fn search(ctx: &Ctx<'_>, commander: Commander, req: Cs50001) -> Option<Sc50002> {
    let Some((own_id, player)) = current_player(ctx, commander) else {
        return Some(Sc50002 {
            result: RESULT_INVALID,
            player: None,
        });
    };
    let keyword = req.keyword.trim();
    let matches_self = match req.r#type {
        0 => keyword.parse::<u32>().ok() == Some(own_id),
        1 => !keyword.is_empty() && keyword == player.name,
        _ => false,
    };
    if matches_self {
        return Some(Sc50002 {
            result: RESULT_OK,
            player: Some(player),
        });
    }
    if let Some(friend) = super::friend_directory::social_state(ctx, commander)?
        .friends
        .iter()
        .filter_map(|bytes| FriendInfo::decode(bytes.as_slice()).ok())
        .find(|friend| match req.r#type {
            0 => keyword.parse::<u32>().ok() == Some(friend.id),
            1 => !keyword.is_empty() && keyword == friend.name,
            _ => false,
        })
    {
        return Some(Sc50002 {
            result: RESULT_OK,
            player: Some(DetailInfo {
                id: friend.id,
                name: friend.name,
                lv: friend.lv,
                adv: friend.adv,
                display: friend.display,
                online: friend.online,
                pre_online_time: friend.pre_online_time,
                ..Default::default()
            }),
        });
    }
    let rival = ctx.player_state?.read(Some(commander.0), |doc| {
        doc.exercise_rivals
            .as_deref()
            .unwrap_or_default()
            .iter()
            .find(|rival| match req.r#type {
                0 => keyword.parse::<u32>().ok() == Some(rival.id),
                1 => !keyword.is_empty() && keyword == rival.name,
                _ => false,
            })
            .map(|rival| DetailInfo {
                id: rival.id,
                name: rival.name.clone(),
                title: 0,
                lv: rival.level,
                ship_count: 0,
                collection_count: 0,
                pvp_attack_count: 0,
                pvp_win_count: 0,
                collect_attack_count: 0,
                attack_count: 0,
                win_count: 0,
                adv: String::new(),
                online: 0,
                pre_online_time: 0,
                score: rival.score,
                medal_id: Vec::new(),
                display: None,
            })
    })?;
    Some(if let Some(rival) = rival {
        Sc50002 {
            result: RESULT_OK,
            player: Some(rival),
        }
    } else {
        Sc50002 {
            result: RESULT_INVALID,
            player: None,
        }
    })
}

fn update<R>(
    ctx: &Ctx<'_>,
    commander: Commander,
    f: impl FnOnce(&mut FriendSocialState) -> R,
) -> Option<Result<R, StoreError<()>>> {
    let state = ctx.player_state?;
    let seed = FriendSocialState::from_snapshot(ctx)?;
    state.write(Some(commander.0), move |doc| {
        let social = doc.friend_social.get_or_insert(seed);
        Ok::<_, ()>(f(social))
    })
}

fn request_id(bytes: &[u8]) -> Option<u32> {
    Some(MsgInfo::decode(bytes).ok()?.player.id)
}

pub fn send_request(ctx: &Ctx<'_>, commander: Commander, req: Cs50003) -> Option<Sc50004> {
    let (own_id, _) = current_player(ctx, commander)?;
    let result = update(ctx, commander, |social| {
        if req.id == 0
            || req.id == own_id
            || req.content.chars().count() > MAX_REQUEST_TEXT_CHARS
            || req.content.chars().any(char::is_control)
        {
            return RESULT_INVALID;
        }
        if social.friends.len() >= MAX_FRIENDS {
            return RESULT_LIMIT;
        }
        if social
            .friends
            .iter()
            .filter_map(|bytes| FriendInfo::decode(bytes.as_slice()).ok())
            .any(|friend| friend.id == req.id)
            || !social.outgoing.insert(req.id)
        {
            return RESULT_ALREADY_PENDING;
        }
        RESULT_OK
    })?;
    Some(Sc50004 {
        result: if result.is_ok() {
            result.ok()?
        } else {
            RESULT_INVALID
        },
    })
}

fn accept(social: &mut FriendSocialState, id: u32) -> Result<FriendInfo, u32> {
    let index = social
        .requests
        .iter()
        .position(|bytes| request_id(bytes) == Some(id))
        .ok_or(RESULT_INVALID)?;
    if social.friends.len() >= MAX_FRIENDS {
        return Err(RESULT_LIMIT);
    }
    let player = MsgInfo::decode(social.requests[index].as_slice())
        .map_err(|_| RESULT_INVALID)?
        .player;
    let friend = FriendInfo {
        id: player.id,
        name: player.name,
        lv: player.lv,
        adv: String::new(),
        online: 0,
        pre_online_time: 0,
        display: player.display,
    };
    social.requests.remove(index);
    social
        .blacklist
        .retain(|bytes| !PlayerInfo::decode(bytes.as_slice()).is_ok_and(|player| player.id == id));
    social.friends.push(friend.encode_to_vec());
    Ok(friend)
}

fn accept_reply(result: Result<FriendInfo, u32>) -> Reply<Sc50007> {
    match result {
        Ok(player) => {
            Reply::from(Sc50007 { result: RESULT_OK }).with_push(50008, &Sc50008 { player })
        }
        Err(result) => Sc50007 { result }.into(),
    }
}

pub fn accept_request(ctx: &Ctx<'_>, commander: Commander, req: Cs50006) -> Option<Reply<Sc50007>> {
    let result = update(ctx, commander, |social| accept(social, req.id))?;
    Some(accept_reply(result.unwrap_or(Err(RESULT_INVALID))))
}

pub fn reject_request(ctx: &Ctx<'_>, commander: Commander, req: Cs50009) -> Option<Sc50010> {
    let result = update(ctx, commander, |social| {
        if req.id == 0 {
            social.requests.clear();
            return RESULT_OK;
        }
        if let Some(index) = social
            .requests
            .iter()
            .position(|bytes| request_id(bytes) == Some(req.id))
        {
            social.requests.remove(index);
            RESULT_OK
        } else {
            RESULT_INVALID
        }
    })?;
    Some(Sc50010 {
        result: result.unwrap_or(RESULT_INVALID),
    })
}

pub fn project(_payload: &[u8], state: &FriendSocialState) -> Option<Vec<u8>> {
    let mut friends = Vec::with_capacity(state.friends.len());
    for bytes in &state.friends {
        friends.push(FriendInfo::decode(bytes.as_slice()).ok()?);
    }
    let mut requests = Vec::with_capacity(state.requests.len());
    for bytes in &state.requests {
        requests.push(MsgInfo::decode(bytes.as_slice()).ok()?);
    }
    Some(
        Sc50000 {
            friend_list: friends,
            request_list: requests,
        }
        .encode_to_vec(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acceptance_removes_request_and_block_and_pushes_saved_friend() {
        let player = PlayerInfo {
            id: 12,
            name: "Player".into(),
            lv: 50,
            ..Default::default()
        };
        let mut state = FriendSocialState {
            requests: vec![
                MsgInfo {
                    player: player.clone(),
                    ..Default::default()
                }
                .encode_to_vec(),
            ],
            blacklist: vec![player.encode_to_vec()],
            ..Default::default()
        };
        let reply = accept_reply(accept(&mut state, 12));
        assert_eq!(reply.response.result, 0);
        assert!(state.requests.is_empty());
        assert!(state.blacklist.is_empty());
        assert_eq!(reply.pushes.len(), 1);
        assert_eq!(reply.pushes[0].packet_id, 50008);
        let pushed = Sc50008::decode(reply.pushes[0].payload.as_slice()).unwrap();
        assert_eq!(pushed.player.encode_to_vec(), state.friends[0]);
        assert!(accept_reply(accept(&mut state, 12)).pushes.is_empty());
    }

    #[test]
    fn projection_uses_persisted_friend_and_request_records() {
        let state = FriendSocialState {
            friends: vec![
                FriendInfo {
                    id: 12,
                    name: "Player".into(),
                    lv: 50,
                    adv: String::new(),
                    online: 0,
                    pre_online_time: 0,
                    display: None,
                }
                .encode_to_vec(),
            ],
            requests: Vec::new(),
            outgoing: BTreeSet::new(),
            blacklist: Vec::new(),
        };
        let projected = Sc50000::decode(project(&[], &state).unwrap().as_slice()).unwrap();
        assert_eq!(projected.friend_list[0].id, 12);
        assert!(projected.request_list.is_empty());
        assert!(state.valid());
    }
}
