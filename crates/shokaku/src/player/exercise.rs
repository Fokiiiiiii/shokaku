use prost::Message;
use std::collections::BTreeSet;

pub const REQUEST_PACKET_ID: u16 = 18001;
pub const RESPONSE_PACKET_ID: u16 = 18002;
pub const MAX_REPLACE_RIVAL_COUNT: u32 = 5;
const ACTIVITY_ID: u32 = 7;
const ACTIVITY_TYPE: u64 = 7;
const SEASON_SECONDS: u32 = 14 * 86_400;

pub(crate) fn project_activity(
    payload: &[u8],
    now: u32,
    region: crate::login::Region,
    data: &crate::player::gamedata::GameData,
) -> Option<Vec<u8>> {
    if data
        .activity_template(ACTIVITY_ID)
        .and_then(|row| row["type"].as_u64())
        != Some(ACTIVITY_TYPE)
    {
        return Some(payload.to_vec());
    }
    let reference = crate::login::monday_reference(region);
    let start = reference + now.saturating_sub(reference) / SEASON_SECONDS * SEASON_SECONDS;
    let mut activities = crate::proto::Sc11200::decode(payload).ok()?;
    let activity = match activities
        .activity_list
        .iter_mut()
        .find(|row| row.id == ACTIVITY_ID)
    {
        Some(activity) => activity,
        None => {
            activities.activity_list.push(crate::proto::Activityinfo {
                id: ACTIVITY_ID,
                ..Default::default()
            });
            activities.activity_list.last_mut()?
        }
    };
    activity.data1 = Some(start);
    activity.stop_time = start + SEASON_SECONDS - 1;
    Some(activities.encode_to_vec())
}

#[derive(Clone, PartialEq, Message)]
struct Request {
    #[prost(uint32, optional, tag = "1")]
    kind: Option<u32>,
}

const UPDATE_REQUEST_PACKET_ID: u16 = 18_008;
const UPDATE_RESPONSE_PACKET_ID: u16 = 18_009;
const REPLACE_RIVALS_REQUEST_PACKET_ID: u16 = 18_003;
const REPLACE_RIVALS_RESPONSE_PACKET_ID: u16 = 18_004;
const EXERCISE_REFRESH_PACKET_ID: u16 = 18_005;

#[derive(Clone, PartialEq, Message, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct ExerciseData {
    #[prost(uint32, required, tag = "1")]
    pub score: u32,
    #[prost(uint32, required, tag = "2")]
    pub rank: u32,
    #[prost(uint32, required, tag = "3")]
    pub fight_count: u32,
    #[prost(uint32, required, tag = "4")]
    pub fight_count_reset_time: u32,
    #[prost(uint32, required, tag = "5")]
    pub flash_target_count: u32,
    #[prost(uint32, repeated, packed = "false", tag = "6")]
    pub vanguard_ship_id_list: Vec<u32>,
    #[prost(uint32, repeated, packed = "false", tag = "7")]
    pub main_ship_id_list: Vec<u32>,
    #[prost(bytes = "vec", repeated, tag = "8")]
    pub target_list: Vec<Vec<u8>>,
}

#[derive(Clone, PartialEq, Message, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct RivalData {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub level: u32,
    #[prost(string, required, tag = "3")]
    pub name: String,
    #[prost(uint32, required, tag = "4")]
    pub score: u32,
    #[prost(uint32, required, tag = "5")]
    pub rank: u32,
}

#[derive(Clone, PartialEq, Message)]
struct ReplaceRivalsResponse {
    #[prost(uint32, required, tag = "1")]
    result: u32,
    #[prost(bytes = "vec", repeated, tag = "2")]
    target_list: Vec<Vec<u8>>,
}

#[derive(Clone, PartialEq, Message)]
struct ExerciseRefreshResponse {
    #[prost(uint32, required, tag = "1")]
    score: u32,
    #[prost(uint32, required, tag = "2")]
    rank: u32,
    #[prost(bytes = "vec", repeated, tag = "3")]
    target_list: Vec<Vec<u8>>,
}

#[derive(Clone, PartialEq, Message)]
pub struct UpdateRequest {
    #[prost(uint32, repeated, tag = "1")]
    pub vanguard_ship_id_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "2")]
    pub main_ship_id_list: Vec<u32>,
}

