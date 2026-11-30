use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    packet::Packet,
    proto,
};
use serde::{Deserialize, Serialize};

const INITIAL_BOSS_TEMPLATE_ID: u32 = 1;
const INITIAL_BOSS_LEVEL: u32 = 1;
const INITIAL_BOSS_HP: u32 = 50_000;
pub(crate) const SYSTEM_WORLD_BOSS: u32 = 50;
const INITIAL_BOSS_KILL_SYNC_POINTS: u32 = 100;
const VALID_SUPPORT_TYPES: std::ops::RangeInclusive<u32> = 1..=3;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldBossState {
    #[serde(default)]
    pub archives_id: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boss: Option<BossRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_boss: Option<u32>,
    #[serde(default)]
    pub summon_pt: u32,
    #[serde(default)]
    pub summon_pt_old: u32,
    #[serde(default)]
    pub support: [u32; 3],
    #[serde(default)]
    pub auto_fight_finish_time: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_battle: Option<crate::world::boss_activation_and_auto_battle::AutoBattleRecord>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossRecord {
    pub id: u32,
    pub template_id: u32,
    pub level: u32,
    pub hp: u32,
    pub owner: u32,
    pub last_time: u32,
    pub kill_time: u32,
    pub fight_count: u32,
    pub damage: u32,
}

impl WorldBossState {
    pub(crate) fn valid(&self) -> bool {
        self.support.len() == 3
            && (self.archives_id == 0
                || crate::world::boss_activation_and_auto_battle::ARCHIVE_TEMPLATE_IDS
                    .contains(&self.archives_id))
            && self
                .auto_battle
                .as_ref()
                .is_none_or(|battle| battle.valid())
            && self.boss.as_ref().is_none_or(|boss| {
                boss.id != 0
                    && boss.template_id != 0
                    && boss.level != 0
                    && boss.hp <= INITIAL_BOSS_HP
            })
    }

    fn clear_boss(&mut self) {
        self.boss = None;
        self.pending_boss = None;
        self.support = [0; 3];
        self.auto_battle = None;
        self.auto_fight_finish_time = 0;
    }

    fn info(&self) -> Option<proto::WorldbossInfo> {
        self.boss.as_ref().map(|boss| proto::WorldbossInfo {
            id: boss.id,
            template_id: boss.template_id,
            lv: boss.level,
            hp: boss.hp,
            owner: boss.owner,
            last_time: boss.last_time,
            kill_time: boss.kill_time,
            fight_count: boss.fight_count,
            rank_count: u32::from(boss.fight_count > 0),
        })
    }
}

pub(crate) fn begin(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs40001,
) -> Option<proto::Sc40002> {
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.world_boss.as_mut().ok_or(())?;
        let boss = state.boss.as_mut().ok_or(())?;
        if request.data != boss.id
            || boss.hp == 0
            || now >= boss.last_time
            || state.auto_battle.is_some()
            || request.ship_id_list.is_empty()
        {
            return Err(());
        }
        let oil = super::boss_activation_and_auto_battle::oil_cost(ctx, boss.fight_count);
        if oil > 0 {
            let snapshot = ctx.snapshot.ok_or(())?;
            let inventory = Inventory::from_login(
                snapshot.payload(11003).ok_or(())?,
                snapshot.payload(15001).ok_or(())?,
            )
            .ok_or(())?;
            doc.inventory = Some(
                inventory
                    .spend(
                        &doc.inventory.clone().unwrap_or_default(),
                        &[Cost {
                            kind: DropKind::Resource,
                            id: 2,
                            count: u64::from(oil),
                        }],
                    )
                    .map_err(|_| ())?,
            );
        }
        boss.fight_count = boss.fight_count.saturating_add(1);
        state.pending_boss = Some(boss.id);
        Ok(())
    })?;
    Some(proto::Sc40002 {
        result: u32::from(result.is_err()),
        key: Some(now % 10_000),
        drop_performance: Vec::new(),
    })
}

fn apply_manual_damage(state: &mut WorldBossState, id: u32, damage: u32, now: u32) -> Option<()> {
    let boss = state.boss.as_mut()?;
    if state.pending_boss != Some(id)
        || boss.id != id
        || boss.hp == 0
        || now >= boss.last_time
        || state.auto_battle.is_some()
    {
        return None;
    }
    state.pending_boss = None;
    boss.damage = boss.damage.max(damage);
    boss.hp = boss.hp.saturating_sub(damage);
    if boss.hp == 0 {
        boss.kill_time = now;
    }
    Some(())
}

