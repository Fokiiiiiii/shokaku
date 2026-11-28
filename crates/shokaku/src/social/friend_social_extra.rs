use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::store::StoreError,
    proto::*,
    social::friend_social::FriendSocialState,
};
use prost::Message;
use std::collections::{BTreeMap, BTreeSet};

const RESULT_OK: u32 = 0;
const RESULT_INVALID: u32 = 9;
const MAX_BATCH_IDS: usize = 1000;

pub struct Delete;
impl Packet for Delete {
    const REQUEST: u16 = 50011;
    const RESPONSE: u16 = 50012;
    type Request = Cs50011;
    type Response = Sc50012;
}

pub struct Candidates;
impl Packet for Candidates {
    const REQUEST: u16 = 50014;
    const RESPONSE: u16 = 50015;
    type Request = Cs50014;
    type Response = Sc50015;
}

pub struct Blacklist;
impl Packet for Blacklist {
    const REQUEST: u16 = 50016;
    const RESPONSE: u16 = 50017;
    type Request = Cs50016;
    type Response = Sc50017;
}

pub struct BatchProfiles;
impl Packet for BatchProfiles {
    const REQUEST: u16 = 50018;
    const RESPONSE: u16 = 50019;
    type Request = Cs50018;
    type Response = Sc50019;
}

fn snapshot_social(ctx: &Ctx<'_>) -> Option<FriendSocialState> {
    let mut social = FriendSocialState::default();
    if let Some(bytes) = ctx.snapshot?.payload(50000) {
        let login = Sc50000::decode(bytes).ok()?;
        social.friends = login
            .friend_list
            .into_iter()
            .map(|friend| friend.encode_to_vec())
            .collect();
        social.requests = login
            .request_list
            .into_iter()
            .map(|request| request.encode_to_vec())
            .collect();
    }
    Some(social)
}

fn social_state(ctx: &Ctx<'_>, commander: Commander) -> Option<FriendSocialState> {
    let fallback = snapshot_social(ctx)?;
    ctx.player_state?.read(Some(commander.0), |doc| {
        doc.friend_social.clone().unwrap_or(fallback)
    })
}

fn friend_from_rival(rival: &crate::player::exercise::RivalData) -> FriendInfo {
    FriendInfo {
        id: rival.id,
        name: rival.name.clone(),
        lv: rival.level,
        adv: String::new(),
        online: 0,
        pre_online_time: 0,
        display: None,
    }
}

fn available_profiles(
    own_id: u32,
    social: &FriendSocialState,
    rivals: &[crate::player::exercise::RivalData],
) -> Vec<FriendInfo> {
    let excluded: BTreeSet<u32> = social
        .friends
        .iter()
        .filter_map(|bytes| FriendInfo::decode(bytes.as_slice()).ok().map(|v| v.id))
        .chain(
            social
                .blacklist
                .iter()
                .filter_map(|bytes| PlayerInfo::decode(bytes.as_slice()).ok().map(|v| v.id)),
        )
        .chain(social.outgoing.iter().copied())
        .chain(std::iter::once(own_id))
        .collect();
    let mut seen = BTreeSet::new();
    rivals
        .iter()
        .filter(|rival| rival.id != 0 && !excluded.contains(&rival.id) && seen.insert(rival.id))
        .map(friend_from_rival)
        .collect()
}

fn player_info(friend: FriendInfo) -> PlayerInfo {
    PlayerInfo {
        id: friend.id,
        name: friend.name,
        lv: friend.lv,
        display: friend.display,
    }
}

pub fn delete(ctx: &Ctx<'_>, commander: Commander, req: Cs50011) -> Option<Sc50012> {
    let fallback = snapshot_social(ctx)?;
    let state = ctx.player_state?;
    let result =
        state.write(Some(commander.0), move |doc| {
            let social = doc.friend_social.get_or_insert(fallback);
            if req.id == 0 {
                return Ok::<_, ()>(RESULT_INVALID);
            }
            if let Some(index) = social.friends.iter().position(|bytes| {
                FriendInfo::decode(bytes.as_slice()).is_ok_and(|f| f.id == req.id)
            }) {
                social.friends.remove(index);
                Ok(RESULT_OK)
            } else {
                Ok(RESULT_INVALID)
            }
        })?;
    Some(Sc50012 {
        result: match result {
            Ok(code) => code,
            Err(StoreError::Rejected(())) | Err(StoreError::Persist(_)) => RESULT_INVALID,
        },
    })
}

pub fn candidates(ctx: &Ctx<'_>, commander: Commander, req: Cs50014) -> Option<Sc50015> {
    let social = social_state(ctx, commander)?;
    let own_id = ctx
        .player_state?
        .read(Some(commander.0), |doc| doc.commander_id)?;
    let rivals = ctx.player_state?.read(Some(commander.0), |doc| {
        doc.exercise_rivals.clone().unwrap_or_default()
    })?;
    let player_list = if req.r#type == 0 {
        available_profiles(own_id, &social, &rivals)
            .into_iter()
            .map(player_info)
            .collect()
    } else {
        Vec::new()
    };
    Some(Sc50015 { player_list })
}

