use super::playroom::RoomPhase;
use crate::{
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::store::StoreError,
    proto::{
        Cs23025, Cs23027, Cs23029, Cs23103, Cs23106, Cs23109, Cs23111, Cs23113, PbGameTypeShip,
        PtgcCheatBarCard, PtgcCheatBarPlayer, PtgcPlayer, PtgcPlayerRank, Sc11003, Sc11200,
        Sc21201, Sc23026, Sc23028, Sc23030, Sc23101, Sc23102, Sc23104, Sc23105, Sc23107, Sc23110,
        Sc23112, Sc23114, Sc23115,
    },
};
use prost::Message;
use serde::{Deserialize, Serialize};

pub const RESULT_INVALID: u32 = crate::minigame::playroom::RESULT_INVALID;
pub const MAX_OPERATIONS: usize = 100;
pub const MAX_CARD_SELECTION: usize = 3;
pub const CARDS_PER_ROUND: u32 = 5;
pub const CHANGE_DRESS_IN_ROOM: u32 = 1;
pub const CHANGE_DRESS_OUT_ROOM: u32 = 2;
pub const OP_PUT_CARD: u32 = 1;
pub const OP_QUERY: u32 = 2;
pub const OP_SHOOT: u32 = 3;

pub struct Rank;
impl Packet for Rank {
    const REQUEST: u16 = 23025;
    const RESPONSE: u16 = 23026;
    type Request = Cs23025;
    type Response = Sc23026;
}

pub struct SceneLoad;
impl Packet for SceneLoad {
    const REQUEST: u16 = 23027;
    const RESPONSE: u16 = 23028;
    type Request = Cs23027;
    type Response = Sc23028;
}

pub struct ChangeViewDress;
impl Packet for ChangeViewDress {
    const REQUEST: u16 = 23029;
    const RESPONSE: u16 = 23030;
    type Request = Cs23029;
    type Response = Sc23030;
}

pub struct CheaterOperate;
impl Packet for CheaterOperate {
    const REQUEST: u16 = 23103;
    const RESPONSE: u16 = 23104;
    type Request = Cs23103;
    type Response = Sc23104;
}

pub struct CheaterReconnect;
impl Packet for CheaterReconnect {
    const REQUEST: u16 = 23106;
    const RESPONSE: u16 = 23107;
    type Request = Cs23106;
    type Response = Sc23107;
}

pub struct CheaterCancelDelegate;
impl Packet for CheaterCancelDelegate {
    const REQUEST: u16 = 23113;
    const RESPONSE: u16 = 23114;
    type Request = Cs23113;
    type Response = Sc23114;
}

pub struct CheaterEndSolo;
impl Packet for CheaterEndSolo {
    const REQUEST: u16 = 23111;
    const RESPONSE: u16 = 23112;
    type Request = Cs23111;
    type Response = Sc23112;
}

