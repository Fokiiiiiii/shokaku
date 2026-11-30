use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::*,
    wire::{WireField, WireMessage, WireValue},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const REPORT_REASON_LIMIT: usize = 200;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct P17SocialState {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reports: Vec<ShipDiscussionReport>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub trophy_claims: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub trophy_progress: BTreeMap<u32, u32>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShipDiscussionReport {
    pub ship_group_id: u32,
    pub discuss_id: u32,
    pub reason: String,
    pub reported_at: u32,
}

impl P17SocialState {
    pub fn valid(&self) -> bool {
        self.reports.len() <= 10_000
            && self.reports.iter().all(|report| {
                report.ship_group_id > 0
                    && report.discuss_id > 0
                    && !report.reason.trim().is_empty()
                    && report.reason.chars().count() <= REPORT_REASON_LIMIT
            })
            && self.trophy_claims.len() <= 10_000
            && self
                .trophy_claims
                .iter()
                .all(|(id, timestamp)| *id > 0 && *timestamp > 0)
            && self.trophy_progress.len() <= 10_000
            && self.trophy_progress.keys().all(|id| *id > 0)
    }
}

fn record_report(
    state: &mut P17SocialState,
    request: Cs17109,
    known_discussion: bool,
    timestamp: u32,
) -> Result<(), u32> {
    if request.ship_group_id == 0
        || request.discuss_id == 0
        || request.reason.trim().is_empty()
        || request.reason.chars().count() > REPORT_REASON_LIMIT
    {
        return Err(1);
    }
    if !known_discussion {
        return Err(20);
    }
    if state.reports.iter().any(|report| {
        report.ship_group_id == request.ship_group_id && report.discuss_id == request.discuss_id
    }) {
        return Err(1);
    }
    state.reports.push(ShipDiscussionReport {
        ship_group_id: request.ship_group_id,
        discuss_id: request.discuss_id,
        reason: request.reason,
        reported_at: timestamp,
    });
    Ok(())
}

fn record_trophy_claim(state: &mut P17SocialState, id: u32, timestamp: u32) -> Result<(), u32> {
    if id == 0 || state.trophy_claims.contains_key(&id) {
        return Err(1);
    }
    state.trophy_claims.insert(id, timestamp.max(1));
    Ok(())
}

pub struct ReportShipDiscussion;
impl Packet for ReportShipDiscussion {
    const REQUEST: u16 = 17109;
    const RESPONSE: u16 = 17110;
    type Request = Cs17109;
    type Response = Sc17110;
}

pub struct VoteInfo;
impl Packet for VoteInfo {
    const REQUEST: u16 = 17201;
    const RESPONSE: u16 = 17202;
    type Request = Cs17201;
    type Response = Sc17202;
}

pub struct VoteRank;
impl Packet for VoteRank {
    const REQUEST: u16 = 17203;
    const RESPONSE: u16 = 17204;
    type Request = Cs17203;
    type Response = Sc17204;
}

pub struct ClaimTrophy;
impl Packet for ClaimTrophy {
    const REQUEST: u16 = 17301;
    const RESPONSE: u16 = 17302;
    type Request = Cs17301;
    type Response = Sc17302;
}

pub fn report_ship_discussion(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs17109,
) -> Option<Sc17110> {
    let timestamp = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let known = document
            .ship_discussions
            .get(&request.ship_group_id)
            .is_some_and(|items| items.iter().any(|item| item.id == request.discuss_id))
            || document.ship_collection.as_ref().is_some_and(|collection| {
                collection.discussions.iter().any(|discussion| {
                    discussion.id == request.discuss_id
                        && discussion.ship_group_id == request.ship_group_id
                })
            });
        let state = document
            .p17_social
            .get_or_insert_with(P17SocialState::default);
        record_report(state, request, known, timestamp)
    })?;
    let result = result.map_err(|error| match error {
        crate::player::store::StoreError::Rejected(code) => code,
        crate::player::store::StoreError::Persist(_) => 1,
    });
    Some(Sc17110 {
        result: result.map_or_else(|code| code, |_| 0),
    })
}

pub fn vote_info(_: &Ctx<'_>, _: Commander, _: Cs17201) -> Option<Sc17202> {
    Some(Sc17202 {
        daily_vote: 0,
        love_vote: 0,
        daily_ship_list: Vec::new(),
    })
}

