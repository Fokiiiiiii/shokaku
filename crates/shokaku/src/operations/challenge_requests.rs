use crate::{
    network::router::{Commander, Ctx},
    packet::{Packet, Required},
    player::store::StoreError,
    proto::{
        ChildAttr, ChildFavor, ChildInfo, ChildTime, Cs24011, Cs24020, Cs24022, Cs27000, Kvdata,
        Sc24012, Sc24021, Sc24023, Sc27001,
    },
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const INVALID: u32 = 1;
const CHILD_ID: u32 = 1;
const CHILD_START_TIME: ChildTime = ChildTime {
    month: 2,
    week: 4,
    day: 7,
};
const CHILD_ATTRIBUTES: &[u32] = &[
    101, 102, 103, 104, 201, 202, 203, 301, 302, 303, 304, 305, 306,
];

pub struct ChallengeReset;
impl Packet for ChallengeReset {
    const REQUEST: u16 = 24011;
    const RESPONSE: u16 = 24012;
    type Request = Cs24011;
    type Response = Sc24012;
}

pub struct LimitChallengeInfo;
impl Packet for LimitChallengeInfo {
    const REQUEST: u16 = 24020;
    const RESPONSE: u16 = 24021;
    type Request = Cs24020;
    type Response = Sc24021;
}

pub struct LimitChallengeAward;
impl Packet for LimitChallengeAward {
    const REQUEST: u16 = 24022;
    const RESPONSE: u16 = 24023;
    type Request = Cs24022;
    type Response = Sc24023;
}

pub struct EducateRequest;
impl Packet for EducateRequest {
    const REQUEST: u16 = 27000;
    const RESPONSE: u16 = 27001;
    type Request = Cs27000;
    type Response = Sc27001;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LimitChallengeState {
    pub month: u32,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub times: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub awarded: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub passed: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_battle: Option<(u32, u32)>,
}

impl LimitChallengeState {
    fn record(&mut self, month: u32, id: u32, time: u32) {
        if self.month != month {
            self.month = month;
            self.passed.clear();
        }
        self.passed.insert(id);
        self.times
            .entry(id)
            .and_modify(|old| *old = (*old).min(time))
            .or_insert(time);
    }

    pub fn valid(&self) -> bool {
        self.month <= 30_000
            && self.times.len() <= 36
            && self.awarded.len() <= 36
            && self.passed.len() <= 36
            && self.times.keys().all(|id| (10_001..=10_036).contains(id))
            && self.awarded.iter().all(|id| (10_001..=10_036).contains(id))
            && self.passed.iter().all(|id| (10_001..=10_036).contains(id))
    }
}

pub fn valid_educate_state(data: &[u8]) -> bool {
    if data.len() > 256 * 1024 {
        return false;
    }
    let Some(wire) = crate::wire::WireMessage::parse(data) else {
        return false;
    };
    wire.length_delimited(2)
        .is_some_and(|time| crate::wire::has_fields(time, ChildTime::REQUIRED))
        && wire
            .length_delimited(7)
            .is_some_and(|favor| crate::wire::has_fields(favor, ChildFavor::REQUIRED))
        && crate::wire::has_fields(data, ChildInfo::REQUIRED)
        && wire.repeated(6).all(|attr| {
            attr.as_bytes()
                .is_some_and(|value| crate::wire::has_fields(value, ChildAttr::REQUIRED))
        })
}

pub fn reset_challenge(ctx: &Ctx<'_>, commander: Commander, request: Cs24011) -> Option<Sc24012> {
    if request.activity_id == 0 || request.mode > 1 {
        return Some(Sc24012 { result: INVALID });
    }
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        if let Some(state) = &mut document.challenge2 {
            state
                .runs
                .retain(|run| run.activity_id != request.activity_id || run.mode != request.mode);
        }
        Ok(())
    })?;
    Some(Sc24012 {
        result: match result {
            Ok(()) => 0,
            Err(StoreError::Rejected(code)) => code,
            Err(StoreError::Persist(_)) => INVALID,
        },
    })
}

