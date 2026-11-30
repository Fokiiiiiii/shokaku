use super::snapshot_transaction::transact;

use crate::network::router::{Commander, Ctx};
use crate::proto::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
pub struct RefreshTasks;
impl crate::packet::Packet for RefreshTasks {
    const REQUEST: u16 = 21030;
    const RESPONSE: u16 = 21031;
    type Request = Cs21030;
    type Response = Sc21031;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskRefreshState {
    pub daily: u32,
    pub weekly: u32,
}
fn seeded_order(mut ids: Vec<u32>, count: usize, seed: u32) -> Vec<u32> {
    let mut state = seed.max(1);
    for i in (1..ids.len()).rev() {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        ids.swap(i, state as usize % (i + 1));
    }
    ids.truncate(count);
    ids
}

fn week_start(now: u32, offset: u32) -> u32 {
    let adjusted = now.saturating_sub(offset);
    adjusted.saturating_sub((adjusted / 86_400 + 3) % 7 * 86_400)
}

pub fn refresh_tasks(ctx: &Ctx<'_>, commander: Commander, _: Cs21030) -> Option<Sc21031> {
    let result = transact(ctx, commander, |snapshot, config, now, region, doc| {
        let day_end = crate::island::trade::day_end(now, region);
        let day_start = day_end.saturating_sub(86_400);
        let offset = crate::island::shop::anchor(region);
        let week = week_start(now, offset);
        let refresh = doc
            .island_task_refresh
            .get_or_insert_with(TaskRefreshState::default);
        let daily_due = refresh.daily != day_start;
        let weekly_due = refresh.weekly != week;
        let pool_for = |kind: u32| {
            let mut pool = config
                .tasks
                .iter()
                .filter_map(|(&id, task)| {
                    (task.r#type == kind
                        && crate::island::tasks::unlocked(snapshot, task, now, region))
                    .then_some(id)
                })
                .collect::<Vec<_>>();
            pool.sort_unstable();
            pool
        };
        let daily_pool = daily_due.then(|| pool_for(3));
        let weekly_pool = weekly_due.then(|| pool_for(4));
        let mut removed = Vec::new();
        let mut removed_finish = Vec::new();
        let info = &mut snapshot.island.public_data.task_info;
        let mut refresh_kind = |kind: u32, count: usize, until: u32, pool: Vec<u32>| {
            let mut old_ids = BTreeSet::new();
            for task in &info.task_list {
                if config
                    .tasks
                    .get(&task.id)
                    .is_some_and(|entry| entry.r#type == kind)
                {
                    old_ids.insert(task.id);
                }
            }
            info.task_list.retain(|task| !old_ids.contains(&task.id));
            removed.extend(old_ids);
            let mut finished = BTreeSet::new();
            for id in &info.task_id_list_finish {
                if config
                    .tasks
                    .get(id)
                    .is_some_and(|entry| entry.r#type == kind)
                {
                    finished.insert(*id);
                }
            }
            info.task_id_list_finish.retain(|id| !finished.contains(id));
            removed_finish.extend(finished);
            info.task_list_random.retain(|offer| {
                config
                    .tasks
                    .get(&offer.task_id)
                    .is_none_or(|entry| entry.r#type != kind)
            });
            let offers = seeded_order(pool, count, now ^ commander.0 ^ kind);
            info.task_list_random
                .extend(offers.into_iter().map(|task_id| PbTaskRandom {
                    task_id,
                    timestamp: until,
                }));
        };
        if daily_due {
            let count = config.number("island_daily_task_num").unwrap_or(3) as usize;
            refresh_kind(3, count, day_end, daily_pool.unwrap_or_default());
            refresh.daily = day_start;
        }
        if weekly_due {
            let count = config
                .setting_value("task_weekly")
                .and_then(serde_json::Value::as_array)
                .map_or(0, Vec::len);
            refresh_kind(
                4,
                count,
                week.saturating_add(7 * 86_400),
                weekly_pool.unwrap_or_default(),
            );
            info.week_daily_task_num = 0;
            refresh.weekly = week;
        }
        let offers = info.task_list_random.clone();
        Some(Sc21031 {
            remove_task_list: removed,
            remove_task_finish: removed_finish,
            task_list: Vec::new(),
            task_list_random: offers,
        })
    })?;
    Some(result.unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offer_selection_is_reproducible_and_limited() {
        let ids = vec![1, 2, 3, 4, 5];
        let a = seeded_order(ids.clone(), 3, 1234);
        assert_eq!(a, seeded_order(ids, 3, 1234));
        assert_eq!(a.len(), 3);
    }

    #[test]
    fn weekly_period_starts_on_monday() {
        let monday = 1_793_001_600;
        assert_eq!(week_start(monday, 0), monday);
        assert_eq!(week_start(monday + 3 * 86_400, 0), monday);
    }
}
