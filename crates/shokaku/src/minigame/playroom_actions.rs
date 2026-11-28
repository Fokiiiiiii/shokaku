use super::playroom::{PlayRoomState, RoomPhase, player_data, room_data};
use crate::{
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::store::StoreError,
    proto::{
        Cs23017, Cs23019, Cs23021, Cs23023, PtgcLoad, PtgcRoom, Sc23018, Sc23020, Sc23022, Sc23024,
        Sc23094, Sc23095, Sc23098,
    },
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const RESULT_INVALID: u32 = crate::minigame::playroom::RESULT_INVALID;
pub const MAX_INVITES: usize = 100;
pub const MAX_CHAT_MESSAGES: usize = 100;
pub const MAX_CHAT_CONTENT_BYTES: usize = 4096;
pub const MIN_CHAT_LEVEL: u32 = 10;
pub const CHAT_INTERVAL_SECONDS: u32 = 10;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayRoomActionsState {
    #[serde(default)]
    pub started: bool,
    #[serde(default)]
    pub ready: bool,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub invite_records: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chat_messages: Vec<RoomChatMessage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_chat_time: Option<u32>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoomChatMessage {
    pub message_type: u32,
    pub content: String,
}

impl PlayRoomActionsState {
    pub fn valid(&self) -> bool {
        self.invite_records.len() <= MAX_INVITES
            && self.chat_messages.len() <= MAX_CHAT_MESSAGES
            && self.chat_messages.iter().all(|message| {
                !message.content.is_empty() && message.content.len() <= MAX_CHAT_CONTENT_BYTES
            })
    }
}

pub struct StartGame;
impl Packet for StartGame {
    const REQUEST: u16 = 23017;
    const RESPONSE: u16 = 23018;
    type Request = Cs23017;
    type Response = Sc23018;
}

pub struct MatchReady;
impl Packet for MatchReady {
    const REQUEST: u16 = 23019;
    const RESPONSE: u16 = 23020;
    type Request = Cs23019;
    type Response = Sc23020;
}

pub struct Invite;
impl Packet for Invite {
    const REQUEST: u16 = 23021;
    const RESPONSE: u16 = 23022;
    type Request = Cs23021;
    type Response = Sc23022;
}

pub struct SendChat;
impl Packet for SendChat {
    const REQUEST: u16 = 23023;
    const RESPONSE: u16 = 23024;
    type Request = Cs23023;
    type Response = Sc23024;
}

fn room_players(ctx: &Ctx<'_>, commander: Commander, room: PlayRoomState) -> Option<PtgcRoom> {
    let snapshot = ctx.snapshot?;
    let profile = snapshot.authenticated_profile(commander.0)?;
    Some(room_data(
        commander.0,
        room,
        player_data(snapshot, commander.0, profile.level)?,
    ))
}

pub fn start_game(ctx: &Ctx<'_>, commander: Commander, request: Cs23017) -> Option<Reply<Sc23018>> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let room = document.playroom.as_mut().ok_or(RESULT_INVALID)?;
        if request.arg != 1 || room.phase != RoomPhase::Waiting || room.team_id == 0 {
            return Err(RESULT_INVALID);
        }
        room.phase = RoomPhase::Preparing;
        room.load_progress = 0;
        let state = document
            .playroom_actions
            .get_or_insert_with(Default::default);
        state.started = true;
        state.ready = false;
        Ok(*room)
    })?;
    let Ok(room) = result else {
        return Some(
            Sc23018 {
                result: RESULT_INVALID,
            }
            .into(),
        );
    };
    let players = room_players(ctx, commander, room)?;
    Some(Reply::from(Sc23018 { result: 0 }).with_push(
        23095,
        &Sc23095 {
            game_type: room.game_type,
            player_list: players.player_list,
            team_list: players.team_list,
            ready_list: Vec::new(),
            time: ctx.clock.unix_seconds().saturating_add(30),
        },
    ))
}