#[derive(Clone, PartialEq, Message)]
struct UpdateResponse {
    #[prost(uint32, required, tag = "1")]
    result: u32,
}

fn make_frame(
    packet_id: u16,
    packet_index: u16,
    payload: Vec<u8>,
) -> Option<crate::protocol::Frame> {
    crate::protocol::encode_frame(packet_id, packet_index, &payload)?;
    Some(crate::protocol::Frame {
        marker: 0,
        packet_id,
        packet_index,
        payload,
    })
}

pub fn handle(
    frame: &crate::protocol::Frame,
    data: Option<&ExerciseData>,
) -> Option<crate::protocol::Frame> {
    if frame.marker != 0 || frame.packet_id != REQUEST_PACKET_ID {
        return None;
    }
    if Request::decode(frame.payload.as_slice()).ok()?.kind != Some(0) {
        return None;
    }
    let mut response = data?.clone();
    response.flash_target_count =
        MAX_REPLACE_RIVAL_COUNT.saturating_sub(response.flash_target_count);
    make_frame(
        RESPONSE_PACKET_ID,
        frame.packet_index,
        response.encode_to_vec(),
    )
}

pub fn update(
    frame: &crate::protocol::Frame,
    owned_ship_ids: &BTreeSet<u32>,
    persist: impl FnOnce(&[u32], &[u32]) -> bool,
) -> Option<crate::protocol::Frame> {
    if frame.marker != 0 || frame.packet_id != UPDATE_REQUEST_PACKET_ID {
        return None;
    }
    let request = UpdateRequest::decode(frame.payload.as_slice()).ok()?;
    let valid = (1..=3).contains(&request.vanguard_ship_id_list.len())
        && (1..=3).contains(&request.main_ship_id_list.len())
        && request
            .vanguard_ship_id_list
            .iter()
            .chain(&request.main_ship_id_list)
            .all(|id| owned_ship_ids.contains(id));
    let result = if valid && persist(&request.vanguard_ship_id_list, &request.main_ship_id_list) {
        0
    } else {
        1
    };
    make_frame(
        UPDATE_RESPONSE_PACKET_ID,
        frame.packet_index,
        UpdateResponse { result }.encode_to_vec(),
    )
}

pub fn replace_rivals(
    request_frame: &crate::protocol::Frame,
    exercise: &ExerciseData,
    candidates: &[RivalData],
    persist: impl FnOnce(&[RivalData]) -> bool,
) -> Option<Vec<crate::protocol::Frame>> {
    if request_frame.marker != 0 || request_frame.packet_id != REPLACE_RIVALS_REQUEST_PACKET_ID {
        return None;
    }
    let request = Request::decode(request_frame.payload.as_slice()).ok()?;
    if request.kind != Some(0) {
        return None;
    }

    if exercise.flash_target_count == 0 {
        return Some(vec![make_frame(
            REPLACE_RIVALS_RESPONSE_PACKET_ID,
            request_frame.packet_index,
            ReplaceRivalsResponse {
                result: 2,
                target_list: Vec::new(),
            }
            .encode_to_vec(),
        )?]);
    }

    let current_ids: BTreeSet<u32> = exercise
        .target_list
        .iter()
        .filter_map(|bytes| RivalData::decode(bytes.as_slice()).ok())
        .map(|rival| rival.id)
        .collect();
    let mut selected: Vec<RivalData> = candidates
        .iter()
        .filter(|rival| !current_ids.contains(&rival.id))
        .cloned()
        .collect();
    selected.sort_by_key(|rival| (rival.score.abs_diff(exercise.score), rival.id));
    selected.truncate(4);
    if selected.is_empty() {
        return Some(vec![make_frame(
            REPLACE_RIVALS_RESPONSE_PACKET_ID,
            request_frame.packet_index,
            ReplaceRivalsResponse {
                result: 1,
                target_list: Vec::new(),
            }
            .encode_to_vec(),
        )?]);
    }

    let target_list: Vec<Vec<u8>> = selected.iter().map(|rival| rival.encode_to_vec()).collect();
    let success_frames = (|| {
        let first = make_frame(
            REPLACE_RIVALS_RESPONSE_PACKET_ID,
            request_frame.packet_index,
            ReplaceRivalsResponse {
                result: 0,
                target_list: target_list.clone(),
            }
            .encode_to_vec(),
        )?;
        let second = make_frame(
            EXERCISE_REFRESH_PACKET_ID,
            request_frame.packet_index,
            ExerciseRefreshResponse {
                score: exercise.score,
                rank: exercise.rank,
                target_list,
            }
            .encode_to_vec(),
        )?;
        Some(vec![first, second])
    })();
    let Some(success_frames) = success_frames else {
        return Some(vec![make_frame(
            REPLACE_RIVALS_RESPONSE_PACKET_ID,
            request_frame.packet_index,
            ReplaceRivalsResponse {
                result: 1,
                target_list: Vec::new(),
            }
            .encode_to_vec(),
        )?]);
    };
    if persist(&selected) {
        Some(success_frames)
    } else {
        Some(vec![make_frame(
            REPLACE_RIVALS_RESPONSE_PACKET_ID,
            request_frame.packet_index,
            ReplaceRivalsResponse {
                result: 1,
                target_list: Vec::new(),
            }
            .encode_to_vec(),
        )?])
    }
}