pub struct CheaterSolo;
impl Packet for CheaterSolo {
    const REQUEST: u16 = 23109;
    const RESPONSE: u16 = 23110;
    type Request = Cs23109;
    type Response = Sc23110;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheaterTavernState {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub operations: Vec<CheaterTavernOperation>,
    #[serde(default)]
    pub delegate_active: bool,
    #[serde(default)]
    pub bots: u32,
    #[serde(default)]
    solo: bool,
    #[serde(default)]
    turn: u32,
    #[serde(default)]
    deadline: u32,
    #[serde(default)]
    round: u32,
    #[serde(default)]
    next_type: u32,
    #[serde(default)]
    spent_cards: Vec<u32>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheaterTavernOperation {
    pub operation_type: u32,
    pub arg_list: Vec<u32>,
}

impl CheaterTavernState {
    pub fn valid(&self) -> bool {
        self.bots <= 3
            && self.turn <= self.bots * CARDS_PER_ROUND
            && unique(&self.spent_cards)
            && self
                .spent_cards
                .iter()
                .all(|key| (1..=CARDS_PER_ROUND).contains(key))
            && self.operations.len() <= MAX_OPERATIONS
            && self.operations.iter().all(|operation| {
                operation.arg_list.len() <= MAX_CARD_SELECTION
                    && operation.arg_list.iter().all(|key| *key > 0)
                    && unique(&operation.arg_list)
                    && valid_operation(operation.operation_type, &operation.arg_list)
            })
    }
}

const CHEATER_GAME_TYPE: u32 = 101;
const CHEATER_ACTIVITY_TYPE: u64 = 801;

fn season_score(
    game_type: u32,
    activities: &[crate::proto::Activityinfo],
    now: u32,
    activity_type: impl Fn(u32) -> Option<u64>,
) -> Option<u32> {
    if game_type != CHEATER_GAME_TYPE {
        return None;
    }
    activities.iter().find_map(|activity| {
        (activity.stop_time > now && activity_type(activity.id) == Some(CHEATER_ACTIVITY_TYPE))
            .then_some(activity.data1)
            .flatten()
            .filter(|score| *score > 0)
    })
}

fn apply_saved_activities(
    activities: &mut Vec<crate::proto::Activityinfo>,
    state: &crate::activity::permanent::PermanentState,
    now: u32,
) {
    for bytes in state.rerun_activities.values() {
        let Ok(info) = crate::proto::Activityinfo::decode(bytes.as_slice()) else {
            continue;
        };
        if info.stop_time != 0 && info.stop_time <= now {
            continue;
        }
        if let Some(existing) = activities.iter_mut().find(|entry| entry.id == info.id) {
            *existing = info;
        } else {
            activities.push(info);
        }
    }
}

pub fn rank(ctx: &Ctx<'_>, commander: Commander, request: Cs23025) -> Option<Sc23026> {
    if !crate::minigame::playroom::GAME_TYPES.contains(&request.game_type) {
        return None;
    }
    let Some((profile, mut activities)) = ctx.snapshot.and_then(|snapshot| {
        Some((
            Sc11003::decode(snapshot.payload(11003)?).ok()?,
            Sc11200::decode(snapshot.payload(11200)?).ok()?,
        ))
    }) else {
        return Some(Sc23026 {
            rank_list: Vec::new(),
        });
    };
    if let Some(state) = ctx.player_state {
        let _ = state.read(Some(commander.0), |doc| {
            if let Some(state) = &doc.activity_permanent {
                apply_saved_activities(
                    &mut activities.activity_list,
                    state,
                    ctx.clock.unix_seconds(),
                );
            }
        });
    }
    let score = season_score(
        request.game_type,
        &activities.activity_list,
        ctx.clock.unix_seconds(),
        |id| ctx.gamedata?.activity_template(id)?.get("type")?.as_u64(),
    );
    let rank_list = score
        .map(|score| PtgcPlayerRank {
            player: PtgcPlayer {
                id: commander.0,
                level: profile.level,
                name: profile.name,
                guild_name: String::new(),
                display: profile.display,
                user_view: Vec::new(),
            },
            score,
        })
        .into_iter()
        .collect();
    Some(Sc23026 { rank_list })
}

pub fn scene_load(ctx: &Ctx<'_>, commander: Commander, request: Cs23027) -> Option<Reply<Sc23028>> {
    if request.progress == 100 {
        let auction = ctx.player_state?.write(Some(commander.0), |doc| {
            let social = doc
                .auction_game_social
                .as_mut()
                .filter(|state| state.awaiting_load && !state.forfeited)
                .ok_or(())?;
            social.awaiting_load = false;
            doc.auction_game.get_or_insert_with(Default::default).round = 1;
            Ok::<_, ()>(())
        })?;
        if auction.is_ok() {
            return Some(Reply::from(Sc23028 { result: 0 }).with_push(
                23401,
                &super::auctiongame_packets::round_push(1, ctx.clock.unix_seconds()),
            ));
        }
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let room = doc.playroom.as_mut().ok_or(RESULT_INVALID)?;
        if request.progress > 100 {
            return Err(RESULT_INVALID);
        }
        let loading = room.phase == RoomPhase::Loading;
        if loading || room.phase == RoomPhase::Waiting {
            room.load_progress = request.progress;
        }
        if loading && request.progress == 100 {
            room.phase = RoomPhase::Playing;
            if room.game_type == CHEATER_GAME_TYPE {
                doc.cheater_tavern = Some(CheaterTavernState {
                    bots: 3,
                    deadline: ctx.clock.unix_seconds().saturating_add(40),
                    next_type: 1,
                    ..Default::default()
                });
            }
        }
        Ok((*room, loading))
    })?;
    let Ok((room, loading)) = result else {
        return Some(
            Sc23028 {
                result: RESULT_INVALID,
            }
            .into(),
        );
    };
    let mut reply = Reply::from(Sc23028 { result: 0 });
    if loading {
        reply = reply.with_push(
            23094,
            &super::playroom_actions::room_load(ctx, commander, room)?,
        );
        if room.phase == RoomPhase::Playing && room.game_type == CHEATER_GAME_TYPE {
            reply = reply.with_push(23101, &tavern_start(ctx, commander, 3, 1)?);
        }
    }
    Some(reply)
}

pub fn cheater_solo(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs23109,
) -> Option<Reply<Sc23110>> {
    if !(1..=3).contains(&request.bot_num) {
        return Some(
            Sc23110 {
                result: RESULT_INVALID,
            }
            .into(),
        );
    }
    let push = tavern_start(ctx, commander, request.bot_num, 1)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        doc.cheater_tavern = Some(CheaterTavernState {
            bots: request.bot_num,
            solo: true,
            deadline: push.auto_time,
            next_type: 1,
            ..Default::default()
        });
        Ok::<_, ()>(())
    })?;
    Some(if result.is_ok() {
        Reply::from(Sc23110 { result: 0 }).with_push(23101, &push)
    } else {
        Sc23110 {
            result: RESULT_INVALID,
        }
        .into()
    })
}