pub(super) fn room_load(
    ctx: &Ctx<'_>,
    commander: Commander,
    room: PlayRoomState,
) -> Option<Sc23094> {
    let players = room_players(ctx, commander, room)?;
    Some(Sc23094 {
        game_type: room.game_type,
        player_list: players.player_list,
        team_list: players.team_list,
        load_list: vec![PtgcLoad {
            user_id: commander.0,
            load: room.load_progress,
        }],
        time: ctx.clock.unix_seconds().saturating_add(30),
    })
}

pub fn match_ready(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs23019,
) -> Option<Reply<Sc23020>> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let room = document.playroom.as_mut().ok_or(RESULT_INVALID)?;
        if request.ready > 1 || room.phase != RoomPhase::Preparing {
            return Err(RESULT_INVALID);
        }
        document
            .playroom_actions
            .get_or_insert_with(Default::default)
            .ready = request.ready == 1;
        if request.ready == 1 {
            room.phase = RoomPhase::Loading;
        }
        Ok(*room)
    })?;
    let Ok(room) = result else {
        return Some(
            Sc23020 {
                result: RESULT_INVALID,
            }
            .into(),
        );
    };
    let reply = Reply::from(Sc23020 { result: 0 });
    Some(if room.phase == RoomPhase::Loading {
        reply.with_push(23094, &room_load(ctx, commander, room)?)
    } else {
        reply
    })
}

pub fn invite(ctx: &Ctx<'_>, commander: Commander, request: Cs23021) -> Option<Sc23022> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.user_id == 0 || request.user_id == commander.0 || document.playroom.is_none() {
            return Err(RESULT_INVALID);
        }
        let state = document
            .playroom_actions
            .get_or_insert_with(Default::default);
        if state.invite_records.len() >= MAX_INVITES
            && !state.invite_records.contains(&request.user_id)
        {
            return Err(RESULT_INVALID);
        }
        state.invite_records.insert(request.user_id);
        Ok(())
    })?;
    Some(Sc23022 {
        result: match result {
            Ok(()) => 0,
            Err(StoreError::Rejected(code)) => code,
            Err(StoreError::Persist(_)) => RESULT_INVALID,
        },
    })
}

pub fn send_chat(ctx: &Ctx<'_>, commander: Commander, request: Cs23023) -> Option<Reply<Sc23024>> {
    let profile = ctx.snapshot?.authenticated_profile(commander.0)?;
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if profile.level < MIN_CHAT_LEVEL
            || request.content.trim().is_empty()
            || request.content.len() > MAX_CHAT_CONTENT_BYTES
            || document.playroom.is_none()
        {
            return Err(RESULT_INVALID);
        }
        let state = document
            .playroom_actions
            .get_or_insert_with(Default::default);
        if state
            .last_chat_time
            .is_some_and(|last| now.saturating_sub(last) < CHAT_INTERVAL_SECONDS)
        {
            return Err(RESULT_INVALID);
        }
        let messages = &mut state.chat_messages;
        if messages.len() == MAX_CHAT_MESSAGES {
            messages.remove(0);
        }
        messages.push(RoomChatMessage {
            message_type: request.r#type,
            content: request.content.clone(),
        });
        state.last_chat_time = Some(now);
        Ok(())
    })?;
    match result {
        Ok(()) => Some(
            Reply::from(Sc23024 {
                result: 0,
                tip: String::new(),
            })
            .with_push(
                23098,
                &Sc23098 {
                    user_id: commander.0,
                    r#type: request.r#type,
                    content: request.content,
                },
            ),
        ),
        Err(StoreError::Rejected(code)) => Some(
            Sc23024 {
                result: code,
                tip: String::new(),
            }
            .into(),
        ),
        Err(StoreError::Persist(_)) => Some(
            Sc23024 {
                result: RESULT_INVALID,
                tip: String::new(),
            }
            .into(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_action_state_rejects_oversized_history() {
        let state = PlayRoomActionsState {
            started: false,
            ready: false,
            invite_records: (1..=MAX_INVITES as u32 + 1).collect(),
            chat_messages: Vec::new(),
            last_chat_time: None,
        };
        assert!(!state.valid());
    }

    #[test]
    fn bounded_action_state_accepts_empty_history() {
        assert!(PlayRoomActionsState::default().valid());
    }
}
