use crate::island::config::IslandConfig;
use crate::network::router::{Commander, Ctx};
use crate::proto::*;
use serde::{Deserialize, Serialize};

const DAILY: u32 = 3;
const WEEKLY: u32 = 4;
const DAY: i64 = 86_400;

pub struct Refresh;
impl crate::packet::Packet for Refresh {
    const REQUEST: u16 = 21030;
    const RESPONSE: u16 = 21031;
    type Request = Cs21030;
    type Response = Sc21031;
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefreshState {
    daily_start: u32,
    weekly_start: u32,
}

fn periods(now: u32, region: &str) -> (u32, u32, u32, u32) {
    let anchor = i64::from(crate::island::tasks::anchor(region));
    let day_start = (i64::from(now) - anchor).div_euclid(DAY) * DAY + anchor;
    let weekday = (day_start - anchor).div_euclid(DAY).rem_euclid(7);
    let week_start = day_start - (weekday + 3).rem_euclid(7) * DAY;
    (
        day_start as u32,
        (day_start + DAY) as u32,
        week_start as u32,
        (week_start + 7 * DAY) as u32,
    )
}

#[allow(clippy::too_many_arguments)]
fn draw(
    snapshot: &mut Sc21201,
    config: &IslandConfig,
    now: u32,
    region: &str,
    kind: u32,
    count: usize,
    until: u32,
    random_index: &mut impl FnMut(usize) -> usize,
    removed: &mut Vec<u32>,
    removed_finish: &mut Vec<u32>,
) {
    let matches = |id: u32| {
        config
            .tasks
            .get(&id)
            .is_some_and(|task| task.r#type == kind)
    };
    {
        let info = &mut snapshot.island.public_data.task_info;
        for task in info.task_list.iter().filter(|task| matches(task.id)) {
            removed.push(task.id);
        }
        info.task_list.retain(|task| !matches(task.id));
        for id in info
            .task_id_list_finish
            .iter()
            .copied()
            .filter(|id| matches(*id))
        {
            removed_finish.push(id);
        }
        info.task_id_list_finish.retain(|id| !matches(*id));
        info.task_list_random
            .retain(|offer| !matches(offer.task_id));
    }

    let mut pool = config
        .tasks
        .iter()
        .filter_map(|(&id, task)| {
            (task.r#type == kind && crate::island::tasks::unlocked(snapshot, task, now, region))
                .then_some(id)
        })
        .collect::<Vec<_>>();
    let limit = count.min(pool.len());
    let mut offers = Vec::with_capacity(limit);
    for _ in 0..limit {
        let index = random_index(pool.len()) % pool.len();
        let id = pool.remove(index);
        offers.push(PbTaskRandom {
            task_id: id,
            timestamp: until,
        });
    }
    snapshot
        .island
        .public_data
        .task_info
        .task_list_random
        .extend(offers);
}

fn refresh(
    snapshot: &mut Sc21201,
    config: &IslandConfig,
    now: u32,
    region: &str,
    state: &mut RefreshState,
    random_index: &mut impl FnMut(usize) -> usize,
) -> Sc21031 {
    let (day_start, day_end, week_start, week_end) = periods(now, region);
    let mut remove_task_list = Vec::new();
    let mut remove_task_finish = Vec::new();
    if state.daily_start != day_start {
        draw(
            snapshot,
            config,
            now,
            region,
            DAILY,
            config.number("island_daily_task_num").unwrap_or(0) as usize,
            day_end,
            random_index,
            &mut remove_task_list,
            &mut remove_task_finish,
        );
        state.daily_start = day_start;
    }
    if state.weekly_start != week_start {
        let count = config
            .setting_value("task_weekly")
            .and_then(serde_json::Value::as_array)
            .map_or(0, Vec::len);
        draw(
            snapshot,
            config,
            now,
            region,
            WEEKLY,
            count,
            week_end,
            random_index,
            &mut remove_task_list,
            &mut remove_task_finish,
        );
        snapshot.island.public_data.task_info.week_daily_task_num = 0;
        state.weekly_start = week_start;
    }
    let info = &snapshot.island.public_data.task_info;
    Sc21031 {
        remove_task_list,
        remove_task_finish,
        task_list: Vec::new(),
        task_list_random: info.task_list_random.clone(),
    }
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, _req: Cs21030) -> Option<Sc21031> {
    let result = crate::island::tasks::transaction_document(
        ctx,
        commander,
        |snapshot, config, now, region, doc| {
            let state = doc
                .island_task_refresh_legacy
                .get_or_insert_with(RefreshState::default);
            Some(refresh(snapshot, config, now, region, state, &mut |_| {
                let mut bytes = [0; 8];
                let _ = getrandom::fill(&mut bytes);
                usize::from_ne_bytes(bytes[..std::mem::size_of::<usize>()].try_into().unwrap())
            }))
        },
    )?;
    result.ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_task_refresh_uses_region_day_and_monday_week() {
        let (day, next_day, week, next_week) = periods(1_800_000_000, "JP");
        assert!(day <= 1_800_000_000 && 1_800_000_000 < next_day);
        assert_eq!(next_day - day, DAY as u32);
        assert_eq!(next_week - week, (7 * DAY) as u32);
        let anchor = i64::from(crate::island::tasks::anchor("JP"));
        assert_eq!((i64::from(week) - anchor).rem_euclid(7 * DAY), 4 * DAY);
    }
}
