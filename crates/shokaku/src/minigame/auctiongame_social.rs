use crate::{
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::store::StoreError,
    proto::{
        Cs23409, Cs23413, Cs23416, Cs23418, PtgcBidKingPlayer, PtgcPlayer, Sc11003, Sc23400,
        Sc23410, Sc23412, Sc23414, Sc23415, Sc23417, Sc23419,
    },
};
use prost::Message;
use serde::{Deserialize, Serialize};

pub const RESULT_INVALID: u32 = 1;
pub const AUCTION_SESSION_IDS: [u32; 4] = [1, 2, 3, 4];
pub const AUCTION_EMOJI_IDS: [u32; 9] = [2001, 2002, 2003, 2004, 2005, 2006, 2007, 2008, 2009];
pub const AUCTION_EMOJI_COOLDOWN_SECONDS: u32 = 5;
pub const AUCTION_GAME_LINE: u32 = 10;

fn session_for_game_type(game_type: u32) -> Option<(u32, u32, u32)> {
    match game_type {
        105 => Some((1, 100, 5_000)),
        106 => Some((2, 5_000, 1_000_000)),
        107 => Some((3, 20_000, 3_000_000)),
        _ => None,
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuctionGameSocialState {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<u32>,
    #[serde(default)]
    pub forfeited: bool,
    #[serde(default)]
    pub emoji_switch: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_emoji_time: Option<u32>,
    #[serde(default)]
    pub awaiting_load: bool,
}

impl AuctionGameSocialState {
    pub fn valid(&self) -> bool {
        self.session_id
            .is_none_or(|session_id| AUCTION_SESSION_IDS.contains(&session_id))
            && self.emoji_switch <= 1
    }
}

pub struct Forfeit;
impl Packet for Forfeit {
    const REQUEST: u16 = 23409;
    const RESPONSE: u16 = 23410;
    type Request = Cs23409;
    type Response = Sc23410;
}

pub struct Emoji;
impl Packet for Emoji {
    const REQUEST: u16 = 23413;
    const RESPONSE: u16 = 23414;
    type Request = Cs23413;
    type Response = Sc23414;
}

pub struct SwitchEmoji;
impl Packet for SwitchEmoji {
    const REQUEST: u16 = 23416;
    const RESPONSE: u16 = 23417;
    type Request = Cs23416;
    type Response = Sc23417;
}

pub struct QuickMatch;
impl Packet for QuickMatch {
    const REQUEST: u16 = 23418;
    const RESPONSE: u16 = 23419;
    type Request = Cs23418;
    type Response = Sc23419;
}

pub fn forfeit(ctx: &Ctx<'_>, commander: Commander, request: Cs23409) -> Option<Reply<Sc23410>> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.arg != 1 {
            return Err(RESULT_INVALID);
        }
        let game = document
            .auction_game
            .as_ref()
            .filter(|game| !game.settled && game.round > 0)
            .ok_or(RESULT_INVALID)?;
        let round = game.round - u32::from(ctx.clock.unix_seconds() < game.next_round_at);
        let state = document
            .auction_game_social
            .get_or_insert_with(AuctionGameSocialState::default);
        if state.session_id.is_none() || state.forfeited {
            return Err(RESULT_INVALID);
        }
        state.forfeited = true;
        state.awaiting_load = false;
        Ok(round)
    })?;
    Some(match result {
        Ok(round) => Reply::from(Sc23410 { result: 0 }).with_push(
            23412,
            &Sc23412 {
                round,
                opt_type: 3,
                user_id: commander.0,
            },
        ),
        Err(_) => Sc23410 {
            result: RESULT_INVALID,
        }
        .into(),
    })
}

pub fn emoji(ctx: &Ctx<'_>, commander: Commander, request: Cs23413) -> Option<Reply<Sc23414>> {
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if !AUCTION_EMOJI_IDS.contains(&request.expression_id) {
            return Err(RESULT_INVALID);
        }
        let state = document
            .auction_game_social
            .get_or_insert_with(AuctionGameSocialState::default);
        if state.session_id.is_none()
            || state.forfeited
            || state.emoji_switch == 1
            || state
                .last_emoji_time
                .is_some_and(|last| now.saturating_sub(last) < AUCTION_EMOJI_COOLDOWN_SECONDS)
        {
            return Err(RESULT_INVALID);
        }
        state.last_emoji_time = Some(now);
        Ok(())
    })?;
    match result {
        Ok(()) => Some(Reply::from(Sc23414 { result: 0 }).with_push(
            23415,
            &Sc23415 {
                user_id: commander.0,
                expression_id: request.expression_id,
            },
        )),
        Err(StoreError::Rejected(code)) => Some(Sc23414 { result: code }.into()),
        Err(StoreError::Persist(_)) => Some(
            Sc23414 {
                result: RESULT_INVALID,
            }
            .into(),
        ),
    }
}

