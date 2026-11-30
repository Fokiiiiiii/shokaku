use crate::{
    inventory::ledger::{Drop, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::{Packet, Required},
    player::document::Membership,
    proto::{
        Bosseventfleet, Cs61013, Cs61015, Cs61017, Cs61019, Dropinfo, Report, ReportNode, Sc61014,
        Sc61016, Sc61018, Sc61020,
    },
};
use prost::Message;
use std::collections::{BTreeMap, BTreeSet};

const RESULT_OK: u32 = 0;
const RESULT_INVALID: u32 = 1;
const BOSS_FLEET_IDS: [u32; 2] = [1, 11];
const MAX_FLEET_SHIPS: usize = 6;
const REPORT_UNLOCKED: u32 = 1;
const REPORT_SUBMITTED: u32 = 2;
pub(crate) const SYSTEM_GUILD: u32 = 5;
const BOSS_STAGE: u32 = 70_001;
const BOSS_OIL: u64 = 10;

pub(crate) fn begin(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: crate::proto::Cs40001,
) -> crate::proto::Sc40002 {
    let now = ctx.clock.unix_seconds();
    let accepted = ctx
        .player_state
        .and_then(|store| {
            store.write(Some(commander.0), |doc| {
                if !matches!(doc.guild_membership, Membership::Joined) || request.data != BOSS_STAGE
                {
                    return Err(());
                }
                let state = doc.guild_requests.as_mut().ok_or(())?;
                let started_at = state.active_operation(now).ok_or(())?.started_at;
                let own_ships = state
                    .boss_fleets
                    .values()
                    .flat_map(|fleet| &fleet.ships)
                    .filter(|ship| ship.user_id == commander.0)
                    .map(|ship| ship.ship_id)
                    .collect::<BTreeSet<_>>();
                if state.joined_operation_at != Some(started_at)
                    && state.mission.is_none()
                    && !state
                        .mission_fleets
                        .contains_key(&crate::guild::requests::MISSION_EVENT_ID)
                    || state.boss_day == Some(crate::guild::logistics::server_day(now))
                    || state.boss_damage(started_at) == crate::guild::requests::BOSS_TOTAL_HP
                    || request.ship_id_list.is_empty()
                    || !request.ship_id_list.iter().all(|id| own_ships.contains(id))
                {
                    return Err(());
                }
                let snapshot = ctx.snapshot.ok_or(())?;
                let inventory = Inventory::from_login(
                    snapshot.payload(11003).ok_or(())?,
                    snapshot.payload(15001).ok_or(())?,
                )
                .ok_or(())?;
                if inventory
                    .effective(&doc.inventory.clone().unwrap_or_default())
                    .balance(DropKind::Resource, 2)
                    < BOSS_OIL
                {
                    return Err(());
                }
                if state.boss_attempt != Some(started_at) {
                    state.member_liveness = state.member_liveness.saturating_add(10);
                }
                state.boss_attempt = Some(started_at);
                Ok(())
            })
        })
        .is_some_and(|result| result.is_ok());
    crate::proto::Sc40002 {
        result: u32::from(!accepted),
        key: accepted.then_some(now % 10_000),
        drop_performance: Vec::new(),
    }
}

pub(crate) fn finish(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: crate::proto::Cs40003,
) -> crate::proto::Sc40004 {
    let now = ctx.clock.unix_seconds();
    let accepted = ctx
        .player_state
        .and_then(|store| {
            store.write(Some(commander.0), |doc| {
                if !matches!(doc.guild_membership, Membership::Joined) || request.data != BOSS_STAGE
                {
                    return Err(());
                }
                let state = doc.guild_requests.as_mut().ok_or(())?;
                let started_at = state.active_operation(now).ok_or(())?.started_at;
                let day = crate::guild::logistics::server_day(now);
                if state.boss_attempt != Some(started_at) || state.boss_day == Some(day) {
                    return Err(());
                }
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
                            &[crate::inventory::ledger::Cost {
                                kind: DropKind::Resource,
                                id: 2,
                                count: BOSS_OIL,
                            }],
                        )
                        .map_err(|_| ())?,
                );
                let damage = request
                    .enemy_info
                    .iter()
                    .map(|enemy| enemy.damage_taken.min(enemy.total_hp))
                    .max()
                    .unwrap_or_else(|| {
                        request
                            .statistics
                            .iter()
                            .chain(&request.otherstatistics)
                            .map(|ship| ship.damage_cause)
                            .fold(0, u32::saturating_add)
                    })
                    .min(
                        crate::guild::requests::BOSS_TOTAL_HP
                            .saturating_sub(state.boss_damage(started_at)),
                    );
                if !state.operation_boss_damage.contains_key(&started_at)
                    && state.operation_boss_damage.len() >= 100
                {
                    state.operation_boss_damage.pop_first();
                }
                for report in &mut state.event_reports {
                    if report.event_type == 2
                        && report.operation_started_at == started_at
                        && report.rank.is_none()
                    {
                        report.rank = Some(
                            state
                                .operation_boss_damage
                                .get(&started_at)
                                .cloned()
                                .unwrap_or_default(),
                        );
                    }
                }
                let saved = state
                    .operation_boss_damage
                    .entry(started_at)
                    .or_default()
                    .entry(commander.0)
                    .or_default();
                *saved = saved.saturating_add(damage);
                state.boss_attempt = None;
                state.boss_day = Some(day);
                state.add_event_report(
                    started_at,
                    crate::guild::requests::BOSS_EVENT_ID,
                    2,
                    state.boss_damage(started_at) == crate::guild::requests::BOSS_TOTAL_HP,
                );
                Ok(damage)
            })
        })
        .and_then(Result::ok);
    crate::proto::Sc40004 {
        result: u32::from(accepted.is_none()),
        drop_info: accepted
            .filter(|damage| *damage != 0)
            .map(|damage| Dropinfo {
                r#type: 1,
                id: 3000,
                number: damage,
            })
            .into_iter()
            .collect(),
        ..Default::default()
    }
}

