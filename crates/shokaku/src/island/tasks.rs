use crate::island::config::IslandConfig;
use crate::network::router::{Commander, Ctx};
use crate::proto::*;
use prost::Message;
use std::collections::BTreeSet;

macro_rules! packet {
    ($name:ident, $request:ty, $response:ty, $id:expr) => {
        pub struct $name;
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $request;
            type Response = $response;
        }
    };
}
packet!(Accept, Cs21032, Sc21033, 21032);
packet!(Trace, Cs21034, Sc21035, 21034);
packet!(Update, Cs21036, Sc21037, 21036);
packet!(Submit, Cs21038, Sc21039, 21038);

const CLIENT_TARGETS: &[u32] = &[1, 2, 36, 43];
const RUNTIME_TARGETS: &[u32] = &[
    8, 9, 10, 11, 15, 16, 17, 18, 19, 20, 21, 22, 24, 30, 34, 35, 39, 44, 45, 54, 55, 56, 1001,
    1002,
];

pub(crate) fn transaction<T>(
    ctx: &Ctx<'_>,
    commander: Commander,
    f: impl FnOnce(&mut Sc21201, &IslandConfig, u32, &str) -> Option<T>,
) -> Option<Result<T, crate::player::store::StoreError<()>>> {
    transaction_document(ctx, commander, |s, c, now, region, _| f(s, c, now, region))
}

pub(crate) fn transaction_document<T>(
    ctx: &Ctx<'_>,
    commander: Commander,
    f: impl FnOnce(
        &mut Sc21201,
        &IslandConfig,
        u32,
        &str,
        &mut crate::player::document::PlayerDocument,
    ) -> Option<T>,
) -> Option<Result<T, crate::player::store::StoreError<()>>> {
    let config = &ctx.gamedata?.island;
    ctx.player_state?.write(Some(commander.0), |doc| {
        let mut snapshot = match &doc.island {
            Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
            None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
        };
        let region = doc.region.clone();
        let result = f(
            &mut snapshot,
            config,
            ctx.clock.unix_seconds(),
            &region,
            doc,
        )
        .ok_or(())?;
        super::buildings::refresh(&mut snapshot.island.public_data, config);
        let saved = crate::island::snapshot::IslandState {
            snapshot: snapshot.encode_to_vec(),
        };
        if !saved.valid(commander.0) {
            return Err(());
        }
        doc.island = Some(saved);
        Ok(result)
    })
}

pub(crate) fn anchor(region: &str) -> u32 {
    match region {
        "JP" => 15 * 3600,
        "CN" | "TW" => 16 * 3600,
        "EN" => 7 * 3600,
        _ => 15 * 3600,
    }
}

pub(crate) fn unlocked(
    snapshot: &Sc21201,
    task: &crate::island::config::Task,
    now: u32,
    region: &str,
) -> bool {
    let anchor = anchor(region);
    if task
        .unlock_time
        .as_ref()
        .is_some_and(|p| p.window(now, anchor).is_none())
    {
        return false;
    }
    let public = &snapshot.island.public_data;
    let Some(private) = snapshot.island.private_data.as_ref() else {
        return false;
    };
    task.unlock_condition.iter().all(|condition| {
        let kind = condition[0].as_u64().unwrap_or(0);
        let arg = &condition[1];
        let id = arg
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .unwrap_or(0);
        let entries = || {
            crate::player::gamedata::value_entries_from(arg.clone())
                .unwrap_or_default()
                .into_iter()
                .filter_map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()))
                .collect::<Vec<_>>()
        };
        match kind {
            1 => private.achievement_sys.finish_list.contains(&id),
            2 => public.task_info.task_id_list_finish.contains(&id),
            3 => public.ability_list.contains(&id),
            4 => {
                !public.task_info.task_id_list_finish.contains(&id)
                    && !public.task_info.task_list.iter().any(|t| t.id == id)
            }
            6 | 7 => {
                let ids = entries();
                let owned = |id: &u32| {
                    private
                        .item_list
                        .iter()
                        .any(|item| item.id == *id && item.num > 0)
                };
                if kind == 6 {
                    ids.iter().any(owned)
                } else {
                    ids.iter().all(owned)
                }
            }
            8 | 9 => {
                let ids = entries();
                let owned = |id: &u32| {
                    private
                        .user_dress
                        .had_dress
                        .iter()
                        .any(|dress| dress.id == *id)
                };
                if kind == 8 {
                    ids.iter().any(owned)
                } else {
                    ids.iter().all(owned)
                }
            }
            _ => false,
        }
    })
}

