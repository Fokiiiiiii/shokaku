use crate::{packet::Packet, proto};
use prost::Message;
use serde::{Deserialize, Serialize};

pub(crate) const ARCHIVE_TEMPLATE_IDS: std::ops::RangeInclusive<u32> = 1..=18;
const CURRENT_TEMPLATE_IDS: std::ops::RangeInclusive<u32> = 19..=23;
const ARCHIVE_SUMMON_COST: u32 = 100;
const CURRENT_SUMMON_COST: u32 = 100;
const BOSS_HP: u32 = 50_000;
const AUTO_BATTLE_SECONDS: u32 = 900;
const AUTO_BATTLE_OIL_COSTS: [u32; 18] =
    [0, 40, 20, 20, 10, 10, 10, 10, 10, 5, 5, 5, 5, 5, 5, 5, 5, 1];

pub(super) fn oil_cost(ctx: &crate::network::router::Ctx<'_>, previous: u32) -> u32 {
    let index = previous as usize;
    ctx.gamedata
        .and_then(|data| data.gameset("joint_boss_oil_consume"))
        .and_then(|row| row.description.as_ref())
        .and_then(|row| row.as_array())
        .and_then(|rows| rows.get(index).or_else(|| rows.last()))
        .and_then(|value| value.as_u64())
        .map_or_else(
            || AUTO_BATTLE_OIL_COSTS[index.min(AUTO_BATTLE_OIL_COSTS.len() - 1)],
            |cost| cost as u32,
        )
}

