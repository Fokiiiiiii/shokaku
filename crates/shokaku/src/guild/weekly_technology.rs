use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::document::Membership,
    player::document::PlayerDocument,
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
pub struct CancelTechnology;

#[derive(Clone, PartialEq, Message)]
pub struct TechnologyCancellation {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct TechnologyCancellationResult {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for TechnologyCancellation {
    const REQUIRED: &[u32] = &[1];
}

impl Packet for CancelTechnology {
    const REQUEST: u16 = 62026;
    const RESPONSE: u16 = 62027;
    type Request = TechnologyCancellation;
    type Response = TechnologyCancellationResult;
    fn failure_response() -> Option<Self::Response> {
        Some(TechnologyCancellationResult { result: 1 })
    }
}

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
    #[serde(default)]
    pub weekly_task_count: u32,
    #[serde(default)]
    pub weekly_task_claimed: bool,
    pub weekly_task_monday_0clock: u32,
    pub active_technology_id: u32,
    pub technology_levels: BTreeMap<u32, u32>,
    pub technology_change_day: u32,
    pub technology_changes_today: u32,
    #[serde(default)]
    pub research_progress: BTreeMap<u32, u32>,
    #[serde(default)]
    pub research_levels: BTreeMap<u32, u32>,
    #[serde(default)]
    pub research_stopped: bool,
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

    fn active_research(&self) -> u32 {
        if self.research_stopped {
            0
        } else if self.active_technology_id == 0 {
            1000
        } else {
            self.active_technology_id
        }
    }

    pub(crate) fn technologies(&self) -> Vec<crate::proto::GuildTechnology> {
        TECHNOLOGY_GROUPS
            .iter()
            .map(|&(group, first, _)| {
                let active = self.active_research();
                let id =
                    if technology_group(active).is_some_and(|(group_id, _, _)| group_id == group) {
                        active
                    } else {
                        self.research_levels.get(&group).copied().unwrap_or(first)
                    };
                crate::proto::GuildTechnology {
                    id,
                    state: u32::from(active == id),
                    progress: self.research_progress.get(&id).copied().unwrap_or(0),
                }
            })
            .collect()
    }

    pub(crate) fn record_donation(&mut self, ctx: &Ctx<'_>) -> bool {
        let id = self.active_research();
        let Some((group, _, last)) = technology_group(id) else {
            return false;
        };
        if id >= last {
            return false;
        }
        let target = technology_value(ctx, id, "exp").unwrap_or(100);
        let progress = self.research_progress.entry(id).or_default();
        *progress += 2;
        if *progress >= target {
            self.research_progress.remove(&id);
            let next = technology_value(ctx, id, "next_tech").unwrap_or(id + 1);
            self.research_levels.insert(group, next);
            self.active_technology_id = next;
        }
        true
    }

