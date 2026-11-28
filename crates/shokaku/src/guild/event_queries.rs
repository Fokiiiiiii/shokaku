use crate::{
    guild::requests::{BOSS_EVENT_ID, BOSS_TOTAL_HP, MISSION_EVENT_ID},
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::Membership,
    proto::{
        Cs61023, Cs61025, Cs61027, Cs61029, EventBase, EventBoss, PersonShipInPage, RankInfoP61,
        Sc61024, Sc61026, Sc61028, Sc61030,
    },
};

const RESULT_OK: u32 = 0;
const RESULT_INVALID: u32 = 1;
const MISSION_DURATION_SECONDS: u32 = 3_600;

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
                .and_then(|state| state.operations.as_ref())
                .is_some_and(|operation| operation.chapter_id != 0)
    })
}

pub fn refresh_mission(ctx: &Ctx<'_>, commander: Commander, request: Cs61023) -> Option<Sc61024> {
    if request.event_tid != MISSION_EVENT_ID || !active_member(ctx, commander)? {
        return Some(Sc61024 {
            result: RESULT_INVALID,
            event_info: None,
            completed_info: None,
        });
    }
    let now = ctx.clock.unix_seconds();
    let ships = ctx.player_state?.read(Some(commander.0), |doc| {
        doc.guild_requests
            .as_ref()
            .and_then(|state| state.mission_fleets.get(&MISSION_EVENT_ID))
            .cloned()
            .unwrap_or_default()
    })?;
    Some(Sc61024 {
        result: RESULT_OK,
        event_info: Some(EventBase {
            event_id: MISSION_EVENT_ID,
            position: 1,
            start_time: now,
            complete_time: now.saturating_add(MISSION_DURATION_SECONDS),
            shipinevent: Vec::new(),
            attr_acc_list: Vec::new(),
            attr_count_list: Vec::new(),
            eventnodes: Vec::new(),
            efficiency: 0,
            personship: if ships.is_empty() {
                Vec::new()
            } else {
                vec![PersonShipInPage {
                    page_id: 1,
                    ship_ids: ships,
                }]
            },
        }),
        completed_info: None,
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
    let active = active_member(ctx, commander)?;
    let available = active && request.r#type == 0;
    Some(Sc61028 {
        result: if available { RESULT_OK } else { RESULT_INVALID },
        boss_event: EventBoss {
            boss_id: if available { BOSS_EVENT_ID } else { 0 },
            damage: 0,
            hp: if available { BOSS_TOTAL_HP } else { 0 },
        },
    })
}

pub(crate) fn damage_rank(
    state: &crate::guild::requests::GuildRequestState,
    operation: u32,
) -> Vec<RankInfoP61> {
    let mut list: Vec<_> = state
        .operation_boss_damage
        .get(&operation)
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
                    .operations
                    .as_ref()
                    .map(|operation| damage_rank(state, operation.started_at))
            })
            .unwrap_or_default()
    })?;
    Some(Sc61030 { list })
}
