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
    let owned_ids =
        crate::login::roster::Roster::new(ctx.snapshot?, ctx.grant, &Default::default())
            .owned_ids()
            .clone();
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
    let reports = ctx.player_state?.read(Some(commander.0), |doc| {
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
