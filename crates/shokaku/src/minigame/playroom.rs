use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::store::StoreError,
    proto::{
        Cs23001, Cs23003, Cs23005, Cs23007, Cs23009, Cs23011, Cs23013, Cs23015, PtgcPlayer,
        PtgcRoom, PtgcRoomSimple, PtgcTeam, Sc11003, Sc23002, Sc23004, Sc23006, Sc23008, Sc23010,
        Sc23012, Sc23014, Sc23016,
    },
};
use prost::Message;
use serde::{Deserialize, Serialize};

pub const ROOM_TYPES: [u32; 3] = [1, 2, 3];
pub const GAME_TYPES: [u32; 5] = [0, 101, 105, 106, 107];
pub const RESULT_INVALID: u32 = 1;
pub const RESULT_FULL: u32 = 6;
pub const RESULT_QUICK_MATCH_FAILED: u32 = 20;
pub const EXIT_MATCH_COOLDOWN_SECONDS: u32 = 0;

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayRoomState {
    pub room_type: u32,
    pub game_type: u32,
    #[serde(default = "default_team_id")]
    pub team_id: u32,
    #[serde(default)]
    pub ready: bool,
    #[serde(default)]
    pub load_progress: u32,
    #[serde(default)]
    pub phase: RoomPhase,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoomPhase {
    #[default]
    Waiting,
    Preparing,
    Loading,
    Playing,
}

fn default_team_id() -> u32 {
    1
}

impl PlayRoomState {
    pub fn valid(&self) -> bool {
        ROOM_TYPES.contains(&self.room_type)
            && GAME_TYPES.contains(&self.game_type)
            && self.team_id <= max_team_count(self.game_type)
            && self.load_progress <= 100
    }
}

pub struct RoomList;
impl Packet for RoomList {
    const REQUEST: u16 = 23001;
    const RESPONSE: u16 = 23002;
    type Request = Cs23001;
    type Response = Sc23002;
}

pub struct RoomInfo;
impl Packet for RoomInfo {
    const REQUEST: u16 = 23003;
    const RESPONSE: u16 = 23004;
    type Request = Cs23003;
    type Response = Sc23004;
}

pub struct CreateRoom;
impl Packet for CreateRoom {
    const REQUEST: u16 = 23005;
    const RESPONSE: u16 = 23006;
    type Request = Cs23005;
    type Response = Sc23006;
}

pub struct JoinRoom;
impl Packet for JoinRoom {
    const REQUEST: u16 = 23007;
    const RESPONSE: u16 = 23008;
    type Request = Cs23007;
    type Response = Sc23008;
}

pub struct SwitchViewer;
impl Packet for SwitchViewer {
    const REQUEST: u16 = 23009;
    const RESPONSE: u16 = 23010;
    type Request = Cs23009;
    type Response = Sc23010;
}

pub struct ExitRoom;
impl Packet for ExitRoom {
    const REQUEST: u16 = 23011;
    const RESPONSE: u16 = 23012;
    type Request = Cs23011;
    type Response = Sc23012;
}

pub struct Kick;
impl Packet for Kick {
    const REQUEST: u16 = 23013;
    const RESPONSE: u16 = 23014;
    type Request = Cs23013;
    type Response = Sc23014;
}

pub struct Ready;
impl Packet for Ready {
    const REQUEST: u16 = 23015;
    const RESPONSE: u16 = 23016;
    type Request = Cs23015;
    type Response = Sc23016;
}

pub fn room_list(ctx: &Ctx<'_>, commander: Commander, _request: Cs23001) -> Option<Sc23002> {
    let snapshot = ctx.snapshot?;
    snapshot.authenticated_profile(commander.0)?;
    let room = ctx
        .player_state?
        .read(Some(commander.0), |document| document.playroom)?;
    let name = player_name(snapshot, commander.0)?;
    Some(Sc23002 {
        room_list: room.map_or_else(Vec::new, |room| vec![simple_room(commander.0, &room, name)]),
    })
}

pub fn room_info(ctx: &Ctx<'_>, commander: Commander, request: Cs23003) -> Option<Sc23004> {
    let profile = ctx.snapshot?.authenticated_profile(commander.0)?;
    let player = player_data(ctx, commander, profile.level)?;
    let room = if request.arg == 1 {
        ctx.player_state?
            .read(Some(commander.0), |document| document.playroom)?
            .map(|state| room_data(commander.0, state, player))
    } else {
        None
    };
    Some(Sc23004 {
        result: if request.arg == 1 { 0 } else { RESULT_INVALID },
        room: Some(room.unwrap_or_else(empty_room)),
    })
}

pub fn create_room(ctx: &Ctx<'_>, commander: Commander, request: Cs23005) -> Option<Sc23006> {
    let profile = ctx.snapshot?.authenticated_profile(commander.0)?;
    let valid = ROOM_TYPES.contains(&request.r#type) && GAME_TYPES.contains(&request.game_type);
    if !valid {
        return Some(Sc23006 {
            result: RESULT_INVALID,
            room: None,
            cd: None,
        });
    }
    let state = PlayRoomState {
        room_type: request.r#type,
        game_type: request.game_type,
        team_id: 1,
        ready: false,
        load_progress: 0,
        phase: RoomPhase::Waiting,
    };
    let persisted = ctx.player_state?.write(Some(commander.0), |document| {
        document.playroom = Some(state);
        Ok::<_, ()>(())
    })?;
    let result = match persisted {
        Ok(()) => 0,
        Err(StoreError::Rejected(())) | Err(StoreError::Persist(_)) => RESULT_INVALID,
    };
    let room = if result == 0 {
        Some(room_data(
            commander.0,
            state,
            player_data(ctx, commander, profile.level)?,
        ))
    } else {
        None
    };
    Some(Sc23006 {
        result,
        room,
        cd: None,
    })
}

pub fn join_room(ctx: &Ctx<'_>, commander: Commander, request: Cs23007) -> Option<Sc23008> {
    let profile = ctx.snapshot?.authenticated_profile(commander.0)?;
    let room = ctx
        .player_state?
        .read(Some(commander.0), |document| document.playroom)?;
    let is_quick_match = request.room_id == 0;
    let owns_room = room.is_some() && request.room_id == commander.0;
    let result = if owns_room {
        0
    } else if is_quick_match {
        RESULT_QUICK_MATCH_FAILED
    } else {
        RESULT_INVALID
    };
    Some(Sc23008 {
        result,
        room: if result == 0 {
            Some(room_data(
                commander.0,
                room?,
                player_data(ctx, commander, profile.level)?,
            ))
        } else {
            None
        },
        cd: None,
    })
}

pub fn switch_viewer(ctx: &Ctx<'_>, commander: Commander, request: Cs23009) -> Option<Sc23010> {
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |document| {
        let Some(room) = document.playroom.as_mut() else {
            return Err(RESULT_INVALID);
        };
        if request.team_id > max_team_count(room.game_type) {
            return Err(RESULT_INVALID);
        }
        room.team_id = request.team_id;
        room.ready = false;
        Ok(())
    })?;
    Some(Sc23010 {
        result: match result {
            Ok(()) => 0,
            Err(StoreError::Rejected(code)) => code,
            Err(StoreError::Persist(_)) => RESULT_INVALID,
        },
    })
}

pub fn exit_room(ctx: &Ctx<'_>, commander: Commander, request: Cs23011) -> Option<Sc23012> {
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |document| {
        if request.arg != 1 {
            return Err(RESULT_INVALID);
        }
        document.playroom = None;
        Ok(())
    })?;
    match result {
        Ok(()) => Some(Sc23012 {
            time: EXIT_MATCH_COOLDOWN_SECONDS,
        }),
        Err(StoreError::Rejected(_)) | Err(StoreError::Persist(_)) => None,
    }
}

