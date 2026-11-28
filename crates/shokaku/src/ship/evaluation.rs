use crate::{
    network::router::{Commander, Ctx},
    player::{document::PlayerDocument, store::StoreError},
    proto,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const RESULT_INVALID: u32 = 1;
const RESULT_ALREADY_REVIEWED: u32 = 7;
const RESULT_DISCUSSION_NOT_FOUND: u32 = 20;
const RESULT_REASON_TOO_LONG: usize = 200;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShipEvaluationState {
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub reviewed: BTreeSet<(u32, u32)>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub reported: BTreeMap<(u32, u32), String>,
}

impl ShipEvaluationState {
    pub fn valid(&self) -> bool {
        self.reviewed.len() <= 100_000
            && self.reported.len() <= 100_000
            && self
                .reviewed
                .iter()
                .all(|(group, discussion)| *group != 0 && *discussion != 0)
            && self.reported.iter().all(|((group, discussion), reason)| {
                *group != 0
                    && *discussion != 0
                    && !reason.trim().is_empty()
                    && reason.chars().count() <= RESULT_REASON_TOO_LONG
            })
    }
}

fn contains_discussion(doc: &PlayerDocument, group_id: u32, discussion_id: u32) -> bool {
    doc.ship_discussions
        .get(&group_id)
        .is_some_and(|items| items.iter().any(|item| item.id == discussion_id))
}

pub fn review(ctx: &Ctx<'_>, commander: Commander, req: proto::Cs17105) -> Option<proto::Sc17106> {
    let state = ctx.player_state?;
    let result = if req.ship_group_id == 0
        || req.discuss_id == 0
        || req.good_or_bad != 0
        || !crate::ship::collection::owns_group(ctx, commander, req.ship_group_id)?
    {
        RESULT_INVALID
    } else {
        match state.write(Some(commander.0), |doc| {
            if !contains_discussion(doc, req.ship_group_id, req.discuss_id) {
                return Err(RESULT_DISCUSSION_NOT_FOUND);
            }
            let evaluation = doc
                .ship_evaluation
                .get_or_insert_with(ShipEvaluationState::default);
            if !evaluation
                .reviewed
                .insert((req.ship_group_id, req.discuss_id))
            {
                return Err(RESULT_ALREADY_REVIEWED);
            }
            let discussion = doc
                .ship_discussions
                .get_mut(&req.ship_group_id)
                .and_then(|items| items.iter_mut().find(|item| item.id == req.discuss_id))
                .ok_or(RESULT_DISCUSSION_NOT_FOUND)?;
            if req.good_or_bad == 0 {
                discussion.good_count = discussion.good_count.saturating_add(1);
            } else {
                discussion.bad_count = discussion.bad_count.saturating_add(1);
            }
            Ok::<_, u32>(())
        })? {
            Ok(()) => 0,
            Err(StoreError::Rejected(result)) => result,
            Err(StoreError::Persist(_)) => RESULT_INVALID,
        }
    };
    Some(proto::Sc17106 { result })
}

pub fn report(ctx: &Ctx<'_>, commander: Commander, req: proto::Cs17109) -> Option<proto::Sc17110> {
    let state = ctx.player_state?;
    let report_level = ctx
        .gamedata
        .and_then(|data| data.gameset("report_level_limit"))
        .and_then(|entry| u32::try_from(entry.key_value).ok())
        .unwrap_or(75);
    let commander_level = ctx
        .snapshot?
        .payload(11003)
        .and_then(crate::wire::WireMessage::parse)
        .and_then(|wire| wire.last_varint(3))
        .and_then(|level| u32::try_from(level).ok())
        .unwrap_or_default();
    let result = if commander_level < report_level {
        41
    } else if req.ship_group_id == 0
        || req.discuss_id == 0
        || req.reason.trim().is_empty()
        || req.reason.chars().count() > RESULT_REASON_TOO_LONG
        || !crate::ship::collection::owns_group(ctx, commander, req.ship_group_id)?
    {
        RESULT_INVALID
    } else {
        match state.write(Some(commander.0), |doc| {
            if !contains_discussion(doc, req.ship_group_id, req.discuss_id) {
                return Err(RESULT_DISCUSSION_NOT_FOUND);
            }
            let evaluation = doc
                .ship_evaluation
                .get_or_insert_with(ShipEvaluationState::default);
            if evaluation
                .reported
                .contains_key(&(req.ship_group_id, req.discuss_id))
            {
                return Err(RESULT_ALREADY_REVIEWED);
            }
            evaluation
                .reported
                .insert((req.ship_group_id, req.discuss_id), req.reason.clone());
            Ok::<_, u32>(())
        })? {
            Ok(()) => 0,
            Err(StoreError::Rejected(result)) => result,
            Err(StoreError::Persist(_)) => RESULT_INVALID,
        }
    };
    Some(proto::Sc17110 { result })
}
