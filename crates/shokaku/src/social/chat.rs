use crate::{
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    proto::*,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const RESULT_OK: u32 = 0;
const RESULT_INVALID: u32 = 9;
const RESULT_OFFLINE: u32 = 28;
const MAX_MESSAGES_PER_FRIEND: usize = 100;
const MAX_PUBLIC_MESSAGES: usize = 100;
const MAX_TOTAL_MESSAGES: usize = 500;
const MAX_FRIEND_THREADS: usize = 50;
const MAX_MESSAGE_CHARS: usize = 256;
const MAX_BLACKLIST: usize = 50;

pub struct PublicMessage;
impl Packet for PublicMessage {
    const REQUEST: u16 = 50102;
    const RESPONSE: u16 = 50101;
    type Request = Cs50102;
    type Response = Sc50101;
}

pub struct FriendMessage;
impl Packet for FriendMessage {
    const REQUEST: u16 = 50105;
    const RESPONSE: u16 = 50106;
    type Request = Cs50105;
    type Response = Sc50106;
}

pub struct RemoveBlacklist;
impl Packet for RemoveBlacklist {
    const REQUEST: u16 = 50107;
    const RESPONSE: u16 = 50108;
    type Request = Cs50107;
    type Response = Sc50108;
}

pub struct AddBlacklist;
impl Packet for AddBlacklist {
    const REQUEST: u16 = 50109;
    const RESPONSE: u16 = 50110;
    type Request = Cs50109;
    type Response = Sc50110;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SocialMessageState {
    #[serde(default)]
    public: Vec<StoredMessage>,
    #[serde(default)]
    friend: BTreeMap<u32, Vec<StoredMessage>>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredMessage {
    timestamp: u32,
    content: String,
}

impl SocialMessageState {
    pub fn valid(&self) -> bool {
        self.public.len() <= MAX_PUBLIC_MESSAGES
            && self.public.len() + self.friend.values().map(Vec::len).sum::<usize>()
                <= MAX_TOTAL_MESSAGES
            && self.public.iter().all(StoredMessage::valid)
            && self.friend.len() <= MAX_FRIEND_THREADS
            && self.friend.iter().all(|(id, messages)| {
                *id != 0
                    && messages.len() <= MAX_MESSAGES_PER_FRIEND
                    && messages.iter().all(StoredMessage::valid)
            })
    }

    fn append(&mut self, id: Option<u32>, message: StoredMessage) {
        if self.public.len() + self.friend.values().map(Vec::len).sum::<usize>()
            >= MAX_TOTAL_MESSAGES
        {
            let oldest =
                self.public
                    .iter()
                    .enumerate()
                    .map(|(index, message)| (message.timestamp, None, index))
                    .chain(self.friend.iter().flat_map(|(&friend_id, messages)| {
                        messages.iter().enumerate().map(move |(index, message)| {
                            (message.timestamp, Some(friend_id), index)
                        })
                    }))
                    .min();
            if let Some((_, thread, index)) = oldest {
                let messages = match thread {
                    Some(friend_id) => self.friend.get_mut(&friend_id),
                    None => Some(&mut self.public),
                };
                if let Some(messages) = messages {
                    messages.remove(index);
                }
                if let Some(friend_id) = thread
                    && self.friend.get(&friend_id).is_some_and(Vec::is_empty)
                {
                    self.friend.remove(&friend_id);
                }
            }
        }
        if let Some(friend_id) = id
            && !self.friend.contains_key(&friend_id)
            && self.friend.len() >= MAX_FRIEND_THREADS
            && let Some(oldest_id) = self
                .friend
                .iter()
                .min_by_key(|(_, messages)| messages.first().map_or(0, |m| m.timestamp))
                .map(|(&friend_id, _)| friend_id)
        {
            self.friend.remove(&oldest_id);
        }
        let messages = match id {
            Some(id) => self.friend.entry(id).or_default(),
            None => &mut self.public,
        };
        if messages.len()
            == if id.is_some() {
                MAX_MESSAGES_PER_FRIEND
            } else {
                MAX_PUBLIC_MESSAGES
            }
        {
            messages.remove(0);
        }
        messages.push(message);
    }
}

impl StoredMessage {
    fn valid(&self) -> bool {
        !self.content.is_empty()
            && self.content.chars().count() <= MAX_MESSAGE_CHARS
            && !self.content.chars().any(char::is_control)
    }
}

fn valid_content(content: &str) -> bool {
    !content.trim().is_empty()
        && content.chars().count() <= MAX_MESSAGE_CHARS
        && !content.chars().any(char::is_control)
}

fn friend_message_result(friend: Option<&FriendInfo>, id: u32, content: &str) -> u32 {
    if id == 0 || !valid_content(content) || friend.is_none() {
        RESULT_INVALID
    } else if friend.is_some_and(|friend| friend.online == 0) {
        RESULT_OFFLINE
    } else {
        RESULT_OK
    }
}

fn social_from_snapshot(ctx: &Ctx<'_>) -> Option<crate::social::friend_social::FriendSocialState> {
    let mut state = crate::social::friend_social::FriendSocialState::default();
    if let Some(bytes) = ctx.snapshot?.payload(50000) {
        let login = Sc50000::decode(bytes).ok()?;
        state.friends = login
            .friend_list
            .into_iter()
            .map(|f| f.encode_to_vec())
            .collect();
        state.requests = login
            .request_list
            .into_iter()
            .map(|r| r.encode_to_vec())
            .collect();
    }
    Some(state)
}

pub(crate) fn self_info(ctx: &Ctx<'_>, commander: Commander) -> Option<PlayerInfo> {
    let profile = Sc11003::decode(ctx.snapshot?.payload(11003)?).ok()?;
    let id = ctx
        .player_state?
        .read(Some(commander.0), |doc| doc.commander_id)?;
    (id != 0 && profile.id == id).then_some(PlayerInfo {
        id,
        name: profile.name,
        lv: profile.level,
        display: profile.display,
    })
}

pub fn public_message(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs50102,
) -> Option<Reply<Sc50101>> {
    if request.r#type != 1 || !valid_content(&request.content) {
        return None;
    }
    let timestamp = ctx.clock.unix_seconds();
    let state = ctx.player_state?;
    let stored = StoredMessage {
        timestamp,
        content: request.content.clone(),
    };
    state
        .write(Some(commander.0), |doc| {
            let messages = doc.social_messages.get_or_insert_with(Default::default);
            messages.append(None, stored);
            Ok::<_, ()>(())
        })?
        .ok()?;
    let player = self_info(ctx, commander)?;
    let message = Sc50101 {
        player,
        r#type: request.r#type,
        content: request.content,
    };
    Some(Reply::from(Sc50101::default()).with_push(50101, &message))
}

pub fn friend_message(ctx: &Ctx<'_>, commander: Commander, request: Cs50105) -> Option<Sc50106> {
    let fallback = social_from_snapshot(ctx)?;
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        let social = doc.friend_social.as_ref().unwrap_or(&fallback);
        let friend = social
            .friends
            .iter()
            .filter_map(|bytes| FriendInfo::decode(bytes.as_slice()).ok())
            .find(|f| f.id == request.id);
        match friend_message_result(friend.as_ref(), request.id, &request.content) {
            RESULT_INVALID => return Ok::<_, ()>(RESULT_INVALID),
            RESULT_OFFLINE => return Ok(RESULT_OFFLINE),
            _ => {}
        }
        let messages = doc.social_messages.get_or_insert_with(Default::default);
        messages.append(
            Some(request.id),
            StoredMessage {
                timestamp: ctx.clock.unix_seconds(),
                content: request.content,
            },
        );
        Ok(RESULT_OK)
    });
    Some(Sc50106 {
        result: match result {
            Some(Ok(code)) => code,
            _ => RESULT_INVALID,
        },
    })
}

