use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory, Ledger},
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::document::Membership,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use shokaku_core::proto::{
    CapitalLog as ProtoCapitalLog, Cs62002, Cs62007, Cs62009, Cs62011, Dropinfo, Sc62003, Sc62005,
    Sc62008, Sc62010, Sc62012,
};

const INVALID: u32 = 1;
const DONATIONS_PER_DAY: u32 = 3;
const DONATION_REWARD: u32 = 75;
const SUPPLY_COST: u32 = 3000;
const SUPPLY_DURATION: u32 = 1_209_600;
const SUPPLY_MAX_CLAIMS: u32 = 3;
const SUPPLY_REWARD_RESOURCE: u32 = 8;
const SUPPLY_REWARD_COUNT: u32 = 30;
const INITIAL_CAPITAL: u32 = crate::guild::creation::BASE_CAPITAL;
const LOG_LIMIT: usize = 64;
const DAY: u32 = 86_400;
const JP_OFFSET: u32 = 9 * 3_600;

pub(crate) fn server_day(now: u32) -> u32 {
    ((u64::from(now) + u64::from(JP_OFFSET)) / u64::from(DAY)) as u32
}

pub(crate) fn midnight(now: u32) -> u32 {
    (u64::from(server_day(now)) * u64::from(DAY)).saturating_sub(u64::from(JP_OFFSET)) as u32
}

const CONTRIBUTIONS: [(u32, u32, u32, u32); 20] = [
    (1, 1, 600, 1),
    (1, 2, 200, 1),
    (2, 50001, 20, 2),
    (2, 50002, 10, 2),
    (2, 17001, 20, 2),
    (2, 17011, 20, 2),
    (2, 17021, 20, 2),
    (2, 17031, 20, 2),
    (2, 17041, 20, 2),
    (2, 17002, 10, 2),
    (2, 17012, 10, 2),
    (2, 17022, 10, 2),
    (2, 17032, 10, 2),
    (2, 17042, 10, 2),
    (2, 17003, 5, 2),
    (2, 17013, 5, 2),
    (2, 17023, 5, 2),
    (2, 17033, 5, 2),
    (2, 17043, 5, 2),
    (1, 3, 450, 1),
];

#[derive(Default)]
pub struct DonationRollover(Option<(u32, u32)>);

#[derive(Clone, PartialEq, Message)]
pub struct DonationTasksPush {
    #[prost(uint32, repeated, packed = "false", tag = "1")]
    pub donate_tasks: Vec<u32>,
}

impl DonationRollover {
    pub fn observe(&mut self, commander: Option<u32>, now: u32) -> Option<DonationTasksPush> {
        let day = server_day(now);
        let previous = std::mem::replace(&mut self.0, commander.map(|id| (id, day)));
        let (id, previous_day) = previous?;
        (commander == Some(id) && day > previous_day).then(|| DonationTasksPush {
            donate_tasks: daily_tasks(day),
        })
    }
}

pub struct Donate;
pub struct BuySupply;
pub struct GetSupplyAward;
pub struct CapitalLog;

impl Packet for Donate {
    const REQUEST: u16 = 62002;
    const RESPONSE: u16 = 62003;
    type Request = Cs62002;
    type Response = Sc62003;
}

impl Packet for BuySupply {
    const REQUEST: u16 = 62007;
    const RESPONSE: u16 = 62008;
    type Request = Cs62007;
    type Response = Sc62008;
}

impl Packet for GetSupplyAward {
    const REQUEST: u16 = 62009;
    const RESPONSE: u16 = 62010;
    type Request = Cs62009;
    type Response = Sc62010;
}

impl Packet for CapitalLog {
    const REQUEST: u16 = 62011;
    const RESPONSE: u16 = 62012;
    type Request = Cs62011;
    type Response = Sc62012;
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildLogisticsState {
    #[serde(default)]
    pub donation_rank: crate::guild::contribution_ranking::DonationRank,
    #[serde(default)]
    pub task_rank: crate::guild::contribution_ranking::DonationRank,
    #[serde(default)]
    pub operation_rank: crate::guild::contribution_ranking::DonationRank,
    #[serde(default)]
    pub liveness: u32,
    pub donate_day: u32,
    pub donate_count: u32,
    pub donate_tasks: Vec<u32>,
    pub capital: u32,
    pub capital_initialized: bool,
    pub benefit_finish_time: u32,
    pub last_benefit_finish_time: u32,
    pub supply_claim_day: u32,
    pub supply_claim_count: u32,
    #[serde(default)]
    pub supply_claim_time: u32,
    pub capital_logs: Vec<CapitalLogEntry>,
}

impl GuildLogisticsState {
    pub fn valid(&self) -> bool {
        let tasks_valid = if self.donate_tasks.is_empty() {
            self.donate_day == 0 && self.donate_count == 0
        } else {
            self.donate_tasks.len() == 3 && self.donate_tasks.iter().all(|id| (1..=20).contains(id))
        };
        self.donate_count <= DONATIONS_PER_DAY
            && tasks_valid
            && self.capital_logs.len() <= LOG_LIMIT
            && self.supply_claim_count <= SUPPLY_MAX_CLAIMS
    }