pub fn cheater_end_solo(ctx: &Ctx<'_>, commander: Commander, request: Cs23111) -> Option<Sc23112> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if request.r#type != 1 || !doc.cheater_tavern.as_ref().is_some_and(|state| state.solo) {
            return Err(());
        }
        doc.cheater_tavern = None;
        Ok(())
    })?;
    Some(Sc23112 {
        result: if result.is_ok() { 0 } else { RESULT_INVALID },
    })
}

fn tavern_start(ctx: &Ctx<'_>, commander: Commander, bots: u32, room_type: u32) -> Option<Sc23101> {
    let snapshot = ctx.snapshot?;
    let profile = snapshot.authenticated_profile(commander.0)?;
    let player = super::playroom::player_data(ctx, commander, profile.level)?;
    let (player_list, card_list) = tavern_data(player, bots);
    let now = ctx.clock.unix_seconds();
    Some(Sc23101 {
        player_list,
        real_card: 1,
        card_list,
        user_id: commander.0,
        auto_time: now.saturating_add(40),
        start_time: now,
        room_type,
    })
}

fn tavern_data(player: PtgcPlayer, bots: u32) -> (Vec<PtgcCheatBarPlayer>, Vec<PtgcCheatBarCard>) {
    let players = std::iter::once(player)
        .chain((1..=bots).map(|index| PtgcPlayer {
            id: u32::MAX - index,
            level: 1,
            name: format!("Bot {index}"),
            user_view: vec![crate::proto::PtgcGameUserView {
                game_type: CHEATER_GAME_TYPE,
                ..Default::default()
            }],
            ..Default::default()
        }))
        .enumerate()
        .map(|(index, player_info)| PtgcCheatBarPlayer {
            user_id: player_info.id,
            seat: index as u32 + 1,
            card_num: CARDS_PER_ROUND,
            bomb_list: Vec::new(),
            is_auto: 0,
            round_num: 0,
            player_info,
        })
        .collect();
    (players, tavern_cards(0))
}