pub fn vote_rank(_: &Ctx<'_>, _: Commander, _: Cs17203) -> Option<Sc17204> {
    Some(Sc17204 { list: Vec::new() })
}

pub fn claim_trophy(ctx: &Ctx<'_>, commander: Commander, request: Cs17301) -> Option<Sc17302> {
    let failed = Sc17302 {
        result: 1,
        timestamp: None,
        next: Vec::new(),
    };
    let result = (|| {
        let data = ctx.gamedata?;
        let medal = data.medal_template(request.id)?;
        let target = medal.get("target_num")?.as_u64()?;
        let payload = ctx.snapshot?.payload(17001)?;
        let timestamp = ctx.clock.unix_seconds().max(1);
        ctx.player_state?
            .write(Some(commander.0), |document| {
                let legacy_claims = document
                    .social_extra_packets
                    .as_ref()
                    .map(|state| &state.trophy_claims);
                let state = document
                    .p17_social
                    .get_or_insert_with(P17SocialState::default);
                let payload = project(payload, state).ok_or(())?;
                let collection = Sc17001::decode(payload.as_slice()).map_err(|_| ())?;
                let entry = |id| collection.progress_list.iter().find(|entry| entry.id == id);
                let claimed_at = |id| {
                    legacy_claims
                        .and_then(|claims| claims.get(&id).copied())
                        .unwrap_or_else(|| entry(id).map_or(0, |info| info.timestamp))
                };
                let current = entry(request.id).ok_or(())?;
                let progress = if medal["target_type"].as_u64() == Some(160) {
                    medal_subs(medal).filter(|&id| claimed_at(id) != 0).count() as u64
                } else {
                    u64::from(current.progress)
                };
                if claimed_at(request.id) != 0 || progress < target {
                    return Err(());
                }
                let mut next = Vec::new();
                if let Some(id) = medal["next"].as_u64().and_then(|id| u32::try_from(id).ok())
                    && let Some(next_medal) = data.medal_template(id)
                {
                    for next_id in std::iter::once(id).chain(medal_subs(next_medal)) {
                        let inherited =
                            if medal["count_inherit"].as_u64() == Some(u64::from(next_id)) {
                                current.progress
                            } else {
                                0
                            };
                        let progress =
                            inherited.max(entry(next_id).map_or(0, |info| info.progress));
                        state.trophy_progress.insert(next_id, progress);
                        next.push(AchievementInfo {
                            id: next_id,
                            progress,
                            timestamp: claimed_at(next_id),
                        });
                    }
                }
                record_trophy_claim(state, request.id, timestamp).map_err(|_| ())?;
                Ok(Sc17302 {
                    result: 0,
                    timestamp: Some(timestamp),
                    next,
                })
            })?
            .ok()
    })();
    Some(result.unwrap_or(failed))
}

fn medal_subs(medal: &serde_json::Value) -> impl Iterator<Item = u32> + '_ {
    medal["target_id"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(move |_| medal["target_type"].as_u64() == Some(160))
        .filter_map(|value| u32::try_from(value.as_u64()?).ok())
}

pub(crate) fn project_progress(payload: &[u8], state: &P17SocialState) -> Option<Vec<u8>> {
    if state.trophy_progress.is_empty() {
        return Some(payload.to_vec());
    }
    let mut collection = WireMessage::parse(payload)?;
    let mut progress = state.trophy_progress.clone();
    for field in collection.fields.iter_mut().filter(|field| field.tag == 2) {
        if let WireValue::LengthDelimited(bytes) = &mut field.value {
            let mut entry = WireMessage::parse(bytes)?;
            if let Some(id) = entry.last_varint(1).and_then(|id| u32::try_from(id).ok())
                && let Some(value) = progress.remove(&id)
                && u64::from(value) > entry.last_varint(2).unwrap_or_default()
            {
                entry.set_varint(2, u64::from(value));
                *bytes = entry.encode();
            }
        }
    }
    collection
        .fields
        .extend(progress.into_iter().map(|(id, progress)| {
            WireField {
                tag: 2,
                value: WireValue::LengthDelimited(
                    AchievementInfo {
                        id,
                        progress,
                        timestamp: 0,
                    }
                    .encode_to_vec(),
                ),
            }
        }));
    Some(collection.encode())
}