    pub(crate) fn capital(&self) -> u32 {
        if self.capital_initialized {
            self.capital
        } else {
            INITIAL_CAPITAL
        }
    }

    pub(crate) fn clear_guild(&mut self) {
        let Self {
            donate_day,
            donate_count,
            donate_tasks,
            ..
        } = std::mem::take(self);
        self.donate_day = donate_day;
        self.donate_count = donate_count;
        self.donate_tasks = donate_tasks;
    }

    fn available_supply(&self, joined_at: u32, now: u32) -> (u32, u32) {
        if self.benefit_finish_time == 0 {
            return (0, 0);
        }
        let end = self.benefit_finish_time.min(now);
        let joined = midnight(joined_at);
        let start = self
            .benefit_finish_time
            .saturating_sub(SUPPLY_DURATION)
            .max(joined);
        let claimed = self.supply_claim_time;
        let current = if claimed != 0 && claimed >= midnight(start) {
            end.saturating_sub(claimed) / DAY
        } else {
            end.saturating_sub(start)
                .saturating_add(u32::from(end >= start))
                .div_ceil(DAY)
        };
        let previous = if claimed < self.last_benefit_finish_time {
            self.last_benefit_finish_time
                .saturating_sub(if claimed == 0 {
                    joined
                } else {
                    claimed.max(joined)
                })
                .div_ceil(DAY)
        } else {
            0
        };
        (
            (current + previous).min(SUPPLY_MAX_CLAIMS),
            if now >= self.benefit_finish_time {
                end
            } else {
                midnight(now)
            },
        )
    }

    fn initialize_day(&mut self, day: u32) {
        if self.donate_day != day || self.donate_tasks.is_empty() {
            self.donate_day = day;
            self.donate_count = 0;
            self.donate_tasks = daily_tasks(day);
        }
        if !self.capital_initialized {
            self.capital = INITIAL_CAPITAL;
            self.capital_initialized = true;
        }
    }