pub fn limit_challenge_info(
    ctx: &Ctx<'_>,
    commander: Commander,
    _request: Cs24020,
) -> Option<Sc24021> {
    let now = ctx.clock.unix_seconds();
    let state = ctx.player_state?.write(Some(commander.0), |document| {
        let month = crate::minigame::game_room_settlement::month(now, &document.region);
        let state = document
            .limit_challenge
            .get_or_insert_with(LimitChallengeState::default);
        if state.month != month {
            state.month = month;
            state.passed.clear();
            state.active_battle = None;
        }
        Ok::<_, ()>(state.clone())
    })?;
    let state = match state {
        Ok(state) => state,
        Err(StoreError::Rejected(_)) | Err(StoreError::Persist(_)) => {
            return Some(Sc24021 {
                result: INVALID,
                times: Vec::new(),
                awards: Vec::new(),
                pass_ids: Vec::new(),
            });
        }
    };
    Some(Sc24021 {
        result: 0,
        times: state
            .times
            .iter()
            .map(|(key, value)| Kvdata {
                key: *key,
                value: *value,
            })
            .collect(),
        awards: state
            .awarded
            .iter()
            .map(|key| Kvdata {
                key: *key,
                value: 1,
            })
            .collect(),
        pass_ids: state.passed.into_iter().collect(),
    })
}

pub fn limit_challenge_award(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs24022,
) -> Option<Sc24023> {
    if request.challengeids.is_empty() {
        return Some(Sc24023 {
            result: 0,
            drop_list: Vec::new(),
        });
    }
    let data = ctx.gamedata?;
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let month = crate::minigame::game_room_settlement::month(
            ctx.clock.unix_seconds(),
            &document.region,
        );
        let state = document
            .limit_challenge
            .as_mut()
            .filter(|state| state.month == month)
            .ok_or(())?;
        let mut seen = BTreeSet::new();
        let mut drops = Vec::new();
        for id in &request.challengeids {
            if !seen.insert(*id) || !state.passed.contains(id) || state.awarded.contains(id) {
                return Err(());
            }
            let row = data
                .world_config("expedition_constellation_challenge_template", *id)
                .ok_or(())?;
            for entry in row["award_display"].as_array().ok_or(())? {
                let kind = entry[0].as_u64().ok_or(())? as u32;
                let id = entry[1].as_u64().ok_or(())? as u32;
                let number = entry[2].as_u64().ok_or(())? as u32;
                let attire = document.attire.get_or_insert_with(Default::default);
                match kind {
                    14 => {
                        attire.earned_icon_frames.insert(id);
                    }
                    15 => {
                        attire.earned_chat_frames.insert(id);
                    }
                    _ => return Err(()),
                }
                drops.push(crate::proto::Dropinfo {
                    r#type: kind,
                    id,
                    number,
                });
            }
        }
        state.awarded.extend(seen);
        Ok(drops)
    })?;
    Some(match result {
        Ok(drop_list) => Sc24023 {
            result: 0,
            drop_list,
        },
        Err(_) => Sc24023 {
            result: INVALID,
            drop_list: Vec::new(),
        },
    })
}

pub(crate) const SYSTEM_LIMIT_CHALLENGE: u32 = 14;

fn limit_stage(data: &crate::player::gamedata::GameData, month: u32, dungeon: u32) -> Option<u32> {
    data.world_config("constellation_challenge_month", month % 12 + 1)?["stage"]
        .as_array()?
        .iter()
        .filter_map(|id| u32::try_from(id.as_u64()?).ok())
        .find(|&id| {
            data.world_config("expedition_constellation_challenge_template", id)
                .is_some_and(|row| row["dungeon_id"].as_u64() == Some(u64::from(dungeon)))
        })
}

pub(crate) fn limit_challenge_begin(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: crate::proto::Cs40001,
) -> Option<crate::proto::Sc40002> {
    use super::challenge2_packets::{battle_response, new_battle_key};
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let snapshot = ctx.snapshot.ok_or(())?;
        let data = ctx.gamedata.ok_or(())?;
        let month =
            crate::minigame::game_room_settlement::month(ctx.clock.unix_seconds(), &doc.region);
        limit_stage(data, month, request.data).ok_or(())?;
        let snapshot_groups = snapshot.fleet_groups();
        let groups = doc
            .fleet_groups
            .as_ref()
            .or(snapshot_groups.as_ref())
            .ok_or(())?;
        let fleet = crate::fleet::formation::ships_in_group(groups, 102)
            .ok_or(())?
            .into_iter()
            .filter(|&id| id != 0)
            .collect::<BTreeSet<_>>();
        let supplied = request
            .ship_id_list
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        if fleet.is_empty()
            || fleet != supplied
            || supplied.len() != request.ship_id_list.len()
            || !fleet.is_subset(roster.owned_ids())
        {
            return Err(());
        }
        let state = doc.limit_challenge.get_or_insert_with(Default::default);
        if state.month != month {
            state.month = month;
            state.passed.clear();
            state.active_battle = None;
        }
        let key = match state.active_battle {
            Some((dungeon, key)) if dungeon == request.data => key,
            _ => new_battle_key().ok_or(())?,
        };
        state.active_battle = Some((request.data, key));
        Ok::<_, ()>(key)
    })?;
    Some(battle_response(result.ok()))
}