pub(crate) fn finish(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs40003,
) -> Option<crate::network::router::Reply<proto::Sc40004>> {
    let damage = request
        .enemy_info
        .iter()
        .map(|enemy| enemy.damage_taken)
        .max()
        .unwrap_or(0);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.world_boss.as_mut().ok_or(())?;
        apply_manual_damage(state, request.data, damage, ctx.clock.unix_seconds()).ok_or(())?;
        let hp = state.boss.as_ref().map(|boss| boss.hp).ok_or(())?;
        crate::ship::meta_character::record_training(ctx, doc, |rule| {
            u32::from(rule["sub_type"].as_u64() == Some(306))
        });
        Ok::<_, ()>(hp)
    })?;
    let reply = crate::network::router::Reply::from(proto::Sc40004 {
        result: u32::from(result.is_err()),
        mvp: if result.is_ok() {
            request
                .statistics
                .iter()
                .max_by_key(|stat| stat.damage_cause)
                .map_or(0, |stat| stat.ship_id)
        } else {
            0
        },
        ..Default::default()
    });
    Some(match result {
        Ok(hp) => reply.with_push(
            34508,
            &proto::Sc34508 {
                boss_id: request.data,
                hp,
            },
        ),
        Err(_) => reply,
    })
}

pub struct WorldBoss;
impl Packet for WorldBoss {
    const REQUEST: u16 = 34501;
    const RESPONSE: u16 = 34502;
    type Request = proto::Cs34501;
    type Response = proto::Sc34502;
}
pub struct OtherBosses;
impl Packet for OtherBosses {
    const REQUEST: u16 = 34503;
    const RESPONSE: u16 = 34504;
    type Request = proto::Cs34503;
    type Response = proto::Sc34504;
}
pub struct DamageRank;
impl Packet for DamageRank {
    const REQUEST: u16 = 34505;
    const RESPONSE: u16 = 34506;
    type Request = proto::Cs34505;
    type Response = proto::Sc34506;
}
pub struct Support;
impl Packet for Support {
    const REQUEST: u16 = 34509;
    const RESPONSE: u16 = 34510;
    type Request = proto::Cs34509;
    type Response = proto::Sc34510;
}
pub struct SubmitAward;
impl Packet for SubmitAward {
    const REQUEST: u16 = 34511;
    const RESPONSE: u16 = 34512;
    type Request = proto::Cs34511;
    type Response = proto::Sc34512;
}
pub struct Overtime;
impl Packet for Overtime {
    const REQUEST: u16 = 34513;
    const RESPONSE: u16 = 34514;
    type Request = proto::Cs34513;
    type Response = proto::Sc34514;
}
pub struct CheckState;
impl Packet for CheckState {
    const REQUEST: u16 = 34515;
    const RESPONSE: u16 = 34516;
    type Request = proto::Cs34515;
    type Response = proto::Sc34516;
}
pub struct CacheHp;
impl Packet for CacheHp {
    const REQUEST: u16 = 34517;
    const RESPONSE: u16 = 34518;
    type Request = proto::Cs34517;
    type Response = proto::Sc34518;
}

pub struct SwitchArchives;
impl Packet for SwitchArchives {
    const REQUEST: u16 = 34527;
    const RESPONSE: u16 = 34528;
    type Request = proto::Cs34527;
    type Response = proto::Sc34528;
}

pub fn switch_archives(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs34527,
) -> Option<proto::Sc34528> {
    if !crate::world::boss_activation_and_auto_battle::ARCHIVE_TEMPLATE_IDS
        .contains(&request.boss_id)
    {
        return Some(proto::Sc34528 { result: 1 });
    }
    let updated = ctx.player_state?.write(Some(commander.0), |document| {
        let state = document
            .world_boss
            .get_or_insert_with(WorldBossState::default);
        if !state.valid() {
            return Err(());
        }
        state.archives_id = request.boss_id;
        Ok(())
    })?;
    Some(proto::Sc34528 {
        result: u32::from(updated.is_err()),
    })
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs34501,
) -> Option<proto::Sc34502> {
    let now = ctx.clock.unix_seconds();
    let state = ctx
        .player_state?
        .read(Some(commander.0), |document| document.world_boss.clone())?
        .unwrap_or_default();
    if !state.valid() {
        return None;
    }
    let _ = request;
    Some(proto::Sc34502 {
        fight_count: state.boss.as_ref().map_or(0, |boss| boss.fight_count),
        fight_count_update_time: now,
        self_boss: state.info(),
        other_boss: Vec::new(),
        summon_pt: state.summon_pt,
        summon_pt_old: state.summon_pt_old,
        summon_pt_daily_acc: 0,
        summon_pt_old_daily_acc: 0,
        summon_free: 1,
        auto_fight_finish_time: state.auto_fight_finish_time,
        default_boss_id: state.archives_id.max(INITIAL_BOSS_TEMPLATE_ID),
        auto_fight_max_damage: state.boss.as_ref().map_or(0, |boss| boss.damage),
        guild_support: state.support[1],
        friend_support: state.support[0],
        world_support: state.support[2],
        self_boss_lv: state
            .boss
            .as_ref()
            .map_or(INITIAL_BOSS_LEVEL, |boss| boss.level),
    })
}