fn tavern_cards(round: u32) -> Vec<PtgcCheatBarCard> {
    (1..=CARDS_PER_ROUND)
        .map(|key| PtgcCheatBarCard {
            key,
            id: [1, 2, 3, 99][((key - 1) + round % 4) as usize % 4],
        })
        .collect()
}

pub fn change_view_dress(ctx: &Ctx<'_>, commander: Commander, request: Cs23029) -> Option<Sc23030> {
    let success = update_island_snapshot(ctx, commander.0, |snapshot| {
        if ![CHANGE_DRESS_IN_ROOM, CHANGE_DRESS_OUT_ROOM].contains(&request.r#type)
            || !crate::minigame::playroom::GAME_TYPES.contains(&request.game_type)
        {
            return None;
        }
        let ship_sys = &mut snapshot.island.public_data.ship_sys;
        if request.ship_id != 0
            && !ship_sys
                .ship_list
                .iter()
                .any(|ship| ship.id == request.ship_id)
        {
            return None;
        }
        if let Some(game_ship) = ship_sys
            .game_ship_list
            .iter_mut()
            .find(|game_ship| game_ship.game_type == request.game_type)
        {
            game_ship.ship_id = request.ship_id;
        } else {
            ship_sys.game_ship_list.push(PbGameTypeShip {
                game_type: request.game_type,
                ship_id: request.ship_id,
            });
        }
        Some(())
    });
    Some(Sc23030 {
        result: u32::from(!success),
    })
}

pub fn cheater_operate(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs23103,
) -> Option<Reply<Sc23104>> {
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let state = document.cheater_tavern.as_mut().ok_or(())?;
        if !valid_operation(request.r#type, &request.arg_list)
            || !match request.r#type {
                OP_PUT_CARD => {
                    matches!(state.next_type, 1 | 2)
                        && request
                            .arg_list
                            .iter()
                            .all(|key| *key <= CARDS_PER_ROUND && !state.spent_cards.contains(key))
                }
                OP_QUERY => matches!(state.next_type, 2 | 3),
                OP_SHOOT => state.next_type == 5,
                _ => false,
            }
        {
            return Err(());
        }
        let deadline = now.saturating_add(40);
        let mut reply = Reply::from(Sc23104 { result: 0 });
        let bot = u32::MAX - 1 - (state.turn % state.bots.max(1));
        let update = |kind, user_id, return_list, next_user_id, next_type| Sc23105 {
            r#type: kind,
            user_id,
            return_list,
            next_user_id,
            next_type,
            auto_time: deadline,
        };
        match request.r#type {
            OP_PUT_CARD => {
                state.spent_cards.extend(&request.arg_list);
                let bot_plays = state.bots != 0 && state.turn < CARDS_PER_ROUND * state.bots;
                let next = if bot_plays { bot } else { commander.0 };
                let empty = state.spent_cards.len() == CARDS_PER_ROUND as usize;
                reply = reply.with_push(
                    23105,
                    &update(
                        OP_PUT_CARD,
                        commander.0,
                        vec![0, request.arg_list.len() as u32],
                        next,
                        if !bot_plays && empty { 3 } else { 1 },
                    ),
                );
                state.next_type = 1;
                if bot_plays {
                    state.turn += 1;
                    state.next_type = if state.spent_cards.len() == CARDS_PER_ROUND as usize {
                        3
                    } else {
                        2
                    };
                    reply = reply.with_push(
                        23105,
                        &update(OP_PUT_CARD, bot, vec![0, 1], commander.0, state.next_type),
                    );
                } else if state.spent_cards.len() == CARDS_PER_ROUND as usize {
                    state.next_type = 3;
                }
            }
            OP_QUERY => {
                let last = state.turn.checked_sub(1).ok_or(())?;
                let card = tavern_cards(state.round)[(last / state.bots.max(1)) as usize].id;
                let truthful = card == state.round % 3 + 1 || card == 99;
                let shooter = if truthful {
                    commander.0
                } else {
                    u32::MAX - 1 - last % state.bots.max(1)
                };
                state.next_type = 5;
                reply = reply.with_push(
                    23105,
                    &update(
                        OP_QUERY,
                        commander.0,
                        vec![u32::from(!truthful), card],
                        shooter,
                        if truthful { 5 } else { 4 },
                    ),
                );
                if !truthful {
                    reply = finish_tavern_round(state, commander.0, shooter, deadline, reply);
                }
            }
            OP_SHOOT => {
                reply = finish_tavern_round(state, commander.0, commander.0, deadline, reply);
            }
            _ => unreachable!(),
        }
        state.deadline = deadline;
        if state.operations.len() == MAX_OPERATIONS {
            state.operations.remove(0);
        }
        state.operations.push(CheaterTavernOperation {
            operation_type: request.r#type,
            arg_list: request.arg_list,
        });
        Ok(reply)
    })?;
    Some(result.unwrap_or_else(|_: StoreError<()>| {
        Sc23104 {
            result: RESULT_INVALID,
        }
        .into()
    }))
}