    pub(crate) fn active_task(&self, now: u32) -> bool {
        self.weekly_task_id != 0 && self.weekly_task_monday_0clock == monday_0clock(now)
    }
}

#[derive(Clone, Copy)]
pub(crate) enum WeeklyAction {
    Battle { kills: u32, won: bool },
    Donation,
    Dispatch,
}

pub(crate) fn record_weekly(doc: &mut PlayerDocument, now: u32, action: WeeklyAction) {
    if !matches!(doc.guild_membership, Membership::Joined) {
        return;
    }
    let Some(task) = doc
        .guild_weekly_technology
        .as_mut()
        .filter(|task| task.active_task(now))
    else {
        return;
    };
    let (amount, target) = match (task.weekly_task_id, action) {
        (id @ 1..=3, WeeklyAction::Battle { kills, .. }) => {
            (kills, [60, 180, 300][id as usize - 1])
        }
        (id @ 4..=6, WeeklyAction::Battle { won, .. }) => {
            (u32::from(won), [15, 45, 75][id as usize - 4])
        }
        (id @ 7..=9, WeeklyAction::Donation) => (1, [3, 9, 15][id as usize - 7]),
        (id @ 10..=12, WeeklyAction::Dispatch) => (1, [1, 3, 5][id as usize - 10]),
        _ => return,
    };
    task.weekly_task_count = task.weekly_task_count.saturating_add(amount).min(target);
    let id = private_task_id(task.weekly_task_id);
    let accept_time = task.weekly_task_monday_0clock;
    if !task.weekly_task_claimed {
        doc.tasks
            .get_or_insert_with(Default::default)
            .manual_insert(id, task.weekly_task_count, accept_time, 0);
    }
}

fn private_task_id(id: u32) -> u32 {
    let index = id - 1;
    70_001 + (index / 3) * 10 + index % 3
}

pub(crate) fn record_task_claim(doc: &mut PlayerDocument, ids: &[u32], now: u32) {
    if !matches!(doc.guild_membership, Membership::Joined) {
        return;
    }
    let Some(task) = doc
        .guild_weekly_technology
        .as_mut()
        .filter(|task| task.active_task(now))
    else {
        return;
    };
    if !task.weekly_task_claimed && ids.contains(&private_task_id(task.weekly_task_id)) {
        task.weekly_task_claimed = true;
        task.weekly_task_progress = 1;
        let logistics = doc.guild_logistics.get_or_insert_with(Default::default);
        logistics.task_rank.record(now, &doc.region);
        logistics.liveness = logistics.liveness.saturating_add(5);
    }
}

pub(crate) fn saved_research(doc: &mut PlayerDocument) -> &mut GuildWeeklyTechnologyState {
    if doc.guild_weekly_technology.is_none() {
        let mut weekly = GuildWeeklyTechnologyState::default();
        if let Some(info) = doc
            .guild_info
            .as_deref()
            .and_then(|bytes| crate::proto::Sc60000::decode(bytes).ok())
        {
            weekly.research_stopped = !info.guild.guild_ex.technologys.is_empty();
            for tech in info.guild.guild_ex.technologys {
                if let Some((group, _, _)) = technology_group(tech.id) {
                    weekly.research_levels.insert(group, tech.id);
                    weekly.research_progress.insert(tech.id, tech.progress);
                    if tech.state == 1 {
                        weekly.active_technology_id = tech.id;
                        weekly.research_stopped = false;
                    }
                }
            }
        }
        doc.guild_weekly_technology = Some(weekly);
    }
    doc.guild_weekly_technology.as_mut().unwrap()
}

fn technology_value(ctx: &Ctx<'_>, id: u32, name: &str) -> Option<u32> {
    ctx.gamedata?
        .world_config("guild_technology_template", id)?
        .get(name)?
        .as_u64()
        .and_then(|value| u32::try_from(value).ok())
}

fn monday_0clock(now: u32) -> u32 {
    let day = crate::guild::logistics::server_day(now);
    let monday_offset = (day + 3) % 7;
    crate::guild::logistics::midnight(now).saturating_sub(monday_offset * 86_400)
}

fn public_max(group: u32) -> u32 {
    super::public::PUBLIC_TECHNOLOGIES
        .get(group.saturating_sub(2) as usize)
        .copied()
        .unwrap_or_default()
}

pub(crate) fn claimable_private_task(doc: &PlayerDocument, id: u32, now: u32) -> bool {
    if !TASK_IDS
        .into_iter()
        .any(|mission| private_task_id(mission) == id)
    {
        return true;
    }
    matches!(doc.guild_membership, Membership::Joined)
        && doc.guild_weekly_technology.as_ref().is_some_and(|task| {
            task.active_task(now)
                && !task.weekly_task_claimed
                && private_task_id(task.weekly_task_id) == id
        })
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
        let task = saved_research(doc);
        if task.active_task(now) {
            return Err(());
        }
        task.weekly_task_id = req.id;
        task.weekly_task_progress = 0;
        task.weekly_task_count = 0;
        task.weekly_task_monday_0clock = monday_0clock(now);
        task.weekly_task_claimed = false;
        let accept_time = task.weekly_task_monday_0clock;
        doc.tasks
            .get_or_insert_with(Default::default)
            .manual_insert(private_task_id(req.id), 0, accept_time, 0);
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
    let cost_per_level = match group {
        2 | 3 => 100,
        4 | 5 => 500,
        _ => 300,
    };
    let fallback_gold = (req.id - first + 1) * cost_per_level;
    let gold = technology_value(ctx, req.id, "gold_consume").unwrap_or(fallback_gold);
    let coins = technology_value(ctx, req.id, "contribution_consume").unwrap_or(fallback_gold / 2);
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::starting(snapshot)?;
    let result = state.write(Some(commander.0), |doc| {
        if matches!(doc.guild_membership, Membership::Unknown) {
            return Err(());
        }
        let liveness = super::guild_profile::member_liveness(doc);
        let joined = matches!(doc.guild_membership, Membership::Joined);
        let previous_ledger = doc.inventory.clone().unwrap_or_default();
        let guild = saved_research(doc);
        if guild
            .technology_levels
            .get(&group)
            .copied()
            .unwrap_or(first)
            != req.id
        {
            return Err(());
        }
        let researched = guild.research_levels.get(&group).copied().unwrap_or(first);
        let needs_liveness = technology_value(ctx, req.id + 1, "need_guild_active")
            .is_some_and(|value| liveness < value);
        let use_public = !joined || researched <= req.id || needs_liveness;
        if use_public && req.id >= public_max(group) {
            return Err(());
        }
        let (gold, coins) = if use_public {
            (gold * 3 / 2, coins * 3 / 2)
        } else {
            (gold, coins)
        };
        let ledger = inventory
            .spend(
                &previous_ledger,
                &[
                    Cost {
                        kind: DropKind::Resource,
                        id: 1,
                        count: u64::from(gold),
                    },
                    Cost {
                        kind: DropKind::Resource,
                        id: 8,
                        count: u64::from(coins),
                    },
                ],
            )
            .map_err(|_| ())?;
        guild.technology_levels.insert(group, req.id + 1);
        doc.inventory = Some(ledger);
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
        let guild = saved_research(doc);
        let (group, first, _) = technology_group(req.id).ok_or(())?;
        if guild.research_levels.get(&group).copied().unwrap_or(first) != req.id {
            return Err(());
        }
        let today = crate::guild::logistics::server_day(now);
        if guild.technology_change_day != today {
            guild.technology_change_day = today;
            guild.technology_changes_today = 0;
        }
        if guild.technology_changes_today >= 1 {
            return Err(());
        }
        guild.technology_changes_today += 1;
        guild.active_technology_id = req.id;
        guild.research_stopped = false;
        Ok(())
    })?;
    if result.is_err() {
        return Some(Sc62021 { result: INVALID }.into());
    }
    Some(Reply::from(Sc62021 { result: 0 }).with_push(62018, &Sc62018 { id: req.id }))
}

pub fn cancel_technology(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: TechnologyCancellation,
) -> Option<TechnologyCancellationResult> {
    let day = crate::guild::logistics::server_day(ctx.clock.unix_seconds());
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if !matches!(doc.guild_membership, Membership::Joined) {
            return Err(());
        }
        let guild = saved_research(doc);
        if request.id == 0
            || guild.active_research() != request.id
            || guild.technology_change_day == day && guild.technology_changes_today > 0
        {
            return Err(());
        }
        let (group, _, _) = technology_group(request.id).ok_or(())?;
        guild.research_levels.insert(group, request.id);
        guild.active_technology_id = 0;
        guild.research_stopped = true;
        guild.technology_change_day = day;
        guild.technology_changes_today = 1;
        Ok(())
    })?;
    Some(TechnologyCancellationResult {
        result: u32::from(result.is_err()),
    })
}

