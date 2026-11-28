use super::{operations::number, permanent::PermanentState};
use crate::{
    network::router::{Commander, Ctx},
    player::gamedata::GameData,
    proto,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub fn vote_info(
    _ctx: &Ctx<'_>,
    _commander: Commander,
    _request: proto::Cs17201,
) -> Option<proto::Sc17202> {
    Some(proto::Sc17202 {
        daily_vote: 0,
        love_vote: 0,
        daily_ship_list: Vec::new(),
    })
}

pub fn vote_rank(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs17203,
) -> Option<proto::Sc17204> {
    let data = ctx.gamedata?;
    let build = |state: Option<&PermanentState>| {
        let rankings = rank_candidates(data, state);
        let totals = state.and_then(|state| state.vote_rounds.get(&request.r#type));
        let list = rankings
            .get(&request.r#type)
            .into_iter()
            .flatten()
            .map(|&key| proto::Mulkeyvalue {
                key,
                value1: totals
                    .and_then(|totals| totals.get(&key))
                    .copied()
                    .unwrap_or_default(),
                value2: Some(
                    totals
                        .and_then(|totals| totals.get(&key))
                        .copied()
                        .unwrap_or_default(),
                ),
                value3: Some(0),
            })
            .collect();
        proto::Sc17204 { list }
    };
    match ctx.player_state {
        Some(state) => state.read(Some(commander.0), |doc| {
            build(doc.activity_permanent.as_ref())
        }),
        None => Some(build(None)),
    }
}

pub(super) fn cast(
    data: &GameData,
    template: &Value,
    state: &mut PermanentState,
    info: &mut proto::Activityinfo,
    request: &proto::Cs11202,
) -> Result<(), ()> {
    let round = request.arg1.ok_or(())?;
    let candidate = request.arg2.ok_or(())?;
    let count = request.arg3.filter(|&count| count > 0).ok_or(())?;
    if request.cmd != 1
        || template.get("config_id").and_then(number) != Some(round)
        || !rank_candidates(data, Some(state))
            .get(&round)
            .is_some_and(|ids| ids.contains(&candidate))
    {
        return Err(());
    }
    record_vote(state, info, round, candidate, count)
}

fn record_vote(
    state: &mut PermanentState,
    info: &mut proto::Activityinfo,
    round: u32,
    candidate: u32,
    count: u32,
) -> Result<(), ()> {
    let remaining = info
        .data1
        .unwrap_or_default()
        .checked_sub(count)
        .ok_or(())?;
    let used = info
        .data2
        .unwrap_or_default()
        .checked_add(count)
        .ok_or(())?;
    let votes = state
        .vote_rounds
        .entry(round)
        .or_default()
        .entry(candidate)
        .or_default();
    *votes = votes.checked_add(count).ok_or(())?;
    info.data1 = Some(remaining);
    info.data2 = Some(used);
    Ok(())
}

fn rank_candidates(data: &GameData, state: Option<&PermanentState>) -> BTreeMap<u32, Vec<u32>> {
    let stages: BTreeMap<u32, &Value> = data.world_configs("activity_vote").collect();
    rank_candidate_stages(&stages, state)
}

fn rank_candidate_stages(
    stages: &BTreeMap<u32, &Value>,
    state: Option<&PermanentState>,
) -> BTreeMap<u32, Vec<u32>> {
    let mut rankings = BTreeMap::new();
    let mut visiting = BTreeSet::new();
    for id in stages.keys().copied() {
        let _ = rank_one(id, stages, state, &mut rankings, &mut visiting);
    }
    rankings
}

fn rank_one(
    id: u32,
    stages: &BTreeMap<u32, &Value>,
    state: Option<&PermanentState>,
    rankings: &mut BTreeMap<u32, Vec<u32>>,
    visiting: &mut BTreeSet<u32>,
) -> Vec<u32> {
    if let Some(cached) = rankings.get(&id) {
        return cached.clone();
    }
    let Some(stage) = stages.get(&id) else {
        return Vec::new();
    };
    if !visiting.insert(id) {
        return Vec::new();
    }
    let mut candidates = stage
        .get("group_data")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|value| value.as_u64().and_then(|n| u32::try_from(n).ok()))
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        for (from_id, from) in stages {
            let Some(advances) = from.get("rank_to_next").and_then(Value::as_array) else {
                continue;
            };
            for pair in advances {
                let Some(items) = pair.as_array() else {
                    continue;
                };
                if items.len() != 2 || items[0].as_u64() != Some(u64::from(id)) {
                    continue;
                }
                let prior = rank_one(*from_id, stages, state, rankings, visiting);
                if let Some(places) = items[1].as_array() {
                    for place in places.iter().filter_map(Value::as_u64) {
                        if place > 0
                            && let Some(candidate) = prior.get((place - 1) as usize)
                        {
                            candidates.push(*candidate);
                        }
                    }
                }
            }
        }
    }
    let mut seen = BTreeSet::new();
    candidates.retain(|candidate| seen.insert(*candidate));
    if let Some(totals) = state.and_then(|state| state.vote_rounds.get(&id)) {
        candidates.sort_by_key(|candidate| {
            std::cmp::Reverse(totals.get(candidate).copied().unwrap_or_default())
        });
    }
    visiting.remove(&id);
    rankings.insert(id, candidates.clone());
    candidates
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidate_ranking_uses_group_data_and_rank_advances() {
        let stage_data = BTreeMap::from([
            (
                40,
                serde_json::json!({"group_data":[101,102,103],"rank_to_next":[[41,[1,3]]]}),
            ),
            (41, serde_json::json!({"group_data":[],"rank_to_next":[]})),
        ]);
        let stages: BTreeMap<u32, &Value> = stage_data.iter().map(|(id, row)| (*id, row)).collect();
        let ranked = rank_candidate_stages(&stages, None);
        assert_eq!(ranked[&40], [101, 102, 103]);
        assert_eq!(ranked[&41], [101, 103]);

        let mut state = PermanentState::default();
        let mut info = proto::Activityinfo {
            data1: Some(5),
            ..Default::default()
        };
        assert!(record_vote(&mut state, &mut info, 40, 102, 4).is_ok());
        assert!(record_vote(&mut state, &mut info, 40, 101, 2).is_err());
        assert_eq!((info.data1, info.data2), (Some(1), Some(4)));
        let state: PermanentState =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        assert_eq!(state.vote_rounds[&40][&102], 4);
        assert!(!state.vote_rounds.contains_key(&41));
        let ranked = rank_candidate_stages(&stages, Some(&state));
        assert_eq!(ranked[&40], [102, 101, 103]);
        assert_eq!(ranked[&41], [102, 103]);
    }
}