pub struct BossFleets;
impl Packet for BossFleets {
    const REQUEST: u16 = 61013;
    const RESPONSE: u16 = 61014;
    type Request = Cs61013;
    type Response = Sc61014;

    fn valid_payload(payload: &[u8]) -> bool {
        let Some(wire) = crate::wire::WireMessage::parse(payload) else {
            return false;
        };
        wire.repeated(1).all(|value| {
            value.as_bytes().is_some_and(|bytes| {
                crate::wire::has_fields(bytes, Bosseventfleet::REQUIRED)
                    && crate::wire::WireMessage::parse(bytes).is_some_and(|fleet| {
                        fleet.repeated(2).all(|ship| {
                            ship.as_bytes().is_some_and(|ship| {
                                crate::wire::has_fields(
                                    ship,
                                    <crate::proto::TeamCell as crate::packet::Required>::REQUIRED,
                                )
                            })
                        }) && fleet.repeated(3).all(|commander| {
                            commander.as_bytes().is_some_and(|commander| {
                                crate::wire::has_fields(
                                    commander,
                                    <crate::proto::Commandersinfo as crate::packet::Required>::REQUIRED,
                                )
                            })
                        })
                    })
            })
        })
    }
}

pub struct OperationState;
impl Packet for OperationState {
    const REQUEST: u16 = 61015;
    const RESPONSE: u16 = 61016;
    type Request = Cs61015;
    type Response = Sc61016;
}

pub struct Reports;
impl Packet for Reports {
    const REQUEST: u16 = 61017;
    const RESPONSE: u16 = 61018;
    type Request = Cs61017;
    type Response = Sc61018;
}

