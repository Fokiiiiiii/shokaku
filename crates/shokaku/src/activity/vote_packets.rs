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
    _commander: Commander,
    request: proto::Cs17203,
) -> Option<proto::Sc17204> {
    let rankings = rank_candidates(ctx.gamedata?);
    let list = rankings
        .get(&request.r#type)
        .into_iter()
        .flatten()
        .map(|key| proto::Mulkeyvalue {
            key: *key,
            value1: 0,
            value2: Some(0),
            value3: Some(0),
        })
        .collect();
    Some(proto::Sc17204 { list })
}

fn rank_candidates(data: &GameData) -> BTreeMap<u32, Vec<u32>> {
    let stages: BTreeMap<u32, &Value> = data.world_configs("activity_vote").collect();
    rank_candidate_stages(&stages)
}

fn rank_candidate_stages(stages: &BTreeMap<u32, &Value>) -> BTreeMap<u32, Vec<u32>> {
    let mut rankings = BTreeMap::new();
    let mut visiting = BTreeSet::new();
    for id in stages.keys().copied() {
        let _ = rank_one(id, stages, &mut rankings, &mut visiting);
    }
    rankings
}

fn rank_one(
    id: u32,
    stages: &BTreeMap<u32, &Value>,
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
                let prior = rank_one(*from_id, stages, rankings, visiting);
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
        let ranked = rank_candidate_stages(&stages);
        assert_eq!(ranked[&40], [101, 102, 103]);
        assert_eq!(ranked[&41], [101, 103]);
    }
}
