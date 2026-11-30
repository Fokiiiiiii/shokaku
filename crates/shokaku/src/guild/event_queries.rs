use crate::{
    guild::requests::{BOSS_EVENT_ID, BOSS_TOTAL_HP, MISSION_EVENT_ID},
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::Membership,
    proto::{
        Cs61023, Cs61025, Cs61027, Cs61029, EventBoss, RankInfoP61, Sc61024, Sc61026, Sc61028,
        Sc61030,
    },
};

const RESULT_OK: u32 = 0;
const RESULT_INVALID: u32 = 1;

pub struct RefreshMission;
impl Packet for RefreshMission {
    const REQUEST: u16 = 61023;
    const RESPONSE: u16 = 61024;
    type Request = Cs61023;
    type Response = Sc61024;
}

pub struct UpdateNodeAnimation;
impl Packet for UpdateNodeAnimation {
    const REQUEST: u16 = 61025;
    const RESPONSE: u16 = 61026;
    type Request = Cs61025;
    type Response = Sc61026;
    fn valid_payload(payload: &[u8]) -> bool {
        let Some(wire) = crate::wire::WireMessage::parse(payload) else {
            return false;
        };
        wire.repeated(1).all(|field| {
            field.as_bytes().is_some_and(|bytes| {
                crate::wire::has_fields(
                    bytes,
                    <crate::proto::EventPerformance as crate::packet::Required>::REQUIRED,
                )
            })
        })
    }
}

pub struct BossInfo;
impl Packet for BossInfo {
    const REQUEST: u16 = 61027;
    const RESPONSE: u16 = 61028;
    type Request = Cs61027;
    type Response = Sc61028;
}

pub struct BossRank;
impl Packet for BossRank {
    const REQUEST: u16 = 61029;
    const RESPONSE: u16 = 61030;
    type Request = Cs61029;
    type Response = Sc61030;
}

fn active_member(ctx: &Ctx<'_>, commander: Commander) -> Option<bool> {
    ctx.player_state?.read(Some(commander.0), |doc| {
        matches!(doc.guild_membership, Membership::Joined)
            && doc
                .guild_requests
                .as_ref()
                .and_then(|state| state.active_operation(ctx.clock.unix_seconds()))
                .is_some()
    })
}

pub fn refresh_mission(ctx: &Ctx<'_>, commander: Commander, request: Cs61023) -> Option<Sc61024> {
    let now = ctx.clock.unix_seconds();
    let mission = ctx.player_state?.read(Some(commander.0), |doc| {
        if request.event_tid != MISSION_EVENT_ID
            || !matches!(doc.guild_membership, Membership::Joined)
        {
            return None;
        }
        let state = doc.guild_requests.as_ref()?;
        let (mut event, completed) = state.mission_info(state.active_operation(now)?, now);
        if let (Some(event), Some(snapshot)) = (&mut event, ctx.snapshot) {
            super::requests::GuildRequestState::populate_mission_ships(
                event,
                &crate::login::roster::Roster::new(snapshot, ctx.grant, doc),
                commander.0,
            );
        }
        Some((event, completed))
    })?;
    let (event_info, completed_info) = mission.unwrap_or_default();
    Some(Sc61024 {
        result: if event_info.is_some() || completed_info.is_some() {
            RESULT_OK
        } else {
            RESULT_INVALID
        },
        event_info,
        completed_info,
    })
}

pub fn update_node_animation(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs61025,
) -> Option<Sc61026> {
    let active = active_member(ctx, commander)?;
    let valid = active
        && request.perf.len() <= 100
        && request
            .perf
            .iter()
            .all(|perf| perf.event_id == MISSION_EVENT_ID && perf.index <= 100);
    if !valid {
        return Some(Sc61026 {
            result: RESULT_INVALID,
        });
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.guild_requests.get_or_insert_with(Default::default);
        for perf in request.perf {
            state.mission_perfs.insert(perf.event_id, perf.index);
        }
        Ok::<_, ()>(())
    });
    Some(Sc61026 {
        result: if result.is_some_and(|result| result.is_ok()) {
            RESULT_OK
        } else {
            RESULT_INVALID
        },
    })
}

pub fn boss_info(ctx: &Ctx<'_>, commander: Commander, request: Cs61027) -> Option<Sc61028> {
    let damage = ctx.player_state?.read(Some(commander.0), |doc| {
        if request.r#type != 0 || !matches!(doc.guild_membership, Membership::Joined) {
            return None;
        }
        let state = doc.guild_requests.as_ref()?;
        Some(state.boss_damage(state.active_operation(ctx.clock.unix_seconds())?.started_at))
    })?;
    let available = damage.is_some();
    Some(Sc61028 {
        result: if available { RESULT_OK } else { RESULT_INVALID },
        boss_event: EventBoss {
            boss_id: if available { BOSS_EVENT_ID } else { 0 },
            damage: damage.unwrap_or_default(),
            hp: if available { BOSS_TOTAL_HP } else { 0 },
        },
    })
}

pub(crate) fn damage_rank(
    state: &crate::guild::requests::GuildRequestState,
    operation: u32,
) -> Vec<RankInfoP61> {
    rank_rows(state.operation_boss_damage.get(&operation))
}

pub(crate) fn rank_rows(damage: Option<&std::collections::BTreeMap<u32, u32>>) -> Vec<RankInfoP61> {
    let mut list: Vec<_> = damage
        .into_iter()
        .flat_map(|members| members.iter())
        .filter(|(_, damage)| **damage > 0)
        .map(|(&user_id, &damage)| RankInfoP61 { user_id, damage })
        .collect();
    list.sort_by_key(|row| (std::cmp::Reverse(row.damage), row.user_id));
    list
}

pub fn boss_rank(ctx: &Ctx<'_>, commander: Commander, _request: Cs61029) -> Option<Sc61030> {
    let list = ctx.player_state?.read(Some(commander.0), |doc| {
        if !matches!(doc.guild_membership, Membership::Joined) {
            return Vec::new();
        }
        doc.guild_requests
            .as_ref()
            .and_then(|state| {
                state
                    .active_operation(ctx.clock.unix_seconds())
                    .map(|operation| damage_rank(state, operation.started_at))
            })
            .unwrap_or_default()
    })?;
    Some(Sc61030 { list })
}