pub fn project(payload: &[u8], state: &P17SocialState) -> Option<Vec<u8>> {
    let mut collection = Sc17001::decode(project_progress(payload, state)?.as_slice()).ok()?;
    for (&id, &timestamp) in &state.trophy_claims {
        if let Some(info) = collection
            .progress_list
            .iter_mut()
            .find(|info| info.id == id)
        {
            info.timestamp = timestamp;
        } else {
            collection.progress_list.push(AchievementInfo {
                id,
                progress: 0,
                timestamp,
            });
        }
    }
    Some(collection.encode_to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_comments_from_the_dockyard() {
        let path =
            std::env::temp_dir().join(format!("shokaku-ship-report-{}.json", std::process::id()));
        std::fs::write(&path, r#"{"region":"JP","account_id":1,"commander_id":1,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
        let player = crate::player::state::PlayerState::load(
            &path,
            crate::login::Region::Jp,
            crate::player::commander_lookup::AuthenticatedProfile {
                account_id: 1,
                commander_id: 1,
                level: 100,
            },
            &Default::default(),
        )
        .unwrap();
        assert!(
            player
                .write(Some(1), |doc| {
                    doc.ship_discussions.insert(
                        20707,
                        vec![crate::ship::collection::Discussion {
                            id: 1,
                            context: "A comment".into(),
                            posted_at: 101,
                            good_count: 0,
                            reviewed: false,
                            bad_count: 0,
                        }],
                    );
                    Ok::<_, ()>(())
                })
                .is_some_and(|result| result.is_ok())
        );
        let ctx = Ctx {
            player_state: Some(&player),
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &crate::network::router::FixedClock(123),
        };
        for (group, expected) in [(20708, 20), (20707, 0), (20707, 1)] {
            let reply = report_ship_discussion(
                &ctx,
                Commander(1),
                Cs17109 {
                    ship_group_id: group,
                    discuss_id: 1,
                    reason: "spam".into(),
                },
            )
            .unwrap();
            assert_eq!(reply.result, expected);
        }
        player
            .read(Some(1), |doc| {
                let reports = &doc.p17_social.as_ref().unwrap().reports;
                assert_eq!(reports.len(), 1);
                assert_eq!(reports[0].ship_group_id, 20707);
            })
            .unwrap();
        drop(player);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(format!("{}.lock", path.display()));
    }

    #[test]
    fn persisted_social_state_checks_report_and_claim_records() {
        let mut state = P17SocialState::default();
        assert!(state.valid());
        assert_eq!(
            record_report(
                &mut state,
                Cs17109 {
                    ship_group_id: 100,
                    discuss_id: 7,
                    reason: "spam".to_string(),
                },
                true,
                123,
            ),
            Ok(())
        );
        assert_eq!(record_trophy_claim(&mut state, 1001, 123), Ok(()));
        assert!(state.valid());
        assert_eq!(record_trophy_claim(&mut state, 1001, 123), Err(1));
        state.trophy_claims.insert(0, 123);
        assert!(!state.valid());
    }

    #[test]
    fn vote_reply_shapes_are_safe_empty_states() {
        assert_eq!(
            vote_info(
                &Ctx {
                    player_state: None,
                    grant: None,
                    snapshot: None,
                    gamedata: None,
                    clock: &crate::network::router::FixedClock(1),
                },
                Commander(1),
                Cs17201 { r#type: 40 },
            )
            .unwrap(),
            Sc17202 {
                daily_vote: 0,
                love_vote: 0,
                daily_ship_list: Vec::new(),
            }
        );
        assert!(
            vote_rank(
                &Ctx {
                    player_state: None,
                    grant: None,
                    snapshot: None,
                    gamedata: None,
                    clock: &crate::network::router::FixedClock(1),
                },
                Commander(1),
                Cs17203 { r#type: 999 },
            )
            .unwrap()
            .list
            .is_empty()
        );
    }

    #[test]
    fn claimed_trophies_are_restored_in_collection_projection() {
        let state = P17SocialState {
            trophy_claims: BTreeMap::from([(1001, 123)]),
            ..P17SocialState::default()
        };
        let payload = Sc17001 {
            daily_discuss: 0,
            ..Sc17001::default()
        }
        .encode_to_vec();
        let projected = Sc17001::decode(project(&payload, &state).unwrap().as_slice()).unwrap();
        assert_eq!(
            projected.progress_list,
            vec![AchievementInfo {
                id: 1001,
                progress: 0,
                timestamp: 123,
            }]
        );
    }
}
