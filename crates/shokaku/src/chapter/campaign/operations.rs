use super::{
    engagement::skip_encounter,
    fleet_supply::{repair_fleets, resupply_fleet},
    map_actions::{activate_story, open_box, toggle_barrier},
    navigation::{handle_ambush, move_fleet, relocate_submarine},
    retreat::retreat,
    session::{CellFlag, ChapterCell, ChapterPos, ChapterShip, CurrentChapter, store_chapter},
    tactics::{support_strike, use_strategy},
};
use crate::{
    network::router::{Commander, Ctx},
    packet::{Packet, Required},
    player::store::StoreError,
};
use prost::Message;
use shokaku_core::proto;

pub(super) const OP_RETREAT: u32 = 0;
pub(super) const OP_MOVE: u32 = 1;
pub(super) const OP_BOX: u32 = 2;
pub(super) const OP_AMBUSH: u32 = 4;
pub(super) const OP_STRATEGY: u32 = 5;
pub(super) const OP_REPAIR: u32 = 6;
pub(super) const OP_SUPPLY: u32 = 7;
pub(super) const OP_ENEMY_ROUND: u32 = 8;
pub(super) const OP_SUB_STATE: u32 = 9;
pub(super) const OP_STORY: u32 = 10;
pub(super) const OP_BARRIER: u32 = 16;
pub(super) const OP_SUB_TELEPORT: u32 = 19;
pub(super) const OP_PRE_CLEAR: u32 = 30;
pub(super) const OP_SUB_STRIKE: u32 = 31;
pub(super) const OP_REQUEST: u32 = 49;
pub(super) const OP_SKIP_BATTLE: u32 = 99;

#[derive(Clone, PartialEq, Message)]
pub struct OpRequest {
    #[prost(uint32, required, tag = "1")]
    pub(super) act: u32,
    #[prost(uint32, required, tag = "2")]
    pub(super) group_id: u32,
    #[prost(uint32, optional, tag = "3")]
    pub(super) arg1: Option<u32>,
    #[prost(uint32, optional, tag = "4")]
    pub(super) arg2: Option<u32>,
    #[prost(uint32, optional, tag = "5")]
    pub(super) arg3: Option<u32>,
    #[prost(uint32, optional, tag = "6")]
    pub(super) arg4: Option<u32>,
    #[prost(uint32, optional, tag = "7")]
    pub(super) arg5: Option<u32>,
}
impl Required for OpRequest {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, Message)]
pub struct OpResponse {
    #[prost(uint32, required, tag = "1")]
    pub(super) result: u32,
    #[prost(message, repeated, tag = "2")]
    pub(super) move_path: Vec<ChapterPos>,
    #[prost(message, repeated, tag = "3")]
    pub(super) drop_list: Vec<proto::Dropinfo>,
    #[prost(message, repeated, tag = "15")]
    pub(super) extra_drop_list: Vec<proto::Dropinfo>,
    #[prost(uint32, repeated, packed = "false", tag = "11")]
    pub(super) buff_list: Vec<u32>,
    #[prost(message, repeated, tag = "4")]
    pub(super) map_update: Vec<ChapterCell>,
    #[prost(message, repeated, tag = "5")]
    pub(super) ship_update: Vec<ChapterShip>,
    #[prost(message, repeated, tag = "7")]
    pub(super) ai_act_list: Vec<TacticAction>,
    #[prost(message, repeated, tag = "14")]
    pub(super) cell_flag_list: Vec<CellFlag>,
    #[prost(uint32, optional, tag = "16")]
    pub(super) auto_battle_time_update: Option<u32>,
}

#[derive(Clone, PartialEq, Message)]
pub(super) struct TacticAction {
    #[prost(message, required, tag = "1")]
    pub(super) ai_pos: ChapterPos,
    #[prost(message, optional, tag = "3")]
    pub(super) target_pos: Option<ChapterPos>,
    #[prost(message, repeated, tag = "5")]
    pub(super) map_update: Vec<ChapterCell>,
    #[prost(uint32, optional, tag = "8")]
    pub(super) act_type: Option<u32>,
}

pub struct ChapterOp;
impl Packet for ChapterOp {
    const REQUEST: u16 = 13103;
    const RESPONSE: u16 = 13104;
    type Request = OpRequest;
    type Response = OpResponse;
    fn failure_response() -> Option<Self::Response> {
        Some(OpResponse {
            result: 1,
            ..Default::default()
        })
    }
}

pub fn operation(ctx: &Ctx<'_>, commander: Commander, request: OpRequest) -> Option<OpResponse> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let Some(bytes) = doc.chapter_session.as_ref() else {
            return Err(());
        };
        let mut chapter = CurrentChapter::decode(bytes.as_slice()).map_err(|_| ())?;
        let mut response = OpResponse {
            result: 0,
            auto_battle_time_update: Some(0),
            ..Default::default()
        };
        match request.act {
            OP_RETREAT => retreat(ctx, doc, &mut chapter, &request, &mut response)?,
            OP_MOVE => move_fleet(ctx, doc, &mut chapter, &request, &mut response)?,
            OP_ENEMY_ROUND => chapter.round = chapter.round.saturating_add(1),
            OP_SUB_STATE => chapter.submarine_auto = request.arg1,
            OP_AMBUSH => handle_ambush(ctx, doc, &mut chapter, &request, &mut response)?,
            OP_BOX => open_box(ctx, doc, &mut chapter, request.group_id, &mut response).ok_or(())?,
            OP_REPAIR => repair_fleets(ctx, doc, &mut chapter, &mut response)?,
            OP_SUPPLY => resupply_fleet(ctx, doc, &mut chapter, &request)?,
            OP_STRATEGY => use_strategy(ctx, doc, &mut chapter, &request, &mut response)?,
            OP_STORY => activate_story(&mut chapter, &request, &mut response)?,
            OP_BARRIER => toggle_barrier(ctx, &mut chapter, &request)?,
            OP_SUB_TELEPORT => relocate_submarine(ctx, &mut chapter, &request, &mut response)?,
            OP_SKIP_BATTLE | OP_PRE_CLEAR => {
                skip_encounter(ctx, doc, &mut chapter, &request, &mut response)?
            }
            OP_SUB_STRIKE => support_strike(ctx, &mut chapter, &request, &mut response)?,
            OP_REQUEST => describe_map(&chapter, &request, &mut response),
            _ => {}
        }
        if request.group_id > 0
            && chapter
                .main_group_list
                .iter()
                .any(|group| group.id == request.group_id)
        {
            chapter.last_group = Some(request.group_id);
        }
        if doc.chapter_session.is_some() && !store_chapter(doc, &chapter) {
            return Err(());
        }
        Ok(response)
    })?;
    match result {
        Ok(response) => Some(response),
        Err(StoreError::Rejected(())) => Some(OpResponse {
            result: 1,
            auto_battle_time_update: Some(0),
            ..Default::default()
        }),
        Err(StoreError::Persist(_)) => None,
    }
}

fn describe_map(chapter: &CurrentChapter, request: &OpRequest, response: &mut OpResponse) {
    if let Some(group) = chapter
        .main_group_list
        .iter()
        .find(|g| g.id == request.group_id)
    {
        response.move_path.push(group.pos.clone());
        response.ship_update = group.ship_list.clone();
    }
    response.map_update = chapter.cell_list.clone();
    response.cell_flag_list = chapter.cell_flag_list.clone();
}