pub fn weekly_task_progress(ctx: &Ctx<'_>, commander: Commander, req: Cs62022) -> Option<Sc62023> {
    let state = ctx.player_state?;
    let (is_joined, progress) = state.read(Some(commander.0), |doc| {
        let progress = doc
            .guild_weekly_technology
            .as_ref()
            .filter(|guild| guild.active_task(ctx.clock.unix_seconds()))
            .map_or(0, |guild| u32::from(guild.weekly_task_claimed));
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
    use super::{
        GuildWeeklyTechnologyState, WeeklyAction, monday_0clock, record_weekly, technology_group,
    };
    use crate::player::document::{Membership, PlayerDocument};
    use prost::Message;

    #[test]
    fn weekly_progress_counts_only_matching_actions_in_the_selected_week() {
        let now = 345_600;
        let mut doc = PlayerDocument {
            guild_membership: Membership::Joined,
            guild_weekly_technology: Some(GuildWeeklyTechnologyState {
                weekly_task_id: 5,
                weekly_task_monday_0clock: monday_0clock(now),
                ..Default::default()
            }),
            ..Default::default()
        };
        record_weekly(&mut doc, now, WeeklyAction::Donation);
        record_weekly(
            &mut doc,
            now,
            WeeklyAction::Battle {
                kills: 5,
                won: false,
            },
        );
        assert_eq!(
            doc.guild_weekly_technology
                .as_ref()
                .unwrap()
                .weekly_task_progress,
            0
        );
        record_weekly(
            &mut doc,
            now,
            WeeklyAction::Battle {
                kills: 1,
                won: true,
            },
        );
        record_weekly(
            &mut doc,
            now + 604_800,
            WeeklyAction::Battle {
                kills: 1,
                won: true,
            },
        );
        let state = doc.guild_weekly_technology.as_ref().unwrap();
        assert_eq!(state.weekly_task_count, 1);
        assert!(!state.weekly_task_claimed);
        assert!(super::claimable_private_task(&doc, 70012, now));
        assert!(!super::claimable_private_task(&doc, 70012, now + 604_800));
        super::record_task_claim(&mut doc, &[70012], now);
        super::record_task_claim(&mut doc, &[70012], now);
        assert_eq!(doc.guild_logistics.as_ref().unwrap().liveness, 5);
        assert!(!super::claimable_private_task(&doc, 70012, now));
        assert!(
            doc.guild_weekly_technology
                .as_ref()
                .unwrap()
                .weekly_task_claimed
        );
    }

    #[test]
    fn monday_boundary_matches_guild_week_reset() {
        assert_eq!(monday_0clock(313_199), 0);
        assert_eq!(monday_0clock(313_200), 313_200);
        assert_eq!(monday_0clock(604_800), 313_200);
    }

    #[test]
    fn guild_technology_ranges_follow_template_groups() {
        assert_eq!(technology_group(1000).map(|value| value.0), Some(1));
        assert_eq!(technology_group(6020).map(|value| value.0), Some(6));
        assert_eq!(technology_group(7000), None);
    }

    #[test]
    fn imported_research_survives_switching_to_another_group() {
        let mut info = crate::proto::Sc60000::default();
        info.guild
            .guild_ex
            .technologys
            .push(crate::proto::GuildTechnology {
                id: 1001,
                state: 1,
                progress: 24,
            });
        let mut doc = PlayerDocument {
            guild_info: Some(info.encode_to_vec()),
            ..Default::default()
        };
        let weekly = super::saved_research(&mut doc);
        weekly.active_technology_id = 2000;
        let rows = weekly.technologies();
        assert_eq!((rows[0].id, rows[0].state, rows[0].progress), (1001, 0, 24));
        assert_eq!((rows[1].id, rows[1].state), (2000, 1));
    }

    #[test]
    fn empty_guild_state_is_valid() {
        assert!(GuildWeeklyTechnologyState::default().valid());
    }
}