pub(crate) fn limit_challenge_finish(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: crate::proto::Cs40003,
) -> Option<crate::proto::Sc40004> {
    let data = ctx.gamedata?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let month =
            crate::minigame::game_room_settlement::month(ctx.clock.unix_seconds(), &doc.region);
        let id = limit_stage(data, month, request.data).ok_or(())?;
        let state = doc
            .limit_challenge
            .as_mut()
            .filter(|state| {
                state.month == month
                    && state
                        .active_battle
                        .is_some_and(|(dungeon, _)| dungeon == request.data)
            })
            .ok_or(())?;
        state.active_battle = None;
        if request.score.unwrap_or_default() > 1 {
            state.record(month, id, request.total_time);
        }
        Ok::<_, ()>(())
    })?;
    Some(crate::proto::Sc40004 {
        result: u32::from(result.is_err()),
        ..Default::default()
    })
}

pub fn educate_request(ctx: &Ctx<'_>, commander: Commander, _request: Cs27000) -> Option<Sc27001> {
    let info = ctx.player_state?.write(Some(commander.0), |document| {
        let info = document
            .educate
            .get_or_insert_with(|| initial_child().encode_to_vec());
        let mut child = ChildInfo::decode(info.as_slice()).map_err(|_| INVALID)?;
        let invalid_time = !(2..=14).contains(&child.cur_time.month)
            || !(1..=4).contains(&child.cur_time.week)
            || !(1..=7).contains(&child.cur_time.day);
        let invalid_target = child.target != 0
            && !matches!(child.target, 1..=4 | 11..=14 | 21..=24 | 31..=36 | 41..=46 | 51..=56);
        if invalid_target {
            child.target = 0;
            child.had_target_stage_award = 0;
        }
        if invalid_time {
            child.cur_time = if child.is_ending != 0 {
                ChildTime {
                    month: 14,
                    week: 4,
                    day: 7,
                }
            } else {
                CHILD_START_TIME
            };
        }
        child.site_number = child.site_number.min(4);
        crate::educate::preserve_legacy_endings(document, std::mem::take(&mut child.realized_wish));
        document.educate = Some(child.encode_to_vec());
        child.shop = crate::educate::child_shop::shop_stock_for_login(&child);
        Ok(child)
    })?;
    Some(match info {
        Ok(child) => Sc27001 { result: 0, child },
        Err(StoreError::Rejected(code)) => Sc27001 {
            result: code,
            child: initial_child(),
        },
        Err(StoreError::Persist(_)) => Sc27001 {
            result: INVALID,
            child: initial_child(),
        },
    })
}

pub(crate) fn initial_child() -> ChildInfo {
    ChildInfo {
        tid: CHILD_ID,
        cur_time: CHILD_START_TIME,
        mood: 50,
        money: 20,
        site_number: 0,
        attrs: CHILD_ATTRIBUTES
            .iter()
            .map(|id| ChildAttr { id: *id, val: 0 })
            .collect(),
        favor: ChildFavor { lv: 1, exp: 30 },
        items: Vec::new(),
        plan_history: Vec::new(),
        memorys: Vec::new(),
        plans: Vec::new(),
        polaroids: Vec::new(),
        target: 0,
        tasks: Vec::new(),
        realized_wish: Vec::new(),
        buffs: Vec::new(),
        user_name: String::new(),
        spec_events: Vec::new(),
        can_trigger_home_event: 1,
        home_events: Vec::new(),
        discount_event_id: Vec::new(),
        shop: Vec::new(),
        option_records: Vec::new(),
        favor_award_history: Vec::new(),
        is_ending: 0,
        new_game_plus_count: 1,
        had_target_stage_award: 0,
        had_adjustment: 0,
        is_special_secretary_valid: 0,
        ending_buy_count: 0,
        memory_buy_count: 0,
        polaroid_buy_count: 0,
    }
}

#[cfg(test)]
mod live_tests {
    use super::*;

    #[test]
    fn initial_educate_response_has_client_safe_target() {
        let response = Sc27001 {
            result: 0,
            child: initial_child(),
        };
        let wire = crate::wire::WireMessage::parse(&response.encode_to_vec()).unwrap();
        assert_eq!(wire.last_varint(1), Some(0));
        let child = wire.length_delimited(2).unwrap();
        assert!(valid_educate_state(child));
        let child = ChildInfo::decode(child).unwrap();
        assert_eq!(child.target, 0);
        assert!(child.tasks.is_empty());
        assert!(child.realized_wish.is_empty());
    }
}