pub(super) fn current_template(ctx: &crate::network::router::Ctx<'_>) -> Option<u32> {
    let now = ctx.clock.unix_seconds();
    let anchor = crate::island::shop::anchor(ctx.snapshot.map_or("JP", |s| s.region().code()));
    ctx.gamedata?
        .world_configs("world_joint_boss_template")
        .filter_map(|(id, row)| {
            let start = crate::island::config::timestamp(row["state"].get(0)?.clone(), anchor)?;
            let end = crate::island::config::timestamp(row["state"].get(1)?.clone(), anchor)?;
            (start <= now && now <= end).then_some(id)
        })
        .max()
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AutoBattleRecord {
    pub boss_id: u32,
    pub count: u32,
    pub damage: u32,
    pub oil: u32,
}

impl AutoBattleRecord {
    pub(crate) fn valid(&self) -> bool {
        self.boss_id != 0 && self.count != 0 && self.damage != 0
    }
}

pub struct OtherFormation;
impl Packet for OtherFormation {
    const REQUEST: u16 = 34519;
    const RESPONSE: u16 = 34520;
    type Request = proto::Cs34519;
    type Response = proto::Sc34520;
}

pub struct Activate;
impl Packet for Activate {
    const REQUEST: u16 = 34521;
    const RESPONSE: u16 = 34522;
    type Request = proto::Cs34521;
    type Response = proto::Sc34522;
}

pub struct AutoBattle;
impl Packet for AutoBattle {
    const REQUEST: u16 = 34523;
    const RESPONSE: u16 = 34524;
    type Request = proto::Cs34523;
    type Response = proto::Sc34524;
}

pub struct StopAutoBattle;
impl Packet for StopAutoBattle {
    const REQUEST: u16 = 34525;
    const RESPONSE: u16 = 34526;
    type Request = proto::Cs34525;
    type Response = proto::Sc34526;
}

pub fn other_formation(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs34519,
) -> Option<proto::Sc34520> {
    let ships = ctx.player_state?.read(Some(commander.0), |document| {
        let boss = document
            .world_boss
            .as_ref()
            .and_then(|state| state.boss.as_ref())?;
        if boss.id != request.boss_id || boss.owner != request.user_id {
            return None;
        }
        let snapshot = ctx.snapshot?;
        Some(
            [12001, 12010]
                .into_iter()
                .filter_map(|packet_id| snapshot.frame(packet_id))
                .flat_map(|frame| {
                    crate::wire::WireMessage::parse(&frame.payload)
                        .into_iter()
                        .flat_map(|message| {
                            message
                                .repeated(1)
                                .filter_map(|value| value.as_bytes())
                                .filter_map(|bytes| proto::Shipinfo::decode(bytes).ok())
                                .collect::<Vec<_>>()
                        })
                })
                .collect(),
        )
    })?;
    Some(match ships {
        Some(ship_list) => proto::Sc34520 {
            result: 0,
            ship_list,
        },
        None => proto::Sc34520 {
            result: 1,
            ship_list: Vec::new(),
        },
    })
}

pub fn activate(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs34521,
) -> Option<proto::Sc34522> {
    let archived = ARCHIVE_TEMPLATE_IDS.contains(&request.template_id);
    let current = current_template(ctx).map_or_else(
        || {
            ctx.gamedata.is_none_or(|data| {
                data.world_configs("world_joint_boss_template")
                    .next()
                    .is_none()
            }) && CURRENT_TEMPLATE_IDS.contains(&request.template_id)
        },
        |id| id == request.template_id,
    );
    if !archived && !current {
        return Some(proto::Sc34522 {
            result: 1,
            boss: None,
        });
    }
    let now = ctx.clock.unix_seconds();
    let updated = ctx.player_state?.write(Some(commander.0), |document| {
        let state = document
            .world_boss
            .get_or_insert_with(crate::world::boss::WorldBossState::default);
        if !state.valid()
            || (archived && state.summon_pt_old < ARCHIVE_SUMMON_COST)
            || (current && state.summon_pt < CURRENT_SUMMON_COST)
        {
            return Err(());
        }
        if archived {
            state.summon_pt_old -= ARCHIVE_SUMMON_COST;
        } else {
            state.summon_pt -= CURRENT_SUMMON_COST;
        }
        state.boss = Some(crate::world::boss::BossRecord {
            id: commander.0.max(1),
            template_id: request.template_id,
            level: 1,
            hp: BOSS_HP,
            owner: commander.0,
            last_time: now.saturating_add(86_400),
            kill_time: 0,
            fight_count: 0,
            damage: 0,
        });
        state.pending_boss = None;
        state.support = [0; 3];
        state.auto_fight_finish_time = 0;
        state.auto_battle = None;
        let boss = state.boss.as_ref().map(|boss| proto::WorldbossInfo {
            id: boss.id,
            template_id: boss.template_id,
            lv: boss.level,
            hp: boss.hp,
            owner: boss.owner,
            last_time: boss.last_time,
            kill_time: boss.kill_time,
            fight_count: boss.fight_count,
            rank_count: 0,
        });
        crate::ship::meta_character::record_training(ctx, document, |rule| {
            u32::from(rule["sub_type"].as_u64() == Some(305))
        });
        Ok(boss)
    })?;
    match updated {
        Ok(boss) => Some(proto::Sc34522 { result: 0, boss }),
        Err(crate::player::store::StoreError::Rejected(())) => Some(proto::Sc34522 {
            result: 1,
            boss: None,
        }),
        Err(crate::player::store::StoreError::Persist(_)) => None,
    }
}

pub fn auto_battle(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs34523,
) -> Option<proto::Sc34524> {
    let now = ctx.clock.unix_seconds();
    let updated = ctx.player_state?.write(Some(commander.0), |document| {
        let state = document.world_boss.as_mut().ok_or(())?;
        if !state.valid() || state.auto_battle.is_some() {
            return Err(());
        }
        let boss = state.boss.as_ref().ok_or(())?;
        if boss.id != request.boss_id || boss.hp == 0 || boss.fight_count == 0 || boss.damage == 0 {
            return Err(());
        }
        let count = boss.hp.div_ceil(boss.damage);
        let damage = boss.hp;
        let oil = (0..count)
            .map(|index| {
                AUTO_BATTLE_OIL_COSTS[(boss.fight_count as usize + index as usize)
                    .min(AUTO_BATTLE_OIL_COSTS.len() - 1)]
            })
            .sum();
        state.auto_fight_finish_time = now.saturating_add(AUTO_BATTLE_SECONDS);
        state.auto_battle = Some(AutoBattleRecord {
            boss_id: boss.id,
            count,
            damage,
            oil,
        });
        Ok(state.auto_fight_finish_time)
    })?;
    match updated {
        Ok(auto_fight_finish_time) => Some(proto::Sc34524 {
            result: 0,
            auto_fight_finish_time,
        }),
        Err(crate::player::store::StoreError::Rejected(())) => Some(proto::Sc34524 {
            result: 1,
            auto_fight_finish_time: 0,
        }),
        Err(crate::player::store::StoreError::Persist(_)) => None,
    }
}

pub fn stop_auto_battle(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs34525,
) -> Option<proto::Sc34526> {
    let now = ctx.clock.unix_seconds();
    let updated = ctx.player_state?.write(Some(commander.0), |document| {
        let state = document.world_boss.as_mut().ok_or(())?;
        if !state.valid() {
            return Err(());
        }
        let Some(boss) = state.boss.as_mut() else {
            return Err(());
        };
        if boss.id != request.boss_id {
            return Err(());
        }
        let Some(auto_battle) = state.auto_battle.take() else {
            state.auto_fight_finish_time = 0;
            return Ok(proto::Sc34526 {
                result: 0,
                count: 0,
                damage: 0,
                oil: 0,
            });
        };
        if auto_battle.boss_id != boss.id {
            return Err(());
        }
        let completed = now >= state.auto_fight_finish_time;
        if completed {
            boss.hp = boss.hp.saturating_sub(auto_battle.damage);
            boss.fight_count = boss.fight_count.saturating_add(auto_battle.count);
            if boss.hp == 0 {
                boss.kill_time = now;
            }
        }
        state.auto_fight_finish_time = 0;
        Ok(proto::Sc34526 {
            result: 0,
            count: if completed { auto_battle.count } else { 0 },
            damage: if completed { auto_battle.damage } else { 0 },
            oil: if completed { auto_battle.oil } else { 0 },
        })
    })?;
    match updated {
        Ok(response) => Some(response),
        Err(crate::player::store::StoreError::Rejected(())) => Some(proto::Sc34526 {
            result: 1,
            count: 0,
            damage: 0,
            oil: 0,
        }),
        Err(crate::player::store::StoreError::Persist(_)) => None,
    }
}