pub fn blacklist(ctx: &Ctx<'_>, commander: Commander, req: Cs50016) -> Option<Sc50017> {
    let social = social_state(ctx, commander)?;
    let black_list = if req.r#type == 0 {
        social
            .blacklist
            .iter()
            .map(|bytes| PlayerInfo::decode(bytes.as_slice()).ok())
            .collect::<Option<Vec<_>>>()?
    } else {
        Vec::new()
    };
    Some(Sc50017 { black_list })
}

pub fn batch_profiles(ctx: &Ctx<'_>, commander: Commander, req: Cs50018) -> Option<Sc50019> {
    if req.user_id_list.len() > MAX_BATCH_IDS {
        return Some(Sc50019 {
            user_list: Vec::new(),
        });
    }
    let social = social_state(ctx, commander)?;
    let own_id = ctx
        .player_state?
        .read(Some(commander.0), |doc| doc.commander_id)?;
    let rivals = ctx.player_state?.read(Some(commander.0), |doc| {
        doc.exercise_rivals.clone().unwrap_or_default()
    })?;
    let mut profiles: BTreeMap<u32, FriendInfo> = social
        .friends
        .iter()
        .filter_map(|bytes| FriendInfo::decode(bytes.as_slice()).ok())
        .map(|friend| (friend.id, friend))
        .collect();
    profiles.extend(social.blacklist.iter().filter_map(|bytes| {
        let profile = PlayerInfo::decode(bytes.as_slice()).ok()?;
        Some((
            profile.id,
            FriendInfo {
                id: profile.id,
                name: profile.name,
                lv: profile.lv,
                adv: String::new(),
                online: 0,
                pre_online_time: 0,
                display: profile.display,
            },
        ))
    }));
    profiles.extend(
        rivals
            .into_iter()
            .filter_map(|rival| (rival.id != 0).then(|| (rival.id, friend_from_rival(&rival)))),
    );
    if let Some(bytes) = ctx.snapshot?.payload(11003) {
        let profile = Sc11003::decode(bytes).ok()?;
        if profile.id == own_id && own_id != 0 {
            profiles.insert(
                own_id,
                FriendInfo {
                    id: own_id,
                    name: profile.name,
                    lv: profile.level,
                    adv: profile.adv,
                    online: 0,
                    pre_online_time: 0,
                    display: profile.display,
                },
            );
        }
    }
    let mut seen = BTreeSet::new();
    let user_list = req
        .user_id_list
        .into_iter()
        .filter(|id| *id != 0 && seen.insert(*id))
        .filter_map(|id| profiles.remove(&id))
        .collect();
    Some(Sc50019 { user_list })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidate_profiles_are_deduplicated_and_exclude_known_relationships() {
        let social = FriendSocialState {
            friends: vec![
                FriendInfo {
                    id: 12,
                    name: "Friend".into(),
                    lv: 5,
                    adv: String::new(),
                    online: 0,
                    pre_online_time: 0,
                    display: None,
                }
                .encode_to_vec(),
            ],
            requests: Vec::new(),
            outgoing: BTreeSet::from([14]),
            blacklist: Vec::new(),
        };
        let rivals = vec![
            crate::player::exercise::RivalData {
                id: 12,
                level: 10,
                name: "Friend".into(),
                score: 0,
                rank: 0,
            },
            crate::player::exercise::RivalData {
                id: 13,
                level: 11,
                name: "Candidate".into(),
                score: 0,
                rank: 0,
            },
            crate::player::exercise::RivalData {
                id: 13,
                level: 11,
                name: "Candidate".into(),
                score: 0,
                rank: 0,
            },
            crate::player::exercise::RivalData {
                id: 14,
                level: 12,
                name: "Requested".into(),
                score: 0,
                rank: 0,
            },
        ];
        let profiles = available_profiles(10, &social, &rivals);
        assert_eq!(
            profiles
                .iter()
                .map(|profile| profile.id)
                .collect::<Vec<_>>(),
            [13]
        );
    }

    #[test]
    fn player_info_preserves_friend_identity_and_display() {
        let display = Displayinfo {
            icon: 3,
            skin: 0,
            icon_frame: 0,
            chat_frame: 0,
            icon_theme: 0,
            marry_flag: 0,
            transform_flag: 0,
        };
        let info = player_info(FriendInfo {
            id: 13,
            name: "Candidate".into(),
            lv: 11,
            adv: String::new(),
            online: 0,
            pre_online_time: 0,
            display: Some(display),
        });
        assert_eq!(info.id, 13);
        assert_eq!(info.name, "Candidate");
        assert_eq!(info.lv, 11);
        assert_eq!(info.display.unwrap().icon, 3);
    }
}