pub struct SubmitReports;
impl Packet for SubmitReports {
    const REQUEST: u16 = 61019;
    const RESPONSE: u16 = 61020;
    type Request = Cs61019;
    type Response = Sc61020;
}

pub fn boss_fleets(ctx: &Ctx<'_>, commander: Commander, request: Cs61013) -> Option<Sc61014> {
    let membership = ctx.player_state?.read(Some(commander.0), |doc| {
        matches!(doc.guild_membership, Membership::Joined)
    })?;
    let profile = crate::proto::Sc11003::decode(ctx.snapshot?.payload(11003)?).ok()?;
    let snapshot = ctx.snapshot?;
    let owned_ids = ctx.player_state?.read(Some(commander.0), |doc| {
        crate::login::roster::Roster::new(snapshot, ctx.grant, doc)
            .owned_ids()
            .clone()
    })?;
    let fleets = request
        .fleet
        .into_iter()
        .map(|fleet| (fleet.fleet_id, fleet))
        .collect::<Vec<_>>();
    let valid = membership
        && fleets.len() <= BOSS_FLEET_IDS.len()
        && fleets.iter().all(|(fleet_id, fleet)| {
            BOSS_FLEET_IDS.contains(fleet_id)
                && fleet.ships.len() <= MAX_FLEET_SHIPS
                && fleet.commanders.len() <= 2
                && fleet.ships.iter().all(|ship| {
                    ship.user_id != 0
                        && ship.ship_id != 0
                        && (ship.user_id != profile.id || owned_ids.contains(&ship.ship_id))
                })
                && fleet
                    .ships
                    .iter()
                    .map(|ship| (ship.user_id, ship.ship_id))
                    .collect::<BTreeSet<_>>()
                    .len()
                    == fleet.ships.len()
                && fleet
                    .commanders
                    .iter()
                    .all(|commander| (1..=2).contains(&commander.pos) && commander.id != 0)
                && fleet
                    .commanders
                    .iter()
                    .map(|commander| commander.pos)
                    .collect::<BTreeSet<_>>()
                    .len()
                    == fleet.commanders.len()
        })
        && fleets
            .iter()
            .map(|(fleet_id, _)| *fleet_id)
            .collect::<BTreeSet<_>>()
            .len()
            == fleets.len();
    if !valid {
        return Some(Sc61014 {
            result: RESULT_INVALID,
        });
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.guild_requests.get_or_insert_with(Default::default);
        for (fleet_id, fleet) in fleets {
            state.boss_fleets.insert(
                fleet_id,
                crate::guild::requests::BossEventFleetState {
                    fleet_id,
                    ships: fleet
                        .ships
                        .into_iter()
                        .map(|ship| crate::guild::requests::BossEventShipState {
                            user_id: ship.user_id,
                            ship_id: ship.ship_id,
                        })
                        .collect(),
                    commanders: fleet
                        .commanders
                        .into_iter()
                        .map(
                            |commander| crate::guild::requests::BossEventCommanderState {
                                pos: commander.pos,
                                id: commander.id,
                            },
                        )
                        .collect(),
                },
            );
        }
        Ok::<_, ()>(())
    });
    Some(Sc61014 {
        result: if result.is_some_and(|result| result.is_ok()) {
            RESULT_OK
        } else {
            RESULT_INVALID
        },
    })
}

pub fn operation_state(
    _ctx: &Ctx<'_>,
    _commander: Commander,
    _request: Cs61015,
) -> Option<Sc61016> {
    Some(Sc61016 { result: RESULT_OK })
}

