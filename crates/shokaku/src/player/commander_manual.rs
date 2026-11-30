use crate::{
    network::router::{Commander, Ctx},
    player::document::PlayerDocument,
    proto::*,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommanderManualState {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pages: BTreeMap<u32, ManualPageState>,
}

impl CommanderManualState {
    pub fn valid(&self) -> bool {
        self.pages.len() <= 1_000
            && self.pages.iter().all(|(id, page)| {
                *id != 0
                    && page.task_ids.len() <= 10_000
                    && page.task_ids.iter().all(|task_id| *task_id != 0)
                    && page
                        .task_ids
                        .iter()
                        .enumerate()
                        .all(|(index, task_id)| !page.task_ids[..index].contains(task_id))
            })
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManualPageState {
    pub award: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub task_ids: Vec<u32>,
}

#[derive(Deserialize)]
struct PageConfig {
    #[serde(default)]
    task_list: Vec<Vec<Vec<u32>>>,
}

fn page(ctx: &Ctx<'_>, id: u32) -> Option<PageConfig> {
    fn normalize(value: serde_json::Value) -> serde_json::Value {
        match value {
            serde_json::Value::Array(values) => {
                serde_json::Value::Array(values.into_iter().map(normalize).collect())
            }
            serde_json::Value::Object(values) => {
                let mut indexed = values
                    .iter()
                    .map(|(key, value)| key.parse::<usize>().map(|index| (index, value)))
                    .collect::<Result<Vec<_>, _>>();
                if let Ok(indexed) = &mut indexed {
                    indexed.sort_by_key(|(index, _)| *index);
                    serde_json::Value::Array(
                        indexed
                            .iter()
                            .map(|(_, value)| normalize((*value).clone()))
                            .collect(),
                    )
                } else {
                    serde_json::Value::Object(
                        values
                            .into_iter()
                            .map(|(key, value)| (key, normalize(value)))
                            .collect(),
                    )
                }
            }
            value => value,
        }
    }
    serde_json::from_value(normalize(ctx.gamedata?.handbook_pages.get(&id)?.clone())).ok()
}

fn manual_task_ids(config: &PageConfig) -> Vec<u32> {
    config
        .task_list
        .iter()
        .filter_map(|entry| entry.first())
        .flatten()
        .copied()
        .collect()
}

fn page_points(document: &PlayerDocument, ctx: &Ctx<'_>, config: &PageConfig) -> Option<u32> {
    let base = Sc20001::decode(ctx.snapshot?.payload(20001)?).ok()?;
    let tasks = document.tasks.as_ref();
    let mut points = 0;
    for entry in &config.task_list {
        let Some(ids) = entry.first() else {
            continue;
        };
        for id in ids {
            if tasks.is_some_and(|state| state.is_finished(*id, &base))
                || base
                    .info
                    .iter()
                    .any(|task| task.id == *id && task.submit_time != 0)
            {
                points += 1;
            }
        }
    }
    Some(points)
}

pub fn list(ctx: &Ctx<'_>, commander: Commander) -> Option<Sc22300> {
    let base = Sc20001::decode(ctx.snapshot?.payload(20001)?).ok()?;
    let state = ctx.player_state?.read(Some(commander.0), |document| {
        let mut response = Sc22300::default();
        let Some(manual) = document.commander_manual.as_ref() else {
            return response;
        };
        for (&id, saved) in &manual.pages {
            let Some(config) = page(ctx, id) else {
                continue;
            };
            let finished: Vec<_> = manual_task_ids(&config)
                .into_iter()
                .filter(|task_id| {
                    document
                        .tasks
                        .as_ref()
                        .is_some_and(|tasks| tasks.is_finished(*task_id, &base))
                        || base
                            .info
                            .iter()
                            .any(|task| task.id == *task_id && task.submit_time != 0)
                })
                .collect();
            let pt = page_points(document, ctx, &config).unwrap_or(0);
            response.handbooks.push(Tuthandbook {
                id,
                pt,
                award: saved.award,
                finished_task_ids: finished.clone(),
            });
            for task_id in finished {
                if !response.finished_task_ids.contains(&task_id) {
                    response.finished_task_ids.push(task_id);
                }
            }
        }
        response
    })?;
    Some(state)
}

pub fn project(payload: &[u8], document: &PlayerDocument) -> Option<Vec<u8>> {
    let mut response = Sc22300::decode(payload).ok()?;
    let Some(manual) = document.commander_manual.as_ref() else {
        return Some(payload.to_vec());
    };
    let tasks = Sc20001::default();
    for (&id, page) in &manual.pages {
        let finished: Vec<_> = page
            .task_ids
            .iter()
            .copied()
            .filter(|task_id| {
                document
                    .tasks
                    .as_ref()
                    .is_some_and(|state| state.is_finished(*task_id, &tasks))
            })
            .collect();
        let index = response.handbooks.iter().position(|entry| entry.id == id);
        let projected = match index {
            Some(index) => &mut response.handbooks[index],
            None => {
                response.handbooks.push(Tuthandbook {
                    id,
                    ..Default::default()
                });
                response.handbooks.last_mut()?
            }
        };
        projected.award = projected.award.max(page.award);
        for task_id in finished {
            if !projected.finished_task_ids.contains(&task_id) {
                projected.finished_task_ids.push(task_id);
                if !response.finished_task_ids.contains(&task_id) {
                    projected.pt = projected.pt.saturating_add(1);
                }
            }
            if !response.finished_task_ids.contains(&task_id) {
                response.finished_task_ids.push(task_id);
            }
        }
    }
    Some(response.encode_to_vec())
}
