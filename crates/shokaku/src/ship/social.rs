use crate::{
    login::roster::Roster, player::document::PlayerDocument, player::gamedata::GameData, proto,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_DISPLAY_MEDALS: usize = 5;
pub const MAX_DAILY_SHARES: usize = 5;
pub const MAX_SHARE_CODE_LENGTH: usize = 256;
const MAX_SAVED_CODE_LENGTH: usize = MAX_SHARE_CODE_LENGTH + 20;
pub const MAX_SAVED_SHARES: usize = 4096;
pub const EQUIP_CODE_TAG_COUNT: u32 = 9;
pub const RECENT_DAYS: u32 = 3;
pub const RESULT_INVALID: u32 = 1;
pub const RESULT_ALREADY_TODAY: u32 = 7;
pub const RESULT_NOT_FOUND: u32 = 20;
pub const RESULT_SHARE_LIMIT: u32 = 44;
const SERVER_TIME_OFFSET_SECONDS: u32 = 9 * 60 * 60;
const SECONDS_PER_DAY: u32 = 24 * 60 * 60;
const MAX_RECENT_CODES: usize = 20;
const MAX_OLDER_CODES: usize = 100;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShipSocialState {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub display_medals: Vec<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub equip_codes: BTreeMap<u32, SavedEquipCode>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedEquipCode {
    pub shipgroup: u32,
    pub eqcode: String,
    pub shared_at: u32,
    pub like: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_liked_day: Option<u32>,
}

impl ShipSocialState {
    pub fn valid(&self) -> bool {
        self.display_medals.len() <= MAX_DISPLAY_MEDALS
            && self.display_medals.iter().all(|medal| *medal != 0)
            && self
                .display_medals
                .iter()
                .copied()
                .collect::<BTreeSet<_>>()
                .len()
                == self.display_medals.len()
            && self.equip_codes.len() <= MAX_SAVED_SHARES
            && self.equip_codes.iter().all(|(id, code)| {
                *id != 0
                    && code.shipgroup != 0
                    && code.eqcode.len() <= MAX_SAVED_CODE_LENGTH
                    && valid_equip_code(&code.eqcode, code.shipgroup)
            })
    }
}

pub struct DisplayMedals;
impl crate::packet::Packet for DisplayMedals {
    const REQUEST: u16 = 17_401;
    const RESPONSE: u16 = 17_402;
    type Request = proto::Cs17401;
    type Response = proto::Sc17402;
}

pub struct RequestEquipCodes;
impl crate::packet::Packet for RequestEquipCodes {
    const REQUEST: u16 = 17_601;
    const RESPONSE: u16 = 17_602;
    type Request = proto::Cs17601;
    type Response = proto::Sc17602;
}

pub struct ShareEquipCode;
impl crate::packet::Packet for ShareEquipCode {
    const REQUEST: u16 = 17_603;
    const RESPONSE: u16 = 17_604;
    type Request = proto::Cs17603;
    type Response = proto::Sc17604;
}

pub struct LikeEquipCode;
impl crate::packet::Packet for LikeEquipCode {
    const REQUEST: u16 = 17_605;
    const RESPONSE: u16 = 17_606;
    type Request = proto::Cs17605;
    type Response = proto::Sc17606;
}

pub struct ReportEquipCode;
impl crate::packet::Packet for ReportEquipCode {
    const REQUEST: u16 = 17_607;
    const RESPONSE: u16 = 17_608;
    type Request = proto::Cs17607;
    type Response = proto::Sc17608;
}

pub fn report_equip_code(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs17607,
) -> Option<proto::Sc17608> {
    const RESULT_DAILY_LIMIT: u32 = u32::MAX;
    const MAX_DAILY_REPORTS: usize = 10;
    let state = ctx.player_state?;
    let result = if request.shareid == 0
        || request.shipgroup == 0
        || !valid_report_type(request.report_type)
    {
        RESULT_INVALID
    } else {
        let day = server_day(ctx.clock.unix_seconds());
        match state.write(Some(commander.0), |doc| {
            let social = doc.ship_social.get_or_insert_with(ShipSocialState::default);
            if !social
                .equip_codes
                .get(&request.shareid)
                .is_some_and(|code| code.shipgroup == request.shipgroup)
            {
                return Err(RESULT_NOT_FOUND);
            }
            let reports = doc
                .equip_code_reports
                .get(&day)
                .copied()
                .unwrap_or_default();
            if reports as usize >= MAX_DAILY_REPORTS {
                return Err(RESULT_DAILY_LIMIT);
            }
            doc.equip_code_reports.insert(day, reports + 1);
            Ok(())
        })? {
            Ok(()) => 0,
            Err(crate::player::store::StoreError::Rejected(code)) => code,
            Err(crate::player::store::StoreError::Persist(_)) => RESULT_INVALID,
        }
    };
    Some(proto::Sc17608 { result })
}

fn valid_report_type(report_type: u32) -> bool {
    (1..=2).contains(&report_type)
}

pub fn display_medals(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs17401,
) -> Option<proto::Sc17402> {
    let state = ctx.player_state?;
    let result = if request.fixed_const != 1
        || request.medal_id.len() > MAX_DISPLAY_MEDALS
        || request.medal_id.contains(&0)
        || request
            .medal_id
            .iter()
            .copied()
            .collect::<BTreeSet<_>>()
            .len()
            != request.medal_id.len()
    {
        RESULT_INVALID
    } else if state
        .write(Some(commander.0), |doc| {
            doc.ship_social
                .get_or_insert_with(ShipSocialState::default)
                .display_medals = request.medal_id;
            Ok::<_, ()>(())
        })?
        .is_ok()
    {
        0
    } else {
        RESULT_INVALID
    };
    Some(proto::Sc17402 { result })
}

pub fn request_equip_codes(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs17601,
) -> Option<proto::Sc17602> {
    let state = ctx.player_state?;
    let owned = owns_group(
        ctx.snapshot?,
        ctx.grant,
        state,
        Some(ctx.gamedata?),
        request.shipgroup,
        commander.0,
    )?;
    if !owned {
        return Some(proto::Sc17602 {
            result: RESULT_INVALID,
            ..Default::default()
        });
    }
    let day = server_day(ctx.clock.unix_seconds());
    let codes = state.read(Some(commander.0), |doc| {
        doc.ship_social
            .as_ref()
            .map(|social| social.equip_codes.clone())
            .unwrap_or_default()
    })?;
    let mut recent = Vec::new();
    let mut older = Vec::new();
    for (&id, code) in &codes {
        if code.shipgroup != request.shipgroup {
            continue;
        }
        let info = proto::EqcodeShareInfo {
            id,
            eqcode: code.eqcode.clone(),
            like: code.like,
            eval_point: 0,
            state: 0,
        };
        if server_day(code.shared_at).saturating_add(RECENT_DAYS - 1) >= day {
            recent.push((code.shared_at, info));
        } else {
            older.push((code.like, code.shared_at, info));
        }
    }
    recent.sort_by_key(|(shared_at, info)| (std::cmp::Reverse(*shared_at), info.id));
    older.sort_by_key(|(like, shared_at, info)| {
        (
            std::cmp::Reverse(*like),
            std::cmp::Reverse(*shared_at),
            info.id,
        )
    });
    Some(proto::Sc17602 {
        result: 0,
        recent_infos: recent
            .into_iter()
            .take(MAX_RECENT_CODES)
            .map(|(_, info)| info)
            .collect(),
        infos: older
            .into_iter()
            .take(MAX_OLDER_CODES)
            .map(|(_, _, info)| info)
            .collect(),
    })
}

pub fn share_equip_code(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs17603,
) -> Option<proto::Sc17604> {
    let state = ctx.player_state?;
    let owned = owns_group(
        ctx.snapshot?,
        ctx.grant,
        state,
        Some(ctx.gamedata?),
        request.shipgroup,
        commander.0,
    )?;
    let day = server_day(ctx.clock.unix_seconds());
    let result = if !owned || !valid_equip_code(&request.eqcode, request.shipgroup) {
        RESULT_INVALID
    } else {
        match state.write(Some(commander.0), |doc| {
            let social = doc.ship_social.get_or_insert_with(ShipSocialState::default);
            if social.equip_codes.len() >= MAX_SAVED_SHARES {
                return Err(RESULT_SHARE_LIMIT);
            }
            if social.equip_codes.values().any(|code| {
                code.shipgroup == request.shipgroup && server_day(code.shared_at) == day
            }) {
                return Err(RESULT_ALREADY_TODAY);
            }
            let shared_today = social
                .equip_codes
                .values()
                .filter(|code| server_day(code.shared_at) == day)
                .count();
            if shared_today >= MAX_DAILY_SHARES {
                return Err(RESULT_SHARE_LIMIT);
            }
            let id = social
                .equip_codes
                .last_key_value()
                .map_or(1, |(id, _)| id.saturating_add(1));
            social.equip_codes.insert(
                id,
                SavedEquipCode {
                    shipgroup: request.shipgroup,
                    eqcode: request.eqcode,
                    shared_at: ctx.clock.unix_seconds(),
                    like: 0,
                    last_liked_day: None,
                },
            );
            Ok(())
        })? {
            Ok(()) => 0,
            Err(crate::player::store::StoreError::Rejected(code)) => code,
            Err(crate::player::store::StoreError::Persist(_)) => RESULT_INVALID,
        }
    };
    Some(proto::Sc17604 { result })
}

pub fn like_equip_code(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs17605,
) -> Option<proto::Sc17606> {
    let state = ctx.player_state?;
    let day = server_day(ctx.clock.unix_seconds());
    let result = match state.write(Some(commander.0), |doc| {
        let Some(code) = doc
            .ship_social
            .as_mut()
            .and_then(|social| social.equip_codes.get_mut(&request.shareid))
            .filter(|code| code.shipgroup == request.shipgroup)
        else {
            return Err(RESULT_NOT_FOUND);
        };
        if code.last_liked_day == Some(day) {
            return Err(RESULT_ALREADY_TODAY);
        }
        code.like = code.like.saturating_add(1);
        code.last_liked_day = Some(day);
        Ok(())
    })? {
        Ok(()) => 0,
        Err(crate::player::store::StoreError::Rejected(code)) => code,
        Err(crate::player::store::StoreError::Persist(_)) => RESULT_INVALID,
    };
    Some(proto::Sc17606 { result })
}

fn owns_group(
    snapshot: &crate::login::snapshot::Snapshot,
    grant: Option<&crate::ship::grant::GrantPlan>,
    state: &crate::player::state::PlayerState,
    gamedata: Option<&GameData>,
    group_id: u32,
    commander_id: u32,
) -> Option<bool> {
    let gamedata = gamedata?;
    if group_id == 0 {
        return Some(false);
    }
    let document = state.read(Some(commander_id), |doc| doc.clone())?;
    let roster = Roster::new(snapshot, grant, &document);
    Some(roster.owned_ids().iter().any(|ship_id| {
        roster.ship(*ship_id).is_some_and(|ship| {
            gamedata
                .ship_template(ship.template_id)
                .is_some_and(|template| template.group_type == group_id)
        })
    }))
}

pub fn valid_equip_code(code: &str, group_id: u32) -> bool {
    let parts: Vec<_> = code.split('&').collect();
    parts.len() == 4
        && !parts[0].is_empty()
        && parts[0].len() <= MAX_SHARE_CODE_LENGTH
        && u32::from_str_radix(parts[1], 32).ok() == Some(group_id)
        && parts[2]
            .parse::<u32>()
            .is_ok_and(|tag| (1..=EQUIP_CODE_TAG_COUNT).contains(&tag))
        && parts[3]
            .parse::<u32>()
            .is_ok_and(|tag| (1..=EQUIP_CODE_TAG_COUNT).contains(&tag))
        && parts[2] != parts[3]
}

fn server_day(unix_seconds: u32) -> u32 {
    unix_seconds.saturating_add(SERVER_TIME_OFFSET_SECONDS) / SECONDS_PER_DAY
}

pub fn apply_medals(doc: &mut PlayerDocument, medals: &[u32]) {
    doc.ship_social
        .get_or_insert_with(ShipSocialState::default)
        .display_medals = medals.to_vec();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equipment_code_matches_client_format_and_group_id() {
        assert!(valid_equip_code("abc&2r&1&9", 91));
        assert!(!valid_equip_code("abc&2r&1&1", 91));
        assert!(!valid_equip_code("abc&2r&0&1", 91));
        assert!(!valid_equip_code("abc&2s&1&2", 91));
    }

    #[test]
    fn server_day_uses_client_timezone_boundary() {
        assert_ne!(server_day(53_999), server_day(54_000));
        assert_eq!(server_day(54_000), server_day(54_001));
    }

    #[test]
    fn equip_code_report_accepts_only_the_two_client_reasons() {
        assert!(valid_report_type(1));
        assert!(valid_report_type(2));
        assert!(!valid_report_type(0));
        assert!(!valid_report_type(3));
    }

    #[test]
    fn saved_state_rejects_duplicate_or_oversized_medal_lists() {
        let state = ShipSocialState {
            display_medals: vec![1, 1],
            ..Default::default()
        };
        assert!(!state.valid());
        let state = ShipSocialState {
            display_medals: vec![1, 2, 3, 4, 5, 6],
            ..Default::default()
        };
        assert!(!state.valid());
    }
}