fn finish_tavern_round(
    state: &mut CheaterTavernState,
    user_id: u32,
    shooter: u32,
    deadline: u32,
    reply: Reply<Sc23104>,
) -> Reply<Sc23104> {
    state.next_type = 1;
    state.round = state.round.saturating_add(1);
    state.turn = 0;
    state.spent_cards.clear();
    reply
        .with_push(
            23105,
            &Sc23105 {
                r#type: OP_SHOOT,
                user_id: shooter,
                return_list: vec![state.round % 6 + 1, 0],
                next_user_id: user_id,
                next_type: 1,
                auto_time: deadline,
            },
        )
        .with_push(
            23102,
            &Sc23102 {
                real_card: state.round % 3 + 1,
                card_list: tavern_cards(state.round),
                user_id,
                auto_time: deadline,
                turn_num: state.round,
            },
        )
}

pub fn cheater_reconnect(ctx: &Ctx<'_>, commander: Commander, request: Cs23106) -> Option<Sc23107> {
    let invalid = || Sc23107 {
        result: RESULT_INVALID,
        ..Default::default()
    };
    if request.r#type != 1 {
        return Some(invalid());
    }
    let profile = ctx.snapshot?.authenticated_profile(commander.0)?;
    let player = super::playroom::player_data(ctx, commander, profile.level)?;
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let state = document.cheater_tavern.as_mut().ok_or(())?;
        state.delegate_active = true;
        Ok::<_, ()>(state.clone())
    })?;
    let Ok(state) = result else {
        return Some(invalid());
    };
    let (mut player_list, _) = tavern_data(player, state.bots);
    let mut card_list = tavern_cards(state.round);
    card_list.retain(|card| !state.spent_cards.contains(&card.key));
    player_list[0].card_num = card_list.len() as u32;
    player_list[0].is_auto = 1;
    for (index, bot) in player_list.iter_mut().skip(1).enumerate() {
        let played = state.turn.div_ceil(state.bots).min(CARDS_PER_ROUND);
        let played = if state.turn % state.bots != 0 && index as u32 >= state.turn % state.bots {
            played.saturating_sub(1)
        } else {
            played
        };
        bot.card_num -= played;
    }
    Some(Sc23107 {
        result: 0,
        player_list,
        real_card: state.round % 3 + 1,
        card_num: card_list.len() as u32,
        card_list,
        user_id: commander.0,
        opt_type: state.next_type,
        auto_time: state.deadline,
        turn_num: state.round,
        room_type: if state.solo { 1 } else { 3 },
        out_player_list: Vec::new(),
    })
}

pub fn cheater_cancel_delegate(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs23113,
) -> Option<Reply<Sc23114>> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.r#type != 1 {
            return Err(());
        }
        document.cheater_tavern.as_mut().ok_or(())?.delegate_active = false;
        Ok(())
    })?;
    Some(if result.is_ok() {
        Reply::from(Sc23114 { result: 0 }).with_push(
            23115,
            &Sc23115 {
                user_id: commander.0,
                state: 0,
            },
        )
    } else {
        Sc23114 {
            result: RESULT_INVALID,
        }
        .into()
    })
}