#[derive(Clone, PartialEq, Message)]
struct RivalInfoRequest {
    #[prost(uint32, optional, tag = "1")]
    id: Option<u32>,
}

#[derive(Clone, PartialEq, Message)]
struct RivalInfo {
    #[prost(uint32, required, tag = "1")]
    id: u32,
    #[prost(uint32, required, tag = "2")]
    level: u32,
    #[prost(string, required, tag = "3")]
    name: String,
    #[prost(uint32, required, tag = "4")]
    score: u32,
    #[prost(uint32, required, tag = "5")]
    rank: u32,
}

#[derive(Clone, PartialEq, Message)]
struct RivalInfoResponse {
    #[prost(bytes = "vec", optional, tag = "1")]
    info: Option<Vec<u8>>,
}

#[derive(Clone, PartialEq, Message)]
struct ArenaRank {
    #[prost(uint32, required, tag = "1")]
    id: u32,
    #[prost(uint32, required, tag = "2")]
    level: u32,
    #[prost(string, required, tag = "3")]
    name: String,
    #[prost(uint32, required, tag = "4")]
    score: u32,
}

#[derive(Clone, PartialEq, Message)]
struct ArenaRankResponse {
    #[prost(message, repeated, tag = "1")]
    arena_rank_lsit: Vec<ArenaRank>,
}

fn response_frame(
    frame: &crate::protocol::Frame,
    packet_id: u16,
    payload: Vec<u8>,
) -> Option<crate::protocol::Frame> {
    crate::protocol::encode_frame(packet_id, frame.packet_index, &payload)?;
    Some(crate::protocol::Frame {
        marker: 0,
        packet_id,
        packet_index: frame.packet_index,
        payload,
    })
}

pub fn rival_info(
    frame: &crate::protocol::Frame,
    data: &ExerciseData,
    candidates: &[RivalData],
) -> Option<crate::protocol::Frame> {
    if frame.marker != 0 || frame.packet_id != 18_104 {
        return None;
    }
    let request = RivalInfoRequest::decode(frame.payload.as_slice()).ok()?;
    let id = request.id?;
    let info = data
        .target_list
        .iter()
        .find_map(|bytes| {
            let rival = RivalData::decode(bytes.as_slice()).ok()?;
            (rival.id == id).then(|| bytes.clone())
        })
        .or_else(|| {
            candidates
                .iter()
                .find(|rival| rival.id == id)
                .map(Message::encode_to_vec)
        });
    let info = info.unwrap_or_else(|| {
        RivalInfo {
            id: 0,
            level: 0,
            name: String::new(),
            score: 0,
            rank: 0,
        }
        .encode_to_vec()
    });
    response_frame(
        frame,
        18_105,
        RivalInfoResponse { info: Some(info) }.encode_to_vec(),
    )
}