pub fn other_bosses(
    _ctx: &crate::network::router::Ctx<'_>,
    _commander: crate::network::router::Commander,
    request: proto::Cs34503,
) -> Option<proto::Sc34504> {
    let _ = request.user_id_list;
    Some(proto::Sc34504 {
        boss_list: Vec::new(),
    })
}

pub fn damage_rank(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs34505,
) -> Option<proto::Sc34506> {
    let rank_list = ctx.player_state?.read(Some(commander.0), |document| {
        let state = document.world_boss.as_ref()?;
        let boss = state.boss.as_ref()?;
        (boss.id == request.boss_id && boss.fight_count > 0).then(|| {
            vec![proto::WorldbossRank {
                id: commander.0,
                name: document
                    .commander
                    .as_ref()
                    .and_then(|commander| commander.name.clone())
                    .unwrap_or_else(|| "Commander".into()),
                damage: boss.damage,
            }]
        })
    })?;
    Some(proto::Sc34506 {
        rank_list: rank_list.unwrap_or_default(),
    })
}

pub fn support(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs34509,
) -> Option<proto::Sc34510> {
    if !VALID_SUPPORT_TYPES.contains(&request.r#type) {
        return Some(proto::Sc34510 { result: 1 });
    }
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let state = document.world_boss.as_mut().ok_or(())?;
        if !state.valid() {
            return Err(());
        }
        let boss = state.boss.as_ref().ok_or(())?;
        let deadline = &mut state.support[(request.r#type - 1) as usize];
        if boss.hp == 0 || now >= boss.last_time || now < *deadline {
            return Err(());
        }
        let duration = super::boss_activation_and_auto_battle::gameset_value(
            ctx.gamedata,
            "joint_boss_world_time",
            1800,
        );
        *deadline = now.saturating_add(duration);
        Ok(())
    })?;
    Some(proto::Sc34510 {
        result: u32::from(result.is_err()),
    })
}

pub fn submit_award(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs34511,
) -> Option<proto::Sc34512> {
    let state = ctx.player_state?.write(Some(commander.0), |document| {
        let state = document.world_boss.as_mut().ok_or(())?;
        if !state.valid() {
            return Err(());
        }
        let Some(boss) = state.boss.as_ref() else {
            return Err(());
        };
        if request.boss_id != boss.id || boss.hp != 0 {
            return Err(());
        }
        let reward = proto::Dropinfo {
            r#type: 22,
            id: super::boss_activation_and_auto_battle::meta_group(ctx.gamedata, boss.template_id)
                .ok_or(())?,
            number: INITIAL_BOSS_KILL_SYNC_POINTS,
        };
        let meta = document
            .world_meta
            .get_or_insert_with(crate::world::meta::WorldMetaState::default);
        if !meta.valid() {
            return Err(());
        }
        let points = meta.meta_points.entry(reward.id).or_default();
        *points = points.saturating_add(INITIAL_BOSS_KILL_SYNC_POINTS);
        state.clear_boss();
        Ok(reward)
    })?;
    match state {
        Ok(drop) => Some(proto::Sc34512 {
            result: 0,
            drops: vec![drop],
        }),
        Err(crate::player::store::StoreError::Rejected(())) => Some(proto::Sc34512 {
            result: 1,
            drops: Vec::new(),
        }),
        Err(crate::player::store::StoreError::Persist(_)) => None,
    }
}

pub fn overtime(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs34513,
) -> Option<proto::Sc34514> {
    let _ = request;
    let updated = ctx.player_state?.write(Some(commander.0), |document| {
        let Some(state) = document.world_boss.as_mut() else {
            return Ok(());
        };
        if !state.valid() {
            return Err(());
        }
        state.clear_boss();
        Ok(())
    })?;
    Some(proto::Sc34514 {
        result: u32::from(updated.is_err()),
    })
}

pub fn check_state(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs34515,
) -> Option<proto::Sc34516> {
    let now = ctx.clock.unix_seconds();
    let available = ctx.player_state?.read(Some(commander.0), |document| {
        let state = document.world_boss.as_ref()?;
        let boss = state.boss.as_ref()?;
        Some(
            state.valid()
                && boss.id == request.boss_id
                && request
                    .last_time
                    .is_none_or(|last_time| last_time == boss.last_time)
                && boss.hp > 0
                && now < boss.last_time,
        )
    })?;
    Some(proto::Sc34516 {
        result: u32::from(!available.unwrap_or(false)),
    })
}

pub fn cache_hp(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs34517,
) -> Option<proto::Sc34518> {
    let list = ctx.player_state?.read(Some(commander.0), |document| {
        let Some(state) = document.world_boss.as_ref() else {
            return Vec::new();
        };
        let Some(boss) = state.boss.as_ref() else {
            return Vec::new();
        };
        if !state.valid() || !request.boss_id.contains(&boss.id) {
            return Vec::new();
        }
        vec![proto::WorldbossSimple {
            id: boss.id,
            hp: boss.hp,
            rank_count: u32::from(boss.fight_count > 0),
        }]
    })?;
    Some(proto::Sc34518 { list })
}