pub fn reports(ctx: &Ctx<'_>, commander: Commander, request: Cs61017) -> Option<Sc61018> {
    let now = ctx.clock.unix_seconds();
    let player = ctx.player_state?;
    let completed = player.read(Some(commander.0), |doc| {
        if !matches!(doc.guild_membership, Membership::Joined) {
            return None;
        }
        let state = doc.guild_requests.as_ref()?;
        let operation = state.operations.as_ref()?;
        let id = crate::guild::requests::MISSION_EVENT_ID;
        (state.mission_info(operation, now).1.is_some()
            && !state.event_reports.iter().any(|report| {
                report.operation_started_at == operation.started_at && report.event_id == id
            }))
        .then_some(operation.started_at)
    })?;
    if let Some(operation) = completed {
        player
            .write(Some(commander.0), |doc| {
                if matches!(doc.guild_membership, Membership::Joined)
                    && let Some(state) = doc.guild_requests.as_mut()
                    && state
                        .operations
                        .as_ref()
                        .is_some_and(|op| op.started_at == operation)
                {
                    state.add_event_report(
                        operation,
                        crate::guild::requests::MISSION_EVENT_ID,
                        1,
                        true,
                    );
                }
                Ok::<_, ()>(())
            })?
            .ok()?;
    }
    let reports = player.read(Some(commander.0), |doc| {
        doc.guild_requests
            .as_ref()
            .filter(|_| matches!(doc.guild_membership, Membership::Joined))
            .into_iter()
            .flat_map(|state| state.event_reports.iter())
            .filter(|report| report.id > request.index)
            .map(|report| Report {
                id: report.id,
                event_id: report.event_id,
                event_type: report.event_type,
                score: report.score,
                nodes: report
                    .nodes
                    .iter()
                    .map(|node| ReportNode {
                        id: node.id,
                        status: node.status,
                    })
                    .collect(),
                status: report.status,
            })
            .collect()
    })?;
    Some(Sc61018 { reports })
}

pub fn submit_reports(ctx: &Ctx<'_>, commander: Commander, request: Cs61019) -> Option<Sc61020> {
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    if request.ids.is_empty()
        || request.ids.iter().copied().collect::<BTreeSet<_>>().len() != request.ids.len()
    {
        return Some(Sc61020 {
            result: RESULT_INVALID,
            drop_list: Vec::new(),
        });
    }
    let mut awarded = BTreeMap::<(u32, u32), u32>::new();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if !matches!(doc.guild_membership, Membership::Joined) {
            return Err(());
        }
        let state = doc.guild_requests.as_mut().ok_or(())?;
        let selected = request
            .ids
            .iter()
            .map(|id| {
                state
                    .event_reports
                    .iter()
                    .position(|report| report.id == *id && report.status == REPORT_UNLOCKED)
                    .ok_or(())
            })
            .collect::<Result<Vec<_>, _>>()?;
        let drops = selected
            .iter()
            .flat_map(|index| state.event_reports[*index].drops.iter())
            .map(|drop| {
                Ok(Drop {
                    kind: match drop.kind {
                        1 => DropKind::Resource,
                        2 => DropKind::Item,
                        _ => return Err(()),
                    },
                    id: drop.id,
                    count: u64::from(drop.count),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let ledger = inventory
            .grant(&doc.inventory.clone().unwrap_or_default(), &drops)
            .map_err(|_| ())?;
        doc.inventory = Some(ledger);
        for index in selected {
            state.event_reports[index].status = REPORT_SUBMITTED;
        }
        for drop in drops {
            let key = (
                match drop.kind {
                    DropKind::Resource => 1,
                    DropKind::Item => 2,
                    DropKind::Unsupported(_) => return Err(()),
                },
                drop.id,
            );
            let count = awarded.entry(key).or_default();
            *count = count
                .checked_add(u32::try_from(drop.count).map_err(|_| ())?)
                .ok_or(())?;
        }
        Ok::<_, ()>(())
    });
    let success = result.is_some_and(|result| result.is_ok());
    Some(Sc61020 {
        result: if success { RESULT_OK } else { RESULT_INVALID },
        drop_list: if success {
            awarded
                .into_iter()
                .map(|((kind, id), number)| Dropinfo {
                    r#type: kind,
                    id,
                    number,
                })
                .collect()
        } else {
            Vec::new()
        },
    })
}
