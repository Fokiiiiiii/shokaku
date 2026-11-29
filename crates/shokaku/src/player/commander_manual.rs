use crate::{
    inventory::ledger::{Drop, DropKind, Inventory},
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::document::PlayerDocument,
    proto::*,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub struct GetTasks;
impl Packet for GetTasks {
    const REQUEST: u16 = 22302;
    const RESPONSE: u16 = 22303;
    type Request = Cs22302;
    type Response = Sc22303;
}

pub struct GetPtAward;
impl Packet for GetPtAward {
    const REQUEST: u16 = 22304;
    const RESPONSE: u16 = 22305;
    type Request = Cs22304;
    type Response = Sc22305;
}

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
    #[serde(default)]
    target: Vec<u32>,
    #[serde(default)]
    drop_client: Vec<Vec<Vec<u32>>>,
    #[serde(default)]
    unlock: Vec<u32>,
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

fn inventory(ctx: &Ctx<'_>) -> Option<Inventory> {
    Inventory::from_login(ctx.snapshot?.payload(11003)?, ctx.snapshot?.payload(15001)?)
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

pub fn get_tasks(ctx: &Ctx<'_>, commander: Commander, request: Cs22302) -> Option<Reply<Sc22303>> {
    let config = page(ctx, request.id);
    let Some(config) = config else {
        return Some(Reply::from(Sc22303 { result: 1 }));
    };
    let Some(entry) = request
        .index
        .checked_sub(1)
        .and_then(|index| config.task_list.get(index as usize))
    else {
        return Some(Reply::from(Sc22303 { result: 1 }));
    };
    let Some(base) = ctx
        .snapshot
        .and_then(|snapshot| snapshot.payload(20001))
        .and_then(|payload| Sc20001::decode(payload).ok())
    else {
        return Some(Reply::from(Sc22303 { result: 1 }));
    };
    let state = ctx.player_state?;
    let unlocked = state.read(Some(commander.0), |document| {
        let complete = |id: &u32| {
            document
                .tasks
                .as_ref()
                .is_some_and(|tasks| tasks.is_finished(*id, &base))
                || base
                    .info
                    .iter()
                    .any(|task| task.id == *id && task.submit_time != 0)
        };
        config.unlock.iter().all(complete)
            && entry
                .get(1)
                .is_none_or(|prerequisites| prerequisites.iter().all(complete))
    })?;
    if !unlocked {
        return Some(Reply::from(Sc22303 { result: 1 }));
    }
    let ids = entry.first()?.iter().rev().copied().collect::<Vec<_>>();
    let now = ctx.clock.unix_seconds();
    let added = state.write(Some(commander.0), |document| {
        let tasks = document.tasks.get_or_insert_with(Default::default);
        let new_tasks = tasks.add_manual_tasks(&ids, now);
        let manual = document
            .commander_manual
            .get_or_insert_with(Default::default);
        let page = manual.pages.entry(request.id).or_default();
        for id in &ids {
            if !page.task_ids.contains(id) {
                page.task_ids.push(*id);
            }
        }
        if !tasks.valid()
            || document
                .commander_manual
                .as_ref()
                .is_some_and(|manual| !manual.valid())
        {
            return Err(());
        }
        Ok::<_, ()>(new_tasks)
    })?;
    let Ok(added) = added else {
        return Some(Reply::from(Sc22303 { result: 1 }));
    };
    let mut reply = Reply::from(Sc22303 { result: 0 });
    if !added.is_empty() {
        reply = reply.with_push(20003, &Sc20003 { info: added });
    }
    Some(reply)
}

pub fn get_pt_award(ctx: &Ctx<'_>, commander: Commander, request: Cs22304) -> Option<Sc22305> {
    let Some(config) = page(ctx, request.id) else {
        return Some(Sc22305 {
            result: 1,
            drop_list: vec![],
        });
    };
    let Some(inventory) = inventory(ctx) else {
        return Some(Sc22305 {
            result: 1,
            drop_list: vec![],
        });
    };
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let points = page_points(document, ctx, &config).ok_or(())?;
        let manual = document
            .commander_manual
            .get_or_insert_with(Default::default);
        let page_state = manual.pages.get_mut(&request.id).ok_or(())?;
        let index = usize::try_from(page_state.award).map_err(|_| ())?;
        let target = *config.target.get(index).ok_or(())?;
        let values = config.drop_client.get(index).ok_or(())?;
        if points < target {
            return Err(());
        }
        let drop_list = values
            .iter()
            .filter_map(|values| {
                Some(Dropinfo {
                    r#type: *values.first()?,
                    id: *values.get(1)?,
                    number: *values.get(2)?,
                })
            })
            .collect::<Vec<_>>();
        let grants = drop_list
            .iter()
            .filter(|drop| matches!(drop.r#type, 1 | 2))
            .map(|drop| Drop {
                kind: DropKind::from_lua(drop.r#type),
                id: drop.id,
                count: u64::from(drop.number),
            })
            .collect::<Vec<_>>();
        let ledger = inventory
            .grant(&document.inventory.clone().unwrap_or_default(), &grants)
            .map_err(|_| ())?;
        page_state.award = page_state.award.checked_add(1).ok_or(())?;
        document.inventory = Some(ledger);
        Ok::<_, ()>(drop_list)
    })?;
    match result {
        Ok(drop_list) => Some(Sc22305 {
            result: 0,
            drop_list,
        }),
        Err(_) => Some(Sc22305 {
            result: 1,
            drop_list: vec![],
        }),
    }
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

pub fn task_awards(ctx: &Ctx<'_>, ids: &[u32]) -> Vec<Dropinfo> {
    ids.iter()
        .filter_map(|id| ctx.gamedata?.tasks.get(id))
        .flat_map(|row| {
            row.get("award_display")
                .cloned()
                .and_then(|value| crate::player::gamedata::value_entries_from(value).ok())
                .unwrap_or_default()
        })
        .filter_map(|entry| {
            let fields = crate::player::gamedata::value_entries_from(entry).ok()?;
            Some(Dropinfo {
                r#type: u32::try_from(fields.first()?.as_u64()?).ok()?,
                id: u32::try_from(fields.get(1)?.as_u64()?).ok()?,
                number: u32::try_from(fields.get(2)?.as_u64()?).ok()?,
            })
        })
        .collect()
}