pub fn power_rank(
    frame: &crate::protocol::Frame,
    candidates: &[RivalData],
) -> Option<crate::protocol::Frame> {
    if frame.marker != 0 || frame.packet_id != 18_006 {
        return None;
    }
    #[derive(Clone, PartialEq, Message)]
    struct Request {
        #[prost(uint32, optional, tag = "1")]
        kind: Option<u32>,
    }
    if Request::decode(frame.payload.as_slice()).ok()?.kind != Some(0) {
        return None;
    }
    let mut ranked: Vec<_> = candidates
        .iter()
        .filter(|r| r.id != 0 && !r.name.is_empty())
        .cloned()
        .collect();
    ranked.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.rank.cmp(&b.rank))
            .then_with(|| a.id.cmp(&b.id))
    });
    let arena_rank_lsit = ranked
        .into_iter()
        .take(20)
        .map(|r| ArenaRank {
            id: r.id,
            level: r.level,
            name: r.name,
            score: r.score,
        })
        .collect();
    response_frame(
        frame,
        18_007,
        ArenaRankResponse { arena_rank_lsit }.encode_to_vec(),
    )
}

#[cfg(test)]
mod added_request_tests {
    use super::*;

    fn frame(packet_id: u16, payload: Vec<u8>) -> crate::protocol::Frame {
        crate::protocol::Frame {
            marker: 0,
            packet_id,
            packet_index: 77,
            payload,
        }
    }

    fn rival(id: u32, score: u32) -> RivalData {
        RivalData {
            id,
            level: 10,
            name: format!("R{id}"),
            score,
            rank: 1,
        }
    }

    fn exercise(target_list: Vec<Vec<u8>>) -> ExerciseData {
        ExerciseData {
            score: 0,
            rank: 0,
            fight_count: 0,
            fight_count_reset_time: 0,
            flash_target_count: 0,
            vanguard_ship_id_list: vec![],
            main_ship_id_list: vec![],
            target_list,
        }
    }

    #[test]
    fn rival_info_returns_exact_stored_target_and_unknown_sentinel() {
        let mut raw = rival(7, 100).encode_to_vec();
        raw.extend_from_slice(&[0x32, 0x01, 0x44]);
        let response = rival_info(
            &frame(18_104, RivalInfoRequest { id: Some(7) }.encode_to_vec()),
            &exercise(vec![raw.clone()]),
            &[],
        )
        .unwrap();
        assert_eq!(response.packet_id, 18_105);
        assert_eq!(response.packet_index, 77);
        let decoded = RivalInfoResponse::decode(response.payload.as_slice()).unwrap();
        assert_eq!(decoded.info.unwrap(), raw);

        let unknown = rival_info(
            &frame(18_104, RivalInfoRequest { id: Some(99) }.encode_to_vec()),
            &exercise(vec![]),
            &[],
        )
        .unwrap();
        let decoded = RivalInfoResponse::decode(unknown.payload.as_slice()).unwrap();
        assert_eq!(
            RivalInfo::decode(decoded.info.unwrap().as_slice())
                .unwrap()
                .id,
            0
        );
    }