fn update_island_snapshot(
    ctx: &Ctx<'_>,
    commander: u32,
    action: impl FnOnce(&mut Sc21201) -> Option<()>,
) -> bool {
    ctx.player_state
        .and_then(|state| {
            state.write(Some(commander), |document| {
                let mut snapshot = match &document.island {
                    Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
                    None => crate::island::snapshot::initial(commander, ctx.gamedata),
                };
                action(&mut snapshot).ok_or(())?;
                let saved = crate::island::snapshot::IslandState {
                    snapshot: snapshot.encode_to_vec(),
                };
                if !saved.valid(commander) {
                    return Err(());
                }
                document.island = Some(saved);
                Ok(())
            })
        })
        .is_some_and(|result| result.is_ok())
}

fn valid_operation(operation_type: u32, args: &[u32]) -> bool {
    match operation_type {
        OP_PUT_CARD => {
            !args.is_empty()
                && args.len() <= MAX_CARD_SELECTION
                && args.iter().all(|key| *key > 0)
                && unique(args)
        }
        OP_QUERY | OP_SHOOT => args.is_empty(),
        _ => false,
    }
}

fn unique(values: &[u32]) -> bool {
    values
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>()
        .len()
        == values.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rank_uses_active_season_score_for_the_matching_game() {
        let activities = vec![crate::proto::Activityinfo {
            id: 42,
            stop_time: 200,
            data1: Some(350),
            ..Default::default()
        }];
        let kind = |id| (id == 42).then_some(CHEATER_ACTIVITY_TYPE);
        assert_eq!(season_score(101, &activities, 100, kind), Some(350));
        assert_eq!(season_score(105, &activities, 100, kind), None);
        assert_eq!(season_score(101, &activities, 200, kind), None);
    }

    #[test]
    fn rank_uses_saved_season_activity_instead_of_stale_snapshot() {
        let mut activities = vec![crate::proto::Activityinfo {
            id: 42,
            stop_time: 300,
            data1: Some(10),
            ..Default::default()
        }];
        let updated = crate::proto::Activityinfo {
            id: 42,
            stop_time: 300,
            data1: Some(350),
            ..Default::default()
        };
        let mut state = crate::activity::permanent::PermanentState::default();
        state.rerun_activities.insert(42, updated.encode_to_vec());
        apply_saved_activities(&mut activities, &state, 100);
        assert_eq!(
            season_score(101, &activities, 100, |_| Some(801)),
            Some(350)
        );
    }

    #[test]
    fn cheater_tavern_operations_match_lua_action_shapes() {
        assert!(valid_operation(OP_PUT_CARD, &[1, 3, 5]));
        assert!(valid_operation(OP_QUERY, &[]));
        assert!(valid_operation(OP_SHOOT, &[]));
        assert!(!valid_operation(OP_PUT_CARD, &[]));
        assert!(!valid_operation(OP_PUT_CARD, &[1, 1]));
        assert!(!valid_operation(OP_PUT_CARD, &[1, 2, 3, 4]));
        assert!(!valid_operation(OP_QUERY, &[1]));
        assert!(!valid_operation(4, &[]));
    }

    #[test]
    fn cheater_tavern_operation_history_is_bounded_and_validated() {
        let mut state = CheaterTavernState {
            operations: (0..MAX_OPERATIONS)
                .map(|_| CheaterTavernOperation {
                    operation_type: OP_QUERY,
                    arg_list: vec![],
                })
                .collect(),
            delegate_active: false,
            bots: 0,
            ..Default::default()
        };
        assert!(state.valid());
        state.operations.push(CheaterTavernOperation {
            operation_type: OP_QUERY,
            arg_list: vec![],
        });
        assert!(!state.valid());
    }
}