    fn add_log(
        &mut self,
        member_id: u32,
        name: String,
        event_type: u32,
        target: Option<u32>,
        now: u32,
    ) {
        self.capital_logs.push(CapitalLogEntry {
            member_id,
            name,
            event_type,
            event_target: target.into_iter().collect(),
            time: now,
        });
        if self.capital_logs.len() > LOG_LIMIT {
            self.capital_logs.remove(0);
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapitalLogEntry {
    pub member_id: u32,
    pub name: String,
    pub event_type: u32,
    pub event_target: Vec<u32>,
    pub time: u32,
}

#[derive(Clone, PartialEq, Message)]
struct DonationPush {
    #[prost(uint32, required, tag = "1")]
    id: u32,
    #[prost(uint32, required, tag = "2")]
    user_id: u32,
    #[prost(uint32, required, tag = "3")]
    has_capital: u32,
    #[prost(uint32, required, tag = "4")]
    has_tech_point: u32,
}

pub fn donate(ctx: &Ctx<'_>, commander: Commander, req: Cs62002) -> Option<Reply<Sc62003>> {
    let state = ctx.player_state?;
    let now = ctx.clock.unix_seconds();
    let day = server_day(now);
    let Some(task) = req
        .id
        .checked_sub(1)
        .and_then(|index| CONTRIBUTIONS.get(index as usize))
        .copied()
    else {
        return Some(
            Sc62003 {
                result: INVALID,
                donate_tasks: daily_tasks(day),
            }
            .into(),
        );
    };
    let (kind, item_id, cost, _) = task;
    let snapshot = ctx.snapshot?;
    let base = Inventory::from_login(
        &snapshot.frame(11003)?.payload,
        &snapshot.frame(15001)?.payload,
    )?;
    let result = state.write(Some(commander.0), |doc| {
        let membership = doc.guild_membership;
        let region = doc.region.clone();
        let name = super::guild_profile::commander_name(ctx, doc);
        let guild = doc
            .guild_logistics
            .get_or_insert_with(GuildLogisticsState::default);
        guild.initialize_day(day);
        if guild.donate_count >= DONATIONS_PER_DAY
            || !matches!(membership, Membership::Joined | Membership::NotJoined)
        {
            return Err(());
        }
        let inventory = doc.inventory.get_or_insert_with(Ledger::default);
        let spent = base
            .spend(
                inventory,
                &[Cost {
                    kind: DropKind::from_lua(kind),
                    id: item_id,
                    count: u64::from(cost),
                }],
            )
            .map_err(|_| ())?;
        let rewarded = base
            .grant(
                &spent,
                &[Drop {
                    kind: DropKind::Resource,
                    id: 8,
                    count: u64::from(DONATION_REWARD),
                }],
            )
            .map_err(|_| ())?;
        *inventory = rewarded;
        guild.donate_count += 1;
        if matches!(membership, Membership::Joined) {
            guild.donation_rank.record(now, &region);
            guild.capital = guild.capital.saturating_add(1);
            guild.liveness = guild.liveness.saturating_add(10);
            guild.add_log(commander.0, name, 1, Some(req.id), now);
        }
        let tasks = guild.donate_tasks.clone();
        let joined = matches!(membership, Membership::Joined);
        let research =
            joined && crate::guild::weekly_technology::saved_research(doc).record_donation(ctx);
        crate::guild::weekly_technology::record_weekly(
            doc,
            now,
            crate::guild::weekly_technology::WeeklyAction::Donation,
        );
        Ok((tasks, joined, research))
    })?;
    Some(match result {
        Ok((tasks, joined, research)) => {
            let reply = Reply::from(Sc62003 {
                result: 0,
                donate_tasks: tasks,
            });
            if joined {
                reply.with_push(
                    62019,
                    &DonationPush {
                        id: req.id,
                        user_id: commander.0,
                        has_capital: 1,
                        has_tech_point: u32::from(research),
                    },
                )
            } else {
                reply
            }
        }
        Err(_) => Sc62003 {
            result: INVALID,
            donate_tasks: daily_tasks(day),
        }
        .into(),
    })
}

pub fn buy_supply(ctx: &Ctx<'_>, commander: Commander, req: Cs62007) -> Option<Reply<Sc62008>> {
    let state = ctx.player_state?;
    let now = ctx.clock.unix_seconds();
    let result = state.write(Some(commander.0), |doc| {
        if req.r#type != 0 || !matches!(doc.guild_membership, Membership::Joined) {
            return Err(());
        }
        let name = super::guild_profile::commander_name(ctx, doc);
        let guild = doc
            .guild_logistics
            .get_or_insert_with(GuildLogisticsState::default);
        guild.initialize_day(server_day(now));
        if guild.benefit_finish_time > now || guild.capital < SUPPLY_COST {
            return Err(());
        }
        guild.capital -= SUPPLY_COST;
        guild.last_benefit_finish_time = guild.benefit_finish_time;
        guild.benefit_finish_time = now.saturating_add(SUPPLY_DURATION);
        guild.add_log(commander.0, name, 2, None, now);
        Ok(guild.benefit_finish_time)
    })?;
    let finish_time = result.ok();
    let response = Sc62008 {
        result: if finish_time.is_some() { 0 } else { INVALID },
    };
    let reply = match finish_time {
        Some(finish_time) => Reply::from(response).with_push(
            62005,
            &Sc62005 {
                benefit_finish_time: finish_time,
            },
        ),
        None => Reply::from(response),
    };
    Some(reply)
}

pub fn get_supply_award(ctx: &Ctx<'_>, commander: Commander, req: Cs62009) -> Option<Sc62010> {
    let state = ctx.player_state?;
    let now = ctx.clock.unix_seconds();
    let day = server_day(now);
    let snapshot = ctx.snapshot?;
    let base = Inventory::from_login(
        &snapshot.frame(11003)?.payload,
        &snapshot.frame(15001)?.payload,
    )?;
    let result = state.write(Some(commander.0), |doc| {
        if req.r#type != 0 || !matches!(doc.guild_membership, Membership::Joined) {
            return Err(());
        }
        let inventory = doc.inventory.get_or_insert_with(Ledger::default);
        let guild = doc
            .guild_logistics
            .get_or_insert_with(GuildLogisticsState::default);
        guild.initialize_day(server_day(now));
        if guild.supply_claim_day != day {
            guild.supply_claim_day = day;
            guild.supply_claim_count = 0;
        }
        let joined_at = doc.guild.as_ref().map_or(0, |guild| guild.created_at);
        let (claims, claim_time) = guild.available_supply(joined_at, now);
        if claims == 0 || (guild.supply_claim_count != 0 && guild.supply_claim_time == claim_time) {
            return Err(());
        }
        let drops = [Drop {
            kind: DropKind::Resource,
            id: SUPPLY_REWARD_RESOURCE,
            count: u64::from(SUPPLY_REWARD_COUNT * claims),
        }];
        *inventory = base.grant(inventory, &drops).map_err(|_| ())?;
        guild.supply_claim_count += 1;
        guild.supply_claim_time = claim_time;
        Ok(drops)
    })?;
    let drops = result.ok();
    let (result, drops) = drops.map_or((INVALID, Vec::new()), |drops| (0, drops.to_vec()));
    Some(Sc62010 {
        result,
        drop_list: drops
            .into_iter()
            .map(|drop| Dropinfo {
                r#type: 1,
                id: drop.id,
                number: drop.count as u32,
            })
            .collect(),
    })
}

pub fn capital_log(ctx: &Ctx<'_>, commander: Commander, req: Cs62011) -> Option<Sc62012> {
    let state = ctx.player_state?;
    let logs = state.read(Some(commander.0), |doc| {
        if req.r#type != 0 || !matches!(doc.guild_membership, Membership::Joined) {
            return None;
        }
        Some(
            doc.guild_logistics
                .as_ref()
                .map(|guild| guild.capital_logs.clone())
                .unwrap_or_default(),
        )
    });
    let Some(Some(logs)) = logs else {
        return Some(Sc62012 {
            result: INVALID,
            ..Default::default()
        });
    };
    let mut response = Sc62012 {
        result: 0,
        ..Default::default()
    };
    for row in logs {
        let entry = ProtoCapitalLog {
            member_id: row.member_id,
            name: row.name,
            event_type: row.event_type,
            event_target: row.event_target,
            time: row.time,
        };
        match row.event_type {
            1 => response.inclog.push(entry),
            2..=4 => response.declog.push(entry),
            _ => response.otherlog.push(entry),
        }
    }
    Some(response)
}

pub(crate) fn daily_tasks(day: u32) -> Vec<u32> {
    let start = day.wrapping_mul(7) % 20;
    (0..3).map(|offset| (start + offset) % 20 + 1).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn donation_rollover_emits_candidates_once_per_jp_day_for_the_connected_player() {
        let mut rollover = super::DonationRollover::default();
        let midnight = 11 * 86_400 - 9 * 3_600;
        assert!(rollover.observe(Some(7), midnight - 1).is_none());
        let push = rollover.observe(Some(7), midnight).unwrap();
        assert_eq!(push.donate_tasks, super::daily_tasks(11));
        assert!(rollover.observe(Some(7), midnight + 1).is_none());
        assert!(rollover.observe(None, midnight + 86_400).is_none());
        assert!(rollover.observe(Some(8), midnight + 86_400).is_none());
    }

    use super::{CapitalLogEntry, GuildLogisticsState, daily_tasks};

    #[test]
    fn supply_backlog_is_capped_and_claimable_after_expiration() {
        let mut state = GuildLogisticsState {
            benefit_finish_time: 2_000_000,
            ..Default::default()
        };
        let (count, cursor) = state.available_supply(100_000, 2_000_010);
        assert_eq!(count, 3);
        assert_eq!(cursor, 2_000_000);
        state.supply_claim_time = cursor;
        assert_eq!(state.available_supply(100_000, 2_000_011).0, 0);
        assert_eq!(super::midnight(53_999), 0);
        assert_eq!(super::midnight(54_000), 54_000);
    }

    #[test]
    fn daily_task_set_is_three_valid_rotating_entries() {
        let tasks = daily_tasks(42);
        assert_eq!(tasks.len(), 3);
        assert!(tasks.iter().all(|id| (1..=20).contains(id)));
        assert_ne!(tasks, daily_tasks(43));
    }

    #[test]
    fn capital_log_state_keeps_the_latest_bounded_entries() {
        let mut state = GuildLogisticsState::default();
        for id in 1..=70 {
            state.add_log(id, format!("Admiral {id}"), 1, Some(id), id);
        }
        assert_eq!(state.capital_logs.len(), 64);
        assert_eq!(state.capital_logs.first().unwrap().member_id, 7);
        assert_eq!(state.capital_logs.first().unwrap().name, "Admiral 7");
        assert!(state.valid());
        let _: CapitalLogEntry = state.capital_logs[0].clone();
    }
}