fn accept_tasks(
    snapshot: &mut Sc21201,
    config: &IslandConfig,
    ids: &[u32],
    now: u32,
    region: &str,
) -> Vec<PbTask> {
    let mut accepted = Vec::new();
    let mut seen = BTreeSet::new();
    for &id in ids.iter().take(4096) {
        let Some(task) = config.tasks.get(&id) else {
            continue;
        };
        let info = &snapshot.island.public_data.task_info;
        if !seen.insert(id)
            || info.task_id_list_finish.contains(&id)
            || info.task_list.iter().any(|t| t.id == id)
            || task.trigger_type == 3
            || !unlocked(snapshot, task, now, region)
            || (matches!(task.r#type, 3 | 4)
                && !info
                    .task_list_random
                    .iter()
                    .any(|offer| offer.task_id == id && offer.timestamp > now))
            || task
                .target_id
                .iter()
                .any(|target| !config.targets.contains_key(target))
        {
            continue;
        }
        let running = PbTask {
            id,
            timestamp: now,
            process_list: task
                .target_id
                .iter()
                .map(|&target_id| PbTaskProcess {
                    target_id,
                    target_count: 0,
                })
                .collect(),
        };
        snapshot
            .island
            .public_data
            .task_info
            .task_list
            .push(running.clone());
        accepted.push(running);
    }
    accepted
}

pub fn accept(ctx: &Ctx<'_>, commander: Commander, req: Cs21032) -> Option<Sc21033> {
    let result = transaction(ctx, commander, |s, c, now, region| {
        Some(accept_tasks(s, c, &req.task_id_list, now, region))
    })?;
    Some(Sc21033 {
        task_list: result.unwrap_or_default(),
    })
}
pub fn trace(ctx: &Ctx<'_>, commander: Commander, req: Cs21034) -> Option<Sc21035> {
    let result = transaction(ctx, commander, |s, _, _, _| {
        let info = &mut s.island.public_data.task_info;
        if req.task_id != 0 && !info.task_list.iter().any(|t| t.id == req.task_id) {
            return None;
        }
        info.focus_id = req.task_id;
        Some(())
    })?;
    Some(Sc21035 {
        result: u32::from(result.is_err()),
    })
}
fn update_tasks(
    snapshot: &mut Sc21201,
    config: &IslandConfig,
    req: &Cs21036,
) -> Option<Vec<PbTask>> {
    let target = config.targets.get(&req.target_id)?;
    if !CLIENT_TARGETS.contains(&target.r#type) || req.target_count == 0 {
        return None;
    }
    let mut changed = Vec::new();
    for task in &mut snapshot.island.public_data.task_info.task_list {
        if req.task_id != 0 && task.id != req.task_id {
            continue;
        }
        if !config
            .tasks
            .get(&task.id)?
            .target_id
            .contains(&req.target_id)
        {
            continue;
        }
        let process = task
            .process_list
            .iter_mut()
            .find(|p| p.target_id == req.target_id)?;
        process.target_count = process
            .target_count
            .saturating_add(req.target_count)
            .min(target.target_num);
        changed.push(task.clone());
    }
    if changed.is_empty() {
        return None;
    }
    Some(changed)
}
pub fn update(ctx: &Ctx<'_>, commander: Commander, req: Cs21036) -> Option<Sc21037> {
    let result = transaction(ctx, commander, |s, c, _, _| update_tasks(s, c, &req))?;
    Some(match result {
        Ok(task_list) => Sc21037 {
            result: 0,
            task_list,
        },
        Err(_) => Sc21037 {
            result: 1,
            task_list: vec![],
        },
    })
}
pub(crate) fn submit_task(
    snapshot: &mut Sc21201,
    config: &IslandConfig,
    id: u32,
    now: u32,
    region: &str,
    document: &mut crate::player::document::PlayerDocument,
    mut grant_virtual_item: impl FnMut(
        &mut crate::player::document::PlayerDocument,
        u32,
        u32,
    ) -> Option<()>,
) -> Option<Vec<Dropinfo>> {
    let task = config.tasks.get(&id)?;
    let public = &mut snapshot.island.public_data;
    let index = public.task_info.task_list.iter().position(|t| t.id == id)?;
    let running = &public.task_info.task_list[index];
    let private = snapshot.island.private_data.as_mut()?;
    for target_id in &task.target_id {
        let target = config.targets.get(target_id)?;
        if target.r#type == 4 {
            let id = *target.target_param.first()?;
            let item = private.item_list.iter_mut().find(|item| item.id == id)?;
            item.num = item.num.checked_sub(target.target_num)?;
        } else if !RUNTIME_TARGETS.contains(&target.r#type)
            && running
                .process_list
                .iter()
                .find(|p| p.target_id == *target_id)
                .map_or(0, |p| p.target_count)
                < target.target_num
        {
            return None;
        }
    }
    let mut drops = Vec::new();
    for &[kind, id, number] in &task.reward_show {
        if id == 0 || number == 0 {
            return None;
        }
        match kind {
            8 => {
                grant_virtual_item(document, id, number)?;
            }
            41 => {
                if let Some(item) = private.item_list.iter_mut().find(|v| v.id == id) {
                    item.num = item.num.checked_add(number)?;
                } else {
                    private.item_list.push(PbIslandItem { id, num: number });
                }
            }
            45 => {
                if let Some(item) = private.furniture_list.iter_mut().find(|v| v.id == id) {
                    item.count = item.count.checked_add(number)?;
                } else {
                    private.furniture_list.push(PbFurniture {
                        id,
                        count: number,
                        time: now,
                    });
                }
            }
            43 => {
                if !public.ability_list.contains(&id) {
                    public.ability_list.push(id);
                }
            }
            44 => {
                if !public.ship_sys.invite_list.contains(&id) {
                    public.ship_sys.invite_list.push(id);
                }
            }
            46 => {
                let dress = config.dresses.get(&id)?;
                if dress.belongto == 1 {
                    if !private.user_dress.had_dress.iter().any(|v| v.id == id) {
                        private.user_dress.had_dress.push(PbIslandDressUser {
                            id,
                            state: 0,
                            color: 0,
                            color_list: vec![],
                        });
                    }
                } else if let Some(item) = public.ship_sys.had_dress.iter_mut().find(|v| v.id == id)
                {
                    item.num = item.num.checked_add(number)?;
                } else {
                    public.ship_sys.had_dress.push(PbIslandDressNum {
                        id,
                        num: number,
                        read: 0,
                        time: now,
                    });
                }
            }
            50 => drops.push(grant_ticket(private, config, id, number, now, region)?),
            52 => {
                if let Some(item) = private.image_list.iter_mut().find(|v| v.id == id) {
                    item.num = item.num.checked_add(number)?;
                } else {
                    private.image_list.push(PbCardImage { id, num: number });
                }
            }
            _ => return None,
        }
        drops.push(Dropinfo {
            r#type: kind,
            id,
            number,
        });
    }
    public.exp = public.exp.checked_add(task.reward_exp)?;
    if task.r#type == 3 && task.count_offset == 1 {
        public.task_info.week_daily_task_num =
            public.task_info.week_daily_task_num.checked_add(1)?;
    }
    public.task_info.task_list.remove(index);
    public.task_info.task_id_list_finish.push(id);
    if public.task_info.focus_id == id {
        public.task_info.focus_id = 0;
    }
    Some(drops)
}
pub(crate) fn grant_ticket(
    private: &mut PbIslandPrivate,
    config: &IslandConfig,
    id: u32,
    number: u32,
    now: u32,
    region: &str,
) -> Option<Dropinfo> {
    let ticket = config.task_tickets.get(&id)?;
    let stamp_id = *config
        .task_drop_times
        .iter()
        .find(|(_, v)| v.drop_type == 50 && v.link_id == id)?
        .0;
    let day_start =
        crate::island::config::next_boundary(now, anchor(region), crate::island::config::DAY)
            .checked_sub(crate::island::config::DAY)?;
    let stamp = Dropinfo {
        r#type: 99,
        id: stamp_id,
        number: day_start,
    };
    let end_time = match ticket.expiration_type {
        1 => crate::island::config::next_boundary(now, anchor(region), crate::island::config::DAY)
            .checked_sub(crate::island::config::DAY)?
            .checked_add(ticket.duration.checked_mul(crate::island::config::DAY)?)?
            .checked_sub(1)?,
        2 if ticket.expiration_time == "always" => 0,
        2 => crate::island::config::timestamp(ticket.expiration_time.clone(), anchor(region))?,
        _ => return None,
    };
    if let Some(item) = private
        .speed_tickets
        .iter_mut()
        .find(|v| v.key.speed_id == id && v.key.end_time == end_time)
    {
        item.num = item.num.checked_add(number)?;
    } else {
        private.speed_tickets.push(PbSpeedupTicket {
            key: PbSpeedupKey {
                speed_id: id,
                end_time,
            },
            num: number,
        });
    }
    Some(stamp)
}