pub fn switch_emoji(ctx: &Ctx<'_>, commander: Commander, request: Cs23416) -> Option<Sc23417> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.switch > 1 {
            return Err(RESULT_INVALID);
        }
        if let Some(state) = document
            .auction_game_social
            .as_mut()
            .filter(|state| state.session_id.is_some() && !state.forfeited)
        {
            state.emoji_switch = request.switch;
        }
        Ok(())
    })?;
    Some(Sc23417 {
        result: result_code(result),
    })
}

pub fn quick_match(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs23418,
) -> Option<Reply<Sc23419>> {
    let profile = ctx.snapshot?.authenticated_profile(commander.0)?;
    let name = Sc11003::decode(ctx.snapshot?.payload(11003)?).ok()?.name;
    let Some((session_id, ticket, threshold)) = session_for_game_type(request.r#type) else {
        return Some(
            Sc23419 {
                result: RESULT_INVALID,
            }
            .into(),
        );
    };
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let state = document
            .auction_game_social
            .get_or_insert_with(AuctionGameSocialState::default);
        if state.awaiting_load
            || (!state.forfeited
                && document.auction_game.as_ref().is_some_and(|game| {
                    (state.session_id.is_some() && !game.settled)
                        || ctx.clock.unix_seconds() < game.next_round_at
                }))
        {
            return Err(RESULT_INVALID);
        }
        let economy = document
            .auction_game_economy
            .get_or_insert_with(Default::default);
        if economy.currency < threshold {
            return Err(RESULT_INVALID);
        }
        economy.currency -= ticket;
        state.session_id = Some(session_id);
        state.forfeited = false;
        state.emoji_switch = 0;
        state.last_emoji_time = None;
        state.awaiting_load = true;
        document.auction_game = Some(Default::default());
        Ok(())
    })?;
    match result {
        Ok(()) => Some(Reply::from(Sc23419 { result: 0 }).with_push(
            23400,
            &Sc23400 {
                player_list: vec![
                    PtgcBidKingPlayer {
                        user_id: commander.0,
                        sort: 1,
                        player_info: PtgcPlayer {
                            id: commander.0,
                            level: profile.level,
                            name,
                            guild_name: String::new(),
                            display: None,
                            user_view: Vec::new(),
                        },
                    },
                    PtgcBidKingPlayer {
                        user_id: super::auctiongame_packets::BOT_ID,
                        sort: 2,
                        player_info: PtgcPlayer {
                            id: super::auctiongame_packets::BOT_ID,
                            name: "Bot".into(),
                            level: 1,
                            ..Default::default()
                        },
                    },
                ],
                line: AUCTION_GAME_LINE,
            },
        )),
        Err(StoreError::Rejected(code)) => Some(Sc23419 { result: code }.into()),
        Err(StoreError::Persist(_)) => Some(
            Sc23419 {
                result: RESULT_INVALID,
            }
            .into(),
        ),
    }
}

fn result_code<T>(result: Result<T, StoreError<u32>>) -> u32 {
    match result {
        Ok(_) => 0,
        Err(StoreError::Rejected(code)) => code,
        Err(StoreError::Persist(_)) => RESULT_INVALID,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_auction_session_and_emoji_state() {
        assert!(
            AuctionGameSocialState {
                session_id: Some(4),
                forfeited: false,
                emoji_switch: 1,
                last_emoji_time: Some(100),
                awaiting_load: false,
            }
            .valid()
        );
        assert!(
            !AuctionGameSocialState {
                session_id: Some(5),
                ..AuctionGameSocialState::default()
            }
            .valid()
        );
        assert!(
            !AuctionGameSocialState {
                emoji_switch: 2,
                ..AuctionGameSocialState::default()
            }
            .valid()
        );
        assert!(AUCTION_EMOJI_IDS.contains(&2009));
        assert!(!AUCTION_EMOJI_IDS.contains(&2010));
    }
}