pub fn kick(ctx: &Ctx<'_>, commander: Commander, request: Cs23013) -> Option<Sc23014> {
    let room = ctx
        .player_state?
        .read(Some(commander.0), |document| document.playroom)?;
    let _is_other_member = room.is_some() && request.user_id != 0 && request.user_id != commander.0;
    Some(Sc23014 {
        result: RESULT_INVALID,
    })
}

pub fn ready(ctx: &Ctx<'_>, commander: Commander, request: Cs23015) -> Option<Sc23016> {
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if request.arg > 1 {
            return Err(RESULT_INVALID);
        }
        let Some(room) = document.playroom.as_mut() else {
            return Err(RESULT_INVALID);
        };
        if room.team_id == 0 {
            return Err(RESULT_INVALID);
        }
        room.ready = request.arg == 1;
        Ok(())
    })?;
    Some(Sc23016 {
        result: match result {
            Ok(()) => 0,
            Err(StoreError::Rejected(code)) => code,
            Err(StoreError::Persist(_)) => RESULT_INVALID,
        },
    })
}

fn max_team_count(game_type: u32) -> u32 {
    match game_type {
        0 => 2,
        101 | 105..=107 => 4,
        _ => 0,
    }
}

fn player_name(snapshot: &crate::login::snapshot::Snapshot, commander: u32) -> Option<String> {
    Some(Sc11003::decode(snapshot.payload(11003)?).ok()?.name)
        .filter(|name| !name.is_empty())
        .or_else(|| Some(format!("{commander}")))
}

