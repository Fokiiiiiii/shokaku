use crate::{
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::document::Membership,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use shokaku_core::proto::{
    Cs62013, Cs62015, Cs62020, Cs62022, Sc62014, Sc62016, Sc62018, Sc62021, Sc62023,
};
use std::collections::BTreeMap;

const INVALID: u32 = 1;
const TASK_IDS: std::ops::RangeInclusive<u32> = 1..=12;
const TECHNOLOGY_GROUPS: [(u32, u32, u32); 6] = [
    (1, 1000, 1020),
    (2, 2000, 2050),
    (3, 3000, 3050),
    (4, 4000, 4015),
    (5, 5000, 5015),
    (6, 6000, 6020),
];

pub struct SelectWeeklyTask;
pub struct UpgradeTechnology;
pub struct StartTechnologyGroup;
pub struct WeeklyTaskProgress;

impl Packet for SelectWeeklyTask {
    const REQUEST: u16 = 62013;
    const RESPONSE: u16 = 62014;
    type Request = Cs62013;
    type Response = Sc62014;
}

impl Packet for UpgradeTechnology {
    const REQUEST: u16 = 62015;
    const RESPONSE: u16 = 62016;
    type Request = Cs62015;
    type Response = Sc62016;
}

impl Packet for StartTechnologyGroup {
    const REQUEST: u16 = 62020;
    const RESPONSE: u16 = 62021;
    type Request = Cs62020;
    type Response = Sc62021;
}

impl Packet for WeeklyTaskProgress {
    const REQUEST: u16 = 62022;
    const RESPONSE: u16 = 62023;
    type Request = Cs62022;
    type Response = Sc62023;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildWeeklyTechnologyState {
    pub weekly_task_id: u32,
    pub weekly_task_progress: u32,
    pub weekly_task_monday_0clock: u32,
    pub active_technology_id: u32,
    pub technology_levels: BTreeMap<u32, u32>,
    pub technology_change_day: u32,
    pub technology_changes_today: u32,
}

impl GuildWeeklyTechnologyState {
    pub fn valid(&self) -> bool {
        (self.weekly_task_id == 0 || TASK_IDS.contains(&self.weekly_task_id))
            && self.weekly_task_progress <= 100
            && (self.active_technology_id == 0
                || technology_group(self.active_technology_id).is_some())
            && self.technology_levels.len() <= TECHNOLOGY_GROUPS.len()
            && self.technology_levels.iter().all(|(group, id)| {
                technology_group(*id).is_some_and(|(id_group, _, _)| id_group == *group)
            })
            && self.technology_changes_today <= 1
    }

    pub(crate) fn active_task(&self, now: u32) -> bool {
        self.weekly_task_id != 0 && self.weekly_task_monday_0clock == monday_0clock(now)
    }
}

fn monday_0clock(now: u32) -> u32 {
    let day = now / 86_400;
    let monday_offset = (day + 3) % 7;
    day.saturating_sub(monday_offset) * 86_400
}

fn technology_group(id: u32) -> Option<(u32, u32, u32)> {
    TECHNOLOGY_GROUPS
        .iter()
        .copied()
        .find(|(_, first, last)| (*first..=*last).contains(&id))
}

#[derive(Clone, PartialEq, Message)]
struct GuildWeeklyTaskPush {
    #[prost(message, required, tag = "1")]
    this_weekly_tasks: GuildWeeklyTask,
}

#[derive(Clone, PartialEq, Message)]
struct GuildWeeklyTask {
    #[prost(uint32, required, tag = "1")]
    id: u32,
    #[prost(uint32, required, tag = "2")]
    progress: u32,
    #[prost(uint32, required, tag = "3")]
    monday_0clock: u32,
}

pub fn select_weekly_task(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: Cs62013,
) -> Option<Reply<Sc62014>> {
    let state = ctx.player_state?;
    let now = ctx.clock.unix_seconds();
    let result = state.write(Some(commander.0), |doc| {
        if !matches!(doc.guild_membership, Membership::Joined) || !TASK_IDS.contains(&req.id) {
            return Err(());
        }
        let task = doc
            .guild_weekly_technology
            .get_or_insert_with(GuildWeeklyTechnologyState::default);
        if task.active_task(now) {
            return Err(());
        }
        task.weekly_task_id = req.id;
        task.weekly_task_progress = 0;
        task.weekly_task_monday_0clock = monday_0clock(now);
        Ok(())
    })?;
    let success = result.is_ok();
    let response = Sc62014 {
        result: if success { 0 } else { INVALID },
    };
    if !success {
        return Some(response.into());
    }
    Some(Reply::from(response).with_push(
        62004,
        &GuildWeeklyTaskPush {
            this_weekly_tasks: GuildWeeklyTask {
                id: req.id,
                progress: 0,
                monday_0clock: monday_0clock(now),
            },
        },
    ))
}

pub fn upgrade_technology(ctx: &Ctx<'_>, commander: Commander, req: Cs62015) -> Option<Sc62016> {
    let state = ctx.player_state?;
    let Some((group, first, last)) = technology_group(req.id) else {
        return Some(Sc62016 { result: INVALID });
    };
    if group == 1 || req.id >= last || req.id < first {
        return Some(Sc62016 { result: INVALID });
    }
    let result = state.write(Some(commander.0), |doc| {
        if matches!(doc.guild_membership, Membership::Unknown) {
            return Err(());
        }
        let guild = doc
            .guild_weekly_technology
            .get_or_insert_with(GuildWeeklyTechnologyState::default);
        if let Some(current) = guild.technology_levels.get(&group)
            && *current != req.id
        {
            return Err(());
        }
        guild.technology_levels.insert(group, req.id + 1);
        Ok(())
    })?;
    Some(Sc62016 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

pub fn start_technology_group(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: Cs62020,
) -> Option<Reply<Sc62021>> {
    let state = ctx.player_state?;
    let now = ctx.clock.unix_seconds();
    let Some((_, _, last)) = technology_group(req.id) else {
        return Some(Sc62021 { result: INVALID }.into());
    };
    if req.id >= last {
        return Some(Sc62021 { result: INVALID }.into());
    }
    let result = state.write(Some(commander.0), |doc| {
        if !matches!(doc.guild_membership, Membership::Joined) {
            return Err(());
        }
        let guild = doc
            .guild_weekly_technology
            .get_or_insert_with(GuildWeeklyTechnologyState::default);
        let today = now / 86_400;
        if guild.technology_change_day != today {
            guild.technology_change_day = today;
            guild.technology_changes_today = 0;
        }
        if guild.technology_changes_today >= 1 {
            return Err(());
        }
        guild.technology_changes_today += 1;
        guild.active_technology_id = req.id;
        Ok(())
    })?;
    if result.is_err() {
        return Some(Sc62021 { result: INVALID }.into());
    }
    Some(Reply::from(Sc62021 { result: 0 }).with_push(62018, &Sc62018 { id: req.id }))
}

pub fn weekly_task_progress(ctx: &Ctx<'_>, commander: Commander, req: Cs62022) -> Option<Sc62023> {
    let state = ctx.player_state?;
    let (is_joined, progress) = state.read(Some(commander.0), |doc| {
        let progress = doc
            .guild_weekly_technology
            .as_ref()
            .filter(|guild| guild.active_task(ctx.clock.unix_seconds()))
            .map_or(0, |guild| guild.weekly_task_progress);
        (matches!(doc.guild_membership, Membership::Joined), progress)
    })?;
    Some(Sc62023 {
        result: if is_joined && req.r#type == 0 {
            0
        } else {
            INVALID
        },
        progress,
    })
}

#[cfg(test)]
mod tests {
    use super::{GuildWeeklyTechnologyState, monday_0clock, technology_group};

    #[test]
    fn monday_boundary_matches_guild_week_reset() {
        assert_eq!(monday_0clock(345_600), 345_600);
        assert_eq!(monday_0clock(604_800), 345_600);
    }

    #[test]
    fn guild_technology_ranges_follow_template_groups() {
        assert_eq!(technology_group(1000).map(|value| value.0), Some(1));
        assert_eq!(technology_group(6020).map(|value| value.0), Some(6));
        assert_eq!(technology_group(7000), None);
    }

    #[test]
    fn empty_guild_state_is_valid() {
        assert!(GuildWeeklyTechnologyState::default().valid());
    }
}