pub fn remove_blacklist(ctx: &Ctx<'_>, commander: Commander, request: Cs50107) -> Option<Sc50108> {
    let fallback = social_from_snapshot(ctx)?;
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        let social = doc.friend_social.get_or_insert(fallback);
        if request.id == 0 {
            return Ok::<_, ()>(RESULT_INVALID);
        }
        if let Some(index) = social.blacklist.iter().position(|bytes| {
            PlayerInfo::decode(bytes.as_slice()).is_ok_and(|player| player.id == request.id)
        }) {
            social.blacklist.remove(index);
            Ok(RESULT_OK)
        } else {
            Ok(RESULT_INVALID)
        }
    });
    Some(Sc50108 {
        result: match result {
            Some(Ok(code)) => code,
            _ => RESULT_INVALID,
        },
    })
}

pub fn add_blacklist(ctx: &Ctx<'_>, commander: Commander, request: Cs50109) -> Option<Sc50110> {
    let fallback = social_from_snapshot(ctx)?;
    let own_id = ctx
        .player_state?
        .read(Some(commander.0), |doc| doc.commander_id)?;
    let rivals = ctx.player_state?.read(Some(commander.0), |doc| {
        doc.exercise_rivals.clone().unwrap_or_default()
    })?;
    let rival = rivals
        .iter()
        .find(|r| r.id == request.id)
        .map(|rival| PlayerInfo {
            id: rival.id,
            name: rival.name.clone(),
            lv: rival.level,
            display: None,
        });
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), move |doc| {
        let peer = doc
            .local_peers
            .get(&request.id)
            .and_then(|peer| peer.profile())
            .map(|profile| PlayerInfo {
                id: profile.id,
                name: profile.name,
                lv: profile.lv,
                display: profile.display,
            });
        let social = doc.friend_social.get_or_insert(fallback);
        let is_friend = social
            .friends
            .iter()
            .filter_map(|bytes| FriendInfo::decode(bytes.as_slice()).ok())
            .any(|f| f.id == request.id);
        if request.id == 0 || request.id == own_id || is_friend {
            return Ok::<_, ()>(RESULT_INVALID);
        }
        if social
            .blacklist
            .iter()
            .filter_map(|bytes| PlayerInfo::decode(bytes.as_slice()).ok())
            .any(|p| p.id == request.id)
        {
            return Ok(RESULT_INVALID);
        }
        if social.blacklist.len() >= MAX_BLACKLIST {
            return Ok(RESULT_INVALID);
        }
        let profile = social
            .requests
            .iter()
            .filter_map(|bytes| MsgInfo::decode(bytes.as_slice()).ok().map(|msg| msg.player))
            .find(|player| player.id == request.id)
            .or(peer)
            .or(rival);
        let Some(profile) = profile.filter(|profile| !profile.name.is_empty()) else {
            return Ok(RESULT_INVALID);
        };
        social.blacklist.push(profile.encode_to_vec());
        Ok(RESULT_OK)
    });
    Some(Sc50110 {
        result: match result {
            Some(Ok(code)) => code,
            _ => RESULT_INVALID,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn friend_chat_is_bounded_and_keeps_latest_messages() {
        let mut state = SocialMessageState::default();
        for timestamp in 0..=MAX_MESSAGES_PER_FRIEND as u32 {
            state.append(
                Some(17),
                StoredMessage {
                    timestamp,
                    content: format!("msg-{timestamp}"),
                },
            );
        }
        assert_eq!(state.friend[&17].len(), MAX_MESSAGES_PER_FRIEND);
        assert_eq!(state.friend[&17][0].timestamp, 1);
        assert!(state.valid());
    }

    #[test]
    fn message_validation_matches_visible_input_constraints() {
        assert!(valid_content("hello"));
        assert!(!valid_content("  "));
        assert!(!valid_content("line\nbreak"));
        assert!(!valid_content(&"x".repeat(MAX_MESSAGE_CHARS + 1)));
    }

    #[test]
    fn friend_message_uses_the_lua_offline_result() {
        let friend = FriendInfo {
            id: 17,
            name: "Friend".into(),
            lv: 1,
            adv: String::new(),
            online: 0,
            pre_online_time: 0,
            display: None,
        };
        assert_eq!(
            friend_message_result(Some(&friend), 17, "hello"),
            RESULT_OFFLINE
        );
        let online = FriendInfo {
            online: 1,
            ..friend
        };
        assert_eq!(friend_message_result(Some(&online), 17, "hello"), RESULT_OK);
        assert_eq!(
            friend_message_result(Some(&online), 0, "hello"),
            RESULT_INVALID
        );
    }
}
