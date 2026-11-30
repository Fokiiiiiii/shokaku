use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::store::StoreError,
    proto::{self, Cs60007, Cs60100, Sc60008, Sc60101},
};
use prost::Message;
use serde::{Deserialize, Serialize};

pub const MAX_CHAT_MESSAGES: usize = 100;
const MAX_CHAT_CHARS: usize = 200;

pub struct SendGuildChat;

impl Packet for SendGuildChat {
    const REQUEST: u16 = 60007;
    const RESPONSE: u16 = 60008;
    type Request = Cs60007;
    type Response = Sc60008;
}

pub struct GuildChatList;

impl Packet for GuildChatList {
    const REQUEST: u16 = 60100;
    const RESPONSE: u16 = 60101;
    type Request = Cs60100;
    type Response = Sc60101;
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GuildChatMessage {
    pub sender_id: u32,
    pub sender_name: String,
    pub sender_level: u32,
    pub content: String,
    pub time: u32,
}

impl GuildChatMessage {
    pub fn valid(&self) -> bool {
        self.sender_id > 0
            && !self.sender_name.is_empty()
            && self.sender_name.chars().count() <= 20
            && self.sender_level > 0
            && valid_content(&self.content)
    }

    fn response(&self) -> proto::GuideChat {
        proto::GuideChat {
            player: proto::PlayerInfo {
                id: self.sender_id,
                name: self.sender_name.clone(),
                lv: self.sender_level,
                display: None,
            },
            content: self.content.clone(),
            time: self.time,
        }
    }
}

pub fn send(ctx: &Ctx<'_>, commander: Commander, request: Cs60007) -> Option<Sc60008> {
    if !valid_content(&request.chat) {
        return None;
    }
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let profile = proto::Sc11003::decode(snapshot.payload(11003)?).ok()?;
    if profile.id != commander.0 {
        return None;
    }
    let result = state.write(Some(commander.0), |document| {
        let id = super::guild_profile::guild_id(document).ok_or(())?;
        let sender_name = super::guild_profile::commander_name(ctx, document);
        let messages = if let Some(guild) = document.guild.as_mut() {
            &mut guild.chat
        } else {
            document.guild_chat_history.entry(id).or_default()
        };
        messages.push(GuildChatMessage {
            sender_id: commander.0,
            sender_name,
            sender_level: profile.level,
            content: request.chat,
            time: ctx.clock.unix_seconds(),
        });
        if messages.len() > MAX_CHAT_MESSAGES {
            let excess = messages.len() - MAX_CHAT_MESSAGES;
            messages.drain(..excess);
        }
        Ok(messages.last().map(GuildChatMessage::response))
    });
    match result {
        Some(Ok(Some(chat))) => Some(Sc60008 { chat }),
        Some(Ok(None))
        | Some(Err(StoreError::Rejected(())))
        | Some(Err(StoreError::Persist(_)))
        | None => None,
    }
}

pub fn list(ctx: &Ctx<'_>, commander: Commander, request: Cs60100) -> Option<Sc60101> {
    let Some(state) = ctx.player_state else {
        return Some(Sc60101 {
            chat_list: Vec::new(),
        });
    };
    let messages = state
        .read(Some(commander.0), |document| {
            let Some(id) = super::guild_profile::guild_id(document) else {
                return Vec::new();
            };
            let count = if request.count == 0 {
                MAX_CHAT_MESSAGES
            } else {
                usize::try_from(request.count)
                    .unwrap_or(MAX_CHAT_MESSAGES)
                    .min(MAX_CHAT_MESSAGES)
            };
            document
                .guild
                .as_ref()
                .map(|guild| guild.chat.as_slice())
                .or_else(|| document.guild_chat_history.get(&id).map(Vec::as_slice))
                .unwrap_or_default()
                .iter()
                .rev()
                .take(count)
                .rev()
                .map(GuildChatMessage::response)
                .collect()
        })
        .unwrap_or_default();
    Some(Sc60101 {
        chat_list: messages,
    })
}

fn valid_content(content: &str) -> bool {
    let length = content.chars().count();
    (1..=MAX_CHAT_CHARS).contains(&length) && !content.chars().any(char::is_control)
}

#[cfg(test)]
mod tests {
    use super::{GuildChatMessage, MAX_CHAT_MESSAGES, valid_content};

    #[test]
    fn guild_chat_message_validation_uses_chat_content_bounds() {
        assert!(valid_content("Fleet assemble"));
        assert!(!valid_content(""));
        assert!(!valid_content("a\n"));
        assert!(!valid_content(&"x".repeat(201)));
    }

    #[test]
    fn persisted_guild_chat_message_requires_valid_sender_and_content() {
        let message = GuildChatMessage {
            sender_id: 7,
            sender_name: "Commander".into(),
            sender_level: 10,
            content: "Hello".into(),
            time: 1,
        };
        assert!(message.valid());
        assert_eq!(MAX_CHAT_MESSAGES, 100);
    }
}