pub(super) fn player_data(ctx: &Ctx<'_>, commander: Commander, level: u32) -> Option<PtgcPlayer> {
    let snapshot = ctx.snapshot?;
    let profile = Sc11003::decode(snapshot.payload(11003)?).ok()?;
    let island = ctx
        .player_state
        .and_then(|state| {
            state.read(Some(commander.0), |doc| {
                crate::proto::Sc21201::decode(doc.island.as_ref()?.snapshot.as_slice()).ok()
            })
        })
        .flatten();
    let ships = island.as_ref().map(|s| &s.island.public_data.ship_sys);
    let user_view = GAME_TYPES
        .iter()
        .map(|&game_type| {
            let ship_id = ships
                .and_then(|s| s.game_ship_list.iter().find(|v| v.game_type == game_type))
                .map_or(0, |v| v.ship_id);
            let skin_id = ships
                .and_then(|s| s.ship_list.iter().find(|v| v.id == ship_id))
                .map_or(0, |v| v.cur_skin_id);
            crate::proto::PtgcGameUserView {
                game_type,
                ship_id,
                skin_id,
                ..Default::default()
            }
        })
        .collect();
    Some(PtgcPlayer {
        id: commander.0,
        level,
        name: player_name(snapshot, commander.0)?,
        guild_name: String::new(),
        display: profile.display,
        user_view,
    })
}

fn simple_room(commander: u32, state: &PlayRoomState, name: String) -> PtgcRoomSimple {
    PtgcRoomSimple {
        id: commander,
        r#type: state.room_type,
        game_type: state.game_type,
        name,
        player_num: u32::from(state.team_id != 0),
        play_flag: u32::from(matches!(
            state.phase,
            RoomPhase::Loading | RoomPhase::Playing
        )),
    }
}

pub(super) fn room_data(commander: u32, state: PlayRoomState, player: PtgcPlayer) -> PtgcRoom {
    PtgcRoom {
        id: commander,
        r#type: state.room_type,
        game_type: state.game_type,
        player_list: vec![player],
        team_list: (1..=max_team_count(state.game_type))
            .map(|team_id| PtgcTeam {
                user_id_list: if team_id == state.team_id {
                    vec![commander]
                } else {
                    Vec::new()
                },
            })
            .collect(),
        ready_list: if state.ready {
            vec![commander]
        } else {
            Vec::new()
        },
        play_flag: u32::from(matches!(
            state.phase,
            RoomPhase::Loading | RoomPhase::Playing
        )),
    }
}

fn empty_room() -> PtgcRoom {
    PtgcRoom {
        id: 0,
        r#type: 0,
        game_type: 0,
        player_list: Vec::new(),
        team_list: Vec::new(),
        ready_list: Vec::new(),
        play_flag: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_client_room_and_game_types() {
        for room_type in [1, 2, 3] {
            for game_type in GAME_TYPES {
                assert!(
                    PlayRoomState {
                        room_type,
                        game_type,
                        team_id: 1,
                        ready: false,
                        load_progress: 0,
                        phase: RoomPhase::Waiting,
                    }
                    .valid()
                );
            }
        }
        assert!(
            !PlayRoomState {
                room_type: 0,
                game_type: 101,
                team_id: 1,
                ready: false,
                load_progress: 0,
                phase: RoomPhase::Waiting,
            }
            .valid()
        );
        assert!(
            !PlayRoomState {
                room_type: 1,
                game_type: 102,
                team_id: 1,
                ready: false,
                load_progress: 0,
                phase: RoomPhase::Waiting,
            }
            .valid()
        );
    }

    #[test]
    fn room_projection_uses_commander_as_local_room_id() {
        let player = PtgcPlayer {
            id: 17,
            level: 20,
            name: "Captain".into(),
            guild_name: String::new(),
            display: None,
            user_view: Vec::new(),
        };
        let room = room_data(
            17,
            PlayRoomState {
                room_type: 2,
                game_type: 101,
                team_id: 1,
                ready: false,
                load_progress: 0,
                phase: RoomPhase::Waiting,
            },
            player,
        );
        assert_eq!(room.id, 17);
        assert_eq!(room.player_list.len(), 1);
        assert_eq!(room.team_list[0].user_id_list, [17]);
    }
}