    #[test]
    fn power_rank_sorts_stably_caps_twenty_and_rejects_invalid_requests() {
        let mut candidates: Vec<_> = (1..=22).map(|id| rival(id, 100)).collect();
        candidates.reverse();
        let response = power_rank(&frame(18_006, vec![8, 0]), &candidates).unwrap();
        let decoded = ArenaRankResponse::decode(response.payload.as_slice()).unwrap();
        assert_eq!(decoded.arena_rank_lsit.len(), 20);
        assert_eq!(
            decoded
                .arena_rank_lsit
                .iter()
                .map(|r| r.id)
                .collect::<Vec<_>>(),
            (1..=20).collect::<Vec<_>>()
        );
        assert!(power_rank(&frame(18_006, vec![]), &candidates).is_none());
        assert!(power_rank(&frame(18_006, vec![8, 1]), &candidates).is_none());
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::Frame;

    fn rival(id: u32, score: u32) -> RivalData {
        RivalData {
            id,
            level: 120,
            name: format!("Rival {id}"),
            score,
            rank: 1,
        }
    }

    fn request(payload: Vec<u8>) -> Frame {
        Frame {
            marker: 0,
            packet_id: REPLACE_RIVALS_REQUEST_PACKET_ID,
            packet_index: 0x1234,
            payload,
        }
    }

    fn exercise(remaining: u32, targets: Vec<Vec<u8>>) -> ExerciseData {
        ExerciseData {
            score: 1000,
            rank: 2,
            fight_count: 3,
            fight_count_reset_time: 0,
            flash_target_count: remaining,
            vanguard_ship_id_list: Vec::new(),
            main_ship_id_list: Vec::new(),
            target_list: targets,
        }
    }

    #[test]
    fn rival_replacement_returns_two_ordered_frames_with_same_index() {
        let current = rival(1, 1000).encode_to_vec();
        let candidates = vec![
            rival(4, 1050),
            rival(3, 1010),
            rival(2, 1005),
            rival(1, 1001),
            rival(5, 1100),
            rival(6, 900),
        ];
        let mut persisted = Vec::new();
        let frames = replace_rivals(
            &request(Request { kind: Some(0) }.encode_to_vec()),
            &exercise(3, vec![current]),
            &candidates,
            |selected| {
                persisted = selected.to_vec();
                true
            },
        )
        .unwrap();
        assert_eq!(
            frames
                .iter()
                .map(|frame| frame.packet_id)
                .collect::<Vec<_>>(),
            [18_004, 18_005]
        );
        assert_eq!(frames[0].packet_index, 0x1234);
        assert_eq!(frames[1].packet_index, 0x1234);
        let response = ReplaceRivalsResponse::decode(frames[0].payload.as_slice()).unwrap();
        assert_eq!(response.result, 0);
        let ids: Vec<u32> = response
            .target_list
            .iter()
            .map(|bytes| RivalData::decode(bytes.as_slice()).unwrap().id)
            .collect();
        assert_eq!(ids, [2, 3, 4, 5]);
        assert_eq!(
            persisted.iter().map(|rival| rival.id).collect::<Vec<_>>(),
            ids
        );
        let refresh = ExerciseRefreshResponse::decode(frames[1].payload.as_slice()).unwrap();
        assert_eq!(refresh.score, 1000);
        assert_eq!(refresh.rank, 2);
        assert_eq!(refresh.target_list, response.target_list);
    }

    #[test]
    fn rival_replacement_rejects_missing_and_unsupported_types() {
        let empty = request(Vec::new());
        assert!(replace_rivals(&empty, &exercise(3, Vec::new()), &[], |_| true).is_none());
        let unsupported = request(Request { kind: Some(1) }.encode_to_vec());
        assert!(replace_rivals(&unsupported, &exercise(3, Vec::new()), &[], |_| true).is_none());
    }

    #[test]
    fn rival_replacement_reports_exhaustion_without_persisting() {
        let mut called = false;
        let frames = replace_rivals(
            &request(Request { kind: Some(0) }.encode_to_vec()),
            &exercise(0, Vec::new()),
            &[rival(2, 1000)],
            |_| {
                called = true;
                true
            },
        )
        .unwrap();
        let response = ReplaceRivalsResponse::decode(frames[0].payload.as_slice()).unwrap();
        assert_eq!(response.result, 2);
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].packet_id, 18_004);
        assert!(!called);
    }

    #[test]
    fn rival_replacement_reports_missing_candidates_or_persist_failure() {
        let current = rival(2, 1000).encode_to_vec();
        let no_candidates = replace_rivals(
            &request(Request { kind: Some(0) }.encode_to_vec()),
            &exercise(3, vec![current]),
            &[rival(2, 1000)],
            |_| panic!("persistence must not run without candidates"),
        )
        .unwrap();
        assert_eq!(
            ReplaceRivalsResponse::decode(no_candidates[0].payload.as_slice())
                .unwrap()
                .result,
            1
        );
        let failed_persist = replace_rivals(
            &request(Request { kind: Some(0) }.encode_to_vec()),
            &exercise(3, Vec::new()),
            &[rival(3, 1000)],
            |_| false,
        )
        .unwrap();
        assert_eq!(
            ReplaceRivalsResponse::decode(failed_persist[0].payload.as_slice())
                .unwrap()
                .result,
            1
        );
    }
}