pub fn submit(ctx: &Ctx<'_>, commander: Commander, req: Cs21038) -> Option<Sc21039> {
    let result = transaction_document(ctx, commander, |s, c, now, region, doc| {
        submit_task(s, c, req.task_id, now, region, doc, |doc, item, count| {
            crate::activity::event_shop::grant_island_virtual_item(ctx, doc, item, count)
        })
    })?;
    Some(match result {
        Ok(drop_list) => Sc21039 {
            result: 0,
            drop_list,
        },
        Err(_) => Sc21039 {
            result: 1,
            drop_list: vec![],
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_task_accept_update_submit_and_duplicate_protection() {
        let path = std::env::temp_dir().join(format!("island-tasks-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("island_task.json"), r#"{"10":{"target_id":[20],"reward_exp":7,"trigger_type":2,"unlock_condition":[],"type":1,"reward_show":[[41,30,2]]},"11":{"target_id":[20],"reward_exp":0,"trigger_type":2,"unlock_condition":[],"type":1}}"#).unwrap();
        std::fs::write(
            path.join("island_task_target.json"),
            r#"{"20":{"target_num":2,"type":1,"target_param":[99]}}"#,
        )
        .unwrap();
        let config = IslandConfig::load(&path).unwrap();
        let mut snapshot = crate::island::snapshot::initial(1, None);
        assert_eq!(
            accept_tasks(&mut snapshot, &config, &[10, 10, 11, 999], 42, "JP").len(),
            2
        );
        let mut document = crate::player::document::PlayerDocument::default();
        assert!(
            submit_task(
                &mut snapshot.clone(),
                &config,
                10,
                42,
                "JP",
                &mut document,
                |_, _, _| Some(())
            )
            .is_none()
        );
        let request = Cs21036 {
            task_id: 0,
            target_id: 20,
            target_count: 5,
        };
        let changed = update_tasks(&mut snapshot, &config, &request).unwrap();
        assert_eq!(changed.len(), 2);
        assert_eq!(changed[0].process_list[0].target_count, 2);
        let drops = submit_task(
            &mut snapshot,
            &config,
            10,
            42,
            "JP",
            &mut document,
            |_, _, _| Some(()),
        )
        .unwrap();
        assert_eq!(drops[0].number, 2);
        assert_eq!(snapshot.island.public_data.exp, 7);
        assert_eq!(
            snapshot.island.private_data.as_ref().unwrap().item_list[0].num,
            2
        );
        assert!(
            submit_task(
                &mut snapshot,
                &config,
                10,
                42,
                "JP",
                &mut document,
                |_, _, _| Some(())
            )
            .is_none()
        );
        assert!(accept_tasks(&mut snapshot, &config, &[10], 43, "JP").is_empty());
        std::fs::remove_dir_all(path).unwrap();
    }
}
