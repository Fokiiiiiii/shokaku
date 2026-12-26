use crate::{
    login::roster::Roster,
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::Membership,
    proto::{
        Bosseventfleet, Commandersinfo, Cs50111, Cs50113, Cs61001, Cs61003, Cs61005, Cs61007,
        Cs61009, Cs61011, CurrentOperation, EventBase, EventBaseCompleted, EventBoss,
        EventPerformance, FriendInfo, Keyvalue, PersonShipInPage, PlayerInfo, Sc11003, Sc50000,
        Sc50112, Sc50114, Sc61002, Sc61004, Sc61006, Sc61008, Sc61010, Sc61012, ShipidPosInfo,
        Shipinfo, TeamCell, TeamChunk,
    },
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const RESULT_OK: u32 = 0;
const RESULT_INVALID: u32 = 1;
const INFORM_LEVEL: u32 = 20;
const INFORM_MAX_INFO_BYTES: usize = 256;
const INFORM_MAX_CONTENT_BYTES: usize = 2048;
const MAX_INFORM_RECORDS: usize = 100;
const MAX_ASSAULT_FLEET_POSITIONS: u32 = 2;
const ASSAULT_FLEET_POSITION_COOLDOWN_SECONDS: u32 = 1_800;
const SIMULATED_GUILD_LEVEL: u32 = 7;
const INITIAL_GUILD_CAPITAL: u32 = 20_000;
pub(crate) const MISSION_EVENT_ID: u32 = 1_001;
pub(crate) const BOSS_EVENT_ID: u32 = 90_001;
pub(crate) const BOSS_TOTAL_HP: u32 = 100_000;
const MAX_MISSION_SHIPS: usize = 6;
const MAX_MISSION_FLEETS: usize = 4;
const MISSION_DURATION: u32 = 3_600;
const OPERATION_DURATION: u32 = 5_184_000;
const OPERATION_CONFIG: &[(u32, u32, u32)] =
    &[(1, 1, 1_000), (2, 3, 2_000), (3, 5, 3_000), (4, 7, 5_000)];

pub struct Inform;
impl Packet for Inform {
    const REQUEST: u16 = 50111;
    const RESPONSE: u16 = 50112;
    type Request = Cs50111;
    type Response = Sc50112;
}

pub struct ThemeAuthor;
impl Packet for ThemeAuthor {
    const REQUEST: u16 = 50113;
    const RESPONSE: u16 = 50114;
    type Request = Cs50113;
    type Response = Sc50114;
}

pub struct ActivateOperation;
impl Packet for ActivateOperation {
    const REQUEST: u16 = 61001;
    const RESPONSE: u16 = 61002;
    type Request = Cs61001;
    type Response = Sc61002;
}

pub struct AssaultFleet;
impl Packet for AssaultFleet {
    const REQUEST: u16 = 61003;
    const RESPONSE: u16 = 61004;
    type Request = Cs61003;
    type Response = Sc61004;
    fn valid_payload(payload: &[u8]) -> bool {
        let Some(wire) = crate::wire::WireMessage::parse(payload) else {
            return false;
        };
        wire.repeated(1).all(|field| {
            field.as_bytes().is_some_and(|bytes| {
                crate::wire::has_fields(
                    bytes,
                    <crate::proto::ShipidPos as crate::packet::Required>::REQUIRED,
                )
            })
        })
    }
}

pub struct ActivationEvent;
impl Packet for ActivationEvent {
    const REQUEST: u16 = 61005;
    const RESPONSE: u16 = 61006;
    type Request = Cs61005;
    type Response = Sc61006;
}

pub struct JoinMission;
impl Packet for JoinMission {
    const REQUEST: u16 = 61007;
    const RESPONSE: u16 = 61008;
    type Request = Cs61007;
    type Response = Sc61008;
}

pub struct MyAssaultFleet;
impl Packet for MyAssaultFleet {
    const REQUEST: u16 = 61009;
    const RESPONSE: u16 = 61010;
    type Request = Cs61009;
    type Response = Sc61010;
}

pub struct GetAssaultFleet;
impl Packet for GetAssaultFleet {
    const REQUEST: u16 = 61011;
    const RESPONSE: u16 = 61012;
    type Request = Cs61011;
    type Response = Sc61012;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildRequestState {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reports: Vec<InformRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operations: Option<GuildOperationState>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub assault_fleet: BTreeMap<u32, AssaultFleetPosition>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub mission_fleets: BTreeMap<u32, Vec<u32>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub mission_perfs: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub boss_fleets: BTreeMap<u32, BossEventFleetState>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub event_reports: Vec<GuildEventReportState>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub operation_boss_damage: BTreeMap<u32, BTreeMap<u32, u32>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recommended_assault_ships: Vec<RecommendedAssaultShip>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joined_operation_at: Option<u32>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub member_liveness: u32,
    #[serde(default)]
    pub mission: Option<MissionDispatch>,
    #[serde(default)]
    pub boss_attempt: Option<u32>,
    #[serde(default)]
    pub boss_day: Option<u32>,
}

impl GuildRequestState {
    pub fn valid(&self) -> bool {
        self.reports.len() <= MAX_INFORM_RECORDS
            && self.reports.iter().all(|record| {
                record.target_id != 0
                    && valid_text(&record.category, INFORM_MAX_INFO_BYTES)
                    && valid_text(&record.content, INFORM_MAX_CONTENT_BYTES)
            })
            && self.operations.as_ref().is_none_or(|operation| {
                OPERATION_CONFIG
                    .iter()
                    .any(|entry| entry.0 == operation.chapter_id)
                    && operation.active_event_count > 0
            })
            && self.assault_fleet.len() <= MAX_ASSAULT_FLEET_POSITIONS as usize
            && self
                .assault_fleet
                .keys()
                .all(|position| (1..=MAX_ASSAULT_FLEET_POSITIONS).contains(position))
            && self.mission_fleets.len() <= 1
            && self.mission_fleets.iter().all(|(event_id, ships)| {
                *event_id == MISSION_EVENT_ID
                    && !ships.is_empty()
                    && ships.len() <= MAX_MISSION_SHIPS
                    && ships.iter().all(|ship_id| *ship_id != 0)
                    && ships.iter().copied().collect::<BTreeSet<_>>().len() == ships.len()
            })
            && self.mission_perfs.len() <= 100
            && self
                .mission_perfs
                .keys()
                .all(|event_id| *event_id == MISSION_EVENT_ID)
            && self.boss_fleets.len() <= 2
            && self.boss_fleets.iter().all(|(fleet_id, fleet)| {
                *fleet_id == fleet.fleet_id
                    && matches!(fleet.fleet_id, 1 | 11)
                    && fleet.ships.len() <= MAX_MISSION_SHIPS
                    && fleet.commanders.len() <= 2
                    && fleet
                        .ships
                        .iter()
                        .all(|ship| ship.user_id != 0 && ship.ship_id != 0)
                    && fleet
                        .commanders
                        .iter()
                        .all(|commander| (1..=2).contains(&commander.pos) && commander.id != 0)
            })
            && self.operation_boss_damage.len() <= MAX_EVENT_REPORTS
            && self
                .operation_boss_damage
                .values()
                .all(|members| members.len() <= 100 && members.keys().all(|id| *id != 0))
            && self.event_reports.len() <= MAX_EVENT_REPORTS
            && self
                .event_reports
                .iter()
                .map(|report| report.id)
                .collect::<BTreeSet<_>>()
                .len()
                == self.event_reports.len()
            && self.event_reports.iter().all(GuildEventReportState::valid)
            && self.recommended_assault_ships.len() <= 9
            && self
                .recommended_assault_ships
                .iter()
                .all(|ship| ship.user_id != 0 && ship.ship_id != 0)
            && self
                .recommended_assault_ships
                .iter()
                .map(|ship| (ship.user_id, ship.ship_id))
                .collect::<BTreeSet<_>>()
                .len()
                == self.recommended_assault_ships.len()
    }
}

const MAX_EVENT_REPORTS: usize = 100;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MissionDispatch {
    started_at: u32,
    complete_at: u32,
    formation_at: u32,
    fleets: Vec<Vec<u32>>,
}

impl GuildRequestState {
    pub(crate) fn active_operation(&self, now: u32) -> Option<&GuildOperationState> {
        self.operations.as_ref().filter(|op| {
            op.chapter_id != 0 && now < op.started_at.saturating_add(OPERATION_DURATION)
        })
    }

    fn dispatch(&self, operation: &GuildOperationState) -> Option<MissionDispatch> {
        self.mission.clone().or_else(|| {
            let ships = self.mission_fleets.get(&MISSION_EVENT_ID)?;
            Some(MissionDispatch {
                started_at: operation.started_at,
                complete_at: operation.started_at.saturating_add(MISSION_DURATION),
                formation_at: operation.started_at,
                fleets: vec![ships.clone()],
            })
        })
    }

    pub(crate) fn mission_info(
        &self,
        operation: &GuildOperationState,
        now: u32,
    ) -> (Option<EventBase>, Option<EventBaseCompleted>) {
        let dispatch = self.dispatch(operation);
        if dispatch
            .as_ref()
            .is_some_and(|mission| now >= mission.complete_at)
        {
            return (
                None,
                Some(EventBaseCompleted {
                    event_id: MISSION_EVENT_ID,
                    position: 1,
                }),
            );
        }
        (
            Some(EventBase {
                event_id: MISSION_EVENT_ID,
                position: 1,
                start_time: dispatch.as_ref().map_or(0, |mission| mission.started_at),
                complete_time: dispatch.as_ref().map_or(0, |mission| mission.complete_at),
                eventnodes: dispatch.as_ref().map_or_else(Vec::new, |mission| {
                    let duration = mission.complete_at.saturating_sub(mission.started_at);
                    let elapsed = now.saturating_sub(mission.started_at);
                    [20, 50, 80]
                        .into_iter()
                        .enumerate()
                        .map(|(index, position)| crate::proto::EventNode {
                            position,
                            node_id: index as u32 + 1,
                            status: u32::from(
                                u64::from(elapsed) * 100
                                    >= u64::from(duration) * u64::from(position),
                            ),
                        })
                        .collect()
                }),
                personship: dispatch
                    .into_iter()
                    .flat_map(|mission| mission.fleets)
                    .enumerate()
                    .map(|(index, ship_ids)| PersonShipInPage {
                        page_id: index as u32 + 1,
                        ship_ids,
                    })
                    .collect(),
                ..Default::default()
            }),
            None,
        )
    }

    pub(crate) fn populate_mission_ships(event: &mut EventBase, roster: &Roster<'_>, user_id: u32) {
        let mut seen = BTreeSet::new();
        event.shipinevent = event
            .personship
            .iter()
            .flat_map(|page| page.ship_ids.iter().copied())
            .filter(|id| seen.insert(*id))
            .filter_map(|id| roster.ship(id))
            .map(|ship| crate::proto::ShipInEvent {
                user_id,
                ship_id: ship.id,
                template_id: ship.template_id,
                skin: ship.current_skin_id,
            })
            .collect();
    }

    pub(crate) fn boss_damage(&self, operation: u32) -> u32 {
        self.operation_boss_damage
            .get(&operation)
            .into_iter()
            .flat_map(|members| members.values())
            .copied()
            .fold(0, u32::saturating_add)
            .min(BOSS_TOTAL_HP)
    }

    pub(crate) fn add_event_report(
        &mut self,
        operation: u32,
        event_id: u32,
        event_type: u32,
        defeated: bool,
    ) {
        if self.event_reports.iter().any(|report| {
            report.operation_started_at == operation
                && report.event_id == event_id
                && report.event_type == event_type
                && (!defeated || report.status != 0)
        }) {
            return;
        }
        let Some(id) = self
            .event_reports
            .iter()
            .map(|report| report.id)
            .max()
            .unwrap_or(0)
            .checked_add(1)
        else {
            return;
        };
        if self.event_reports.len() == MAX_EVENT_REPORTS {
            self.event_reports.remove(0);
        }
        self.event_reports.push(GuildEventReportState {
            id,
            event_id,
            event_type,
            operation_started_at: operation,
            score: if defeated { 1 } else { 3 },
            status: u32::from(defeated),
            nodes: Vec::new(),
            rank: (event_type == 2).then(|| {
                self.operation_boss_damage
                    .get(&operation)
                    .cloned()
                    .unwrap_or_default()
            }),
            drops: if defeated {
                event_report_drops(event_type)
            } else {
                Vec::new()
            },
        });
    }
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

fn event_report_drops(event_type: u32) -> Vec<GuildEventReportDropState> {
    let mut drops = vec![GuildEventReportDropState {
        kind: 1,
        id: 8,
        count: if event_type == 2 { 258 } else { 33 },
    }];
    if event_type == 2 {
        drops.push(GuildEventReportDropState {
            kind: 2,
            id: 54018,
            count: 6,
        });
    }
    drops
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossEventFleetState {
    pub fleet_id: u32,
    #[serde(default)]
    pub ships: Vec<BossEventShipState>,
    #[serde(default)]
    pub commanders: Vec<BossEventCommanderState>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossEventShipState {
    pub user_id: u32,
    pub ship_id: u32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossEventCommanderState {
    pub pos: u32,
    pub id: u32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildEventReportState {
    pub id: u32,
    pub event_id: u32,
    pub event_type: u32,
    #[serde(default)]
    pub operation_started_at: u32,
    pub score: u32,
    pub status: u32,
    #[serde(default)]
    pub nodes: Vec<GuildEventReportNodeState>,
    #[serde(default)]
    pub drops: Vec<GuildEventReportDropState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rank: Option<BTreeMap<u32, u32>>,
}

impl GuildEventReportState {
    fn valid(&self) -> bool {
        self.id != 0
            && self.event_id != 0
            && self.event_type <= 2
            && self.score <= 3
            && self.status <= 2
            && self.nodes.len() <= 100
            && self
                .nodes
                .iter()
                .all(|node| node.id != 0 && node.status <= 2)
            && self.drops.len() <= 100
            && self
                .drops
                .iter()
                .all(|drop| matches!(drop.kind, 1 | 2) && drop.id != 0 && drop.count > 0)
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildEventReportNodeState {
    pub id: u32,
    pub status: u32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildEventReportDropState {
    pub kind: u32,
    pub id: u32,
    pub count: u32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InformRecord {
    pub target_id: u32,
    pub category: String,
    pub content: String,
    pub created_at: u32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildOperationState {
    pub chapter_id: u32,
    pub capital: u32,
    pub active_event_count: u32,
    pub started_at: u32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssaultFleetPosition {
    pub ship_id: u32,
    pub updated_at: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub equipment: Option<Vec<(u32, u32)>>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecommendedAssaultShip {
    pub user_id: u32,
    pub ship_id: u32,
}

pub fn inform(ctx: &Ctx<'_>, commander: Commander, request: Cs50111) -> Option<Sc50112> {
    let profile = Sc11003::decode(ctx.snapshot?.payload(11003)?).ok()?;
    let own_id = profile.id;
    let valid = profile.level >= INFORM_LEVEL
        && request.id != 0
        && request.id != own_id
        && valid_text(&request.info, INFORM_MAX_INFO_BYTES)
        && valid_text(&request.content, INFORM_MAX_CONTENT_BYTES);
    if !valid {
        return Some(Sc50112 {
            result: RESULT_INVALID,
        });
    }
    let record = InformRecord {
        target_id: request.id,
        category: request.info,
        content: request.content,
        created_at: ctx.clock.unix_seconds(),
    };
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.guild_requests.get_or_insert_with(Default::default);
        state.reports.push(record);
        if state.reports.len() > MAX_INFORM_RECORDS {
            state.reports.remove(0);
        }
        Ok::<_, ()>(())
    });
    Some(Sc50112 {
        result: if result.is_some_and(|result| result.is_ok()) {
            RESULT_OK
        } else {
            RESULT_INVALID
        },
    })
}

fn valid_text(value: &str, max_bytes: usize) -> bool {
    !value.trim().is_empty() && value.len() <= max_bytes && !value.chars().any(char::is_control)
}

fn player_info(ctx: &Ctx<'_>, commander: Commander, id: u32) -> Option<PlayerInfo> {
    if id == 0 {
        return None;
    }
    let profile = Sc11003::decode(ctx.snapshot?.payload(11003)?).ok()?;
    if id == profile.id {
        let mut info = PlayerInfo {
            id: profile.id,
            name: profile.name,
            lv: profile.level,
            display: profile.display,
        };
        if let Some(store) = ctx.player_state {
            store.read(Some(commander.0), |doc| {
                if let Some(name) = doc.commander.as_ref().and_then(|state| state.name.as_ref()) {
                    info.name.clone_from(name);
                }
                if let Some(level) = doc.gm.as_ref().and_then(|state| state.commander_level) {
                    info.lv = level;
                }
                if let Some(skin) = doc
                    .commander
                    .as_ref()
                    .and_then(|state| state.flagship_skin_id)
                {
                    info.display.get_or_insert_with(Default::default).skin = skin;
                }
                if let Some(attire) = &doc.attire {
                    let display = info.display.get_or_insert_with(Default::default);
                    if let Some(id) = attire.icon_frame {
                        display.icon_frame = id;
                    }
                    if let Some(id) = attire.chat_frame {
                        display.chat_frame = id;
                    }
                }
            })?;
        }
        return Some(info);
    }
    let login = Sc50000::decode(ctx.snapshot?.payload(50000)?).ok()?;
    let friend = login
        .friend_list
        .into_iter()
        .find(|friend| friend.id == id)?;
    Some(friend_info(friend))
}

fn friend_info(friend: FriendInfo) -> PlayerInfo {
    PlayerInfo {
        id: friend.id,
        name: friend.name,
        lv: friend.lv,
        display: friend.display,
    }
}

pub fn theme_author(ctx: &Ctx<'_>, commander: Commander, request: Cs50113) -> Option<Sc50114> {
    let player = player_info(ctx, commander, request.user_id);
    Some(Sc50114 {
        result: if player.is_some() {
            RESULT_OK
        } else {
            RESULT_INVALID
        },
        player: player.unwrap_or(PlayerInfo {
            id: request.user_id,
            name: String::new(),
            lv: 0,
            display: None,
        }),
    })
}

pub fn activate_operation(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs61001,
) -> Option<Sc61002> {
    let Some((_, required_level, cost)) = OPERATION_CONFIG
        .iter()
        .find(|entry| entry.0 == request.chapter_id)
    else {
        return Some(Sc61002 {
            result: RESULT_INVALID,
        });
    };
    let valid_membership = ctx.player_state?.read(Some(commander.0), |doc| {
        matches!(doc.guild_membership, Membership::Joined)
    })?;
    if !valid_membership {
        return Some(Sc61002 {
            result: RESULT_INVALID,
        });
    }
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.guild_requests.get_or_insert_with(Default::default);
        if state.active_operation(now).is_some() {
            return Err(());
        }
        if let Some(previous) = state.operations.as_ref() {
            let started_at = previous.started_at;
            if state.mission_info(previous, now).1.is_some() {
                state.add_event_report(started_at, MISSION_EVENT_ID, 1, true);
            }
        }
        state.mission = None;
        state.mission_fleets.clear();
        state.mission_perfs.clear();
        state.joined_operation_at = None;
        state.boss_attempt = None;
        state.boss_day = None;
        let operation = state.operations.get_or_insert(GuildOperationState {
            chapter_id: 0,
            capital: INITIAL_GUILD_CAPITAL,
            active_event_count: 0,
            started_at: 0,
        });
        let logistics = doc.guild_logistics.get_or_insert_with(Default::default);
        let capital = if logistics.capital_initialized {
            logistics.capital
        } else {
            operation.capital
        };
        if SIMULATED_GUILD_LEVEL < *required_level || capital < *cost {
            return Err(());
        }
        operation.chapter_id = request.chapter_id;
        operation.capital = capital - *cost;
        logistics.capital = operation.capital;
        logistics.capital_initialized = true;
        operation.active_event_count = operation.active_event_count.saturating_add(1);
        operation.started_at = now;
        Ok(())
    });
    Some(Sc61002 {
        result: if result.is_some_and(|result| result.is_ok()) {
            RESULT_OK
        } else {
            RESULT_INVALID
        },
    })
}

pub fn assault_fleet(ctx: &Ctx<'_>, commander: Commander, request: Cs61003) -> Option<Sc61004> {
    let now = ctx.clock.unix_seconds();
    let snapshot = ctx.snapshot?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let roster = Roster::new(snapshot, ctx.grant, doc);
        if !matches!(doc.guild_membership, Membership::Joined)
            || !valid_fleet(&request.ship_ids, roster.owned_ids())
        {
            return Err(());
        }
        let positions: Vec<_> = request
            .ship_ids
            .iter()
            .map(|entry| {
                (
                    entry.pos,
                    AssaultFleetPosition {
                        ship_id: entry.ship_id,
                        updated_at: now,
                        equipment: Some(assault_equipment(&roster, doc, entry.ship_id)),
                    },
                )
            })
            .collect();
        let state = doc.guild_requests.get_or_insert_with(Default::default);
        if !can_update_fleet(state, &positions, now) {
            return Err(());
        }
        state.assault_fleet.extend(positions);
        Ok::<_, ()>(())
    });
    Some(Sc61004 {
        result: if result.is_some_and(|result| result.is_ok()) {
            RESULT_OK
        } else {
            RESULT_INVALID
        },
    })
}

pub fn activation_event(ctx: &Ctx<'_>, commander: Commander, _request: Cs61005) -> Option<Sc61006> {
    let now = ctx.clock.unix_seconds();
    let operation = ctx.player_state?.read(Some(commander.0), |doc| {
        if !matches!(doc.guild_membership, Membership::Joined) {
            return None;
        }
        let state = doc.guild_requests.as_ref()?;
        let operation = state.active_operation(now)?;
        let (mut base, completed) = state.mission_info(operation, now);
        if let (Some(event), Some(snapshot)) = (&mut base, ctx.snapshot) {
            GuildRequestState::populate_mission_ships(
                event,
                &Roster::new(snapshot, ctx.grant, doc),
                commander.0,
            );
        }
        let participant = state.joined_operation_at == Some(operation.started_at)
            || state.dispatch(operation).is_some();
        Some(CurrentOperation {
            operation_id: operation.chapter_id,
            start_time: operation.started_at,
            base_events: base.into_iter().collect(),
            boss_event: Some(EventBoss {
                boss_id: BOSS_EVENT_ID,
                damage: state.boss_damage(operation.started_at),
                hp: BOSS_TOTAL_HP,
            }),
            perfs: state
                .mission_perfs
                .iter()
                .map(|(&event_id, &index)| EventPerformance { event_id, index })
                .collect(),
            formation_time: state
                .dispatch(operation)
                .map(|mission| Keyvalue {
                    key: MISSION_EVENT_ID,
                    value: mission.formation_at,
                })
                .into_iter()
                .collect(),
            completed_events: completed.into_iter().collect(),
            daily_count: u32::from(
                state.boss_day == Some(crate::guild::logistics::server_day(now)),
            ),
            fleets: state
                .boss_fleets
                .values()
                .map(|fleet| Bosseventfleet {
                    fleet_id: fleet.fleet_id,
                    ships: fleet
                        .ships
                        .iter()
                        .map(|ship| TeamCell {
                            user_id: ship.user_id,
                            ship_id: ship.ship_id,
                        })
                        .collect(),
                    commanders: fleet
                        .commanders
                        .iter()
                        .map(|cat| Commandersinfo {
                            pos: cat.pos,
                            id: cat.id,
                        })
                        .collect(),
                })
                .collect(),
            join_times: u32::from(participant),
            is_participant: u32::from(participant),
        })
    })?;
    Some(Sc61006 {
        result: if operation.is_some() {
            RESULT_OK
        } else {
            RESULT_INVALID
        },
        operation,
    })
}

pub fn join_mission(ctx: &Ctx<'_>, commander: Commander, request: Cs61007) -> Option<Sc61008> {
    let snapshot = ctx.snapshot?;
    let now = ctx.clock.unix_seconds();
    let write = ctx.player_state?.write(Some(commander.0), |doc| {
        let roster = Roster::new(snapshot, ctx.grant, doc);
        if !matches!(doc.guild_membership, Membership::Joined)
            || request.event_tid != MISSION_EVENT_ID
            || request.ship_ids.is_empty()
            || request.ship_ids.len() > MAX_MISSION_SHIPS
            || request
                .ship_ids
                .iter()
                .copied()
                .collect::<BTreeSet<_>>()
                .len()
                != request.ship_ids.len()
            || !request
                .ship_ids
                .iter()
                .all(|id| roster.owned_ids().contains(id))
        {
            return Err(());
        }
        let state = doc.guild_requests.as_mut().ok_or(())?;
        let operation = state.active_operation(now).ok_or(())?;
        let mut mission = state
            .dispatch(operation)
            .unwrap_or_else(|| MissionDispatch {
                started_at: now,
                complete_at: now.saturating_add(MISSION_DURATION),
                formation_at: now,
                fleets: Vec::new(),
            });
        if now >= mission.complete_at
            || mission.fleets.len() >= MAX_MISSION_FLEETS
            || mission
                .fleets
                .iter()
                .flatten()
                .any(|id| request.ship_ids.contains(id))
        {
            return Err(());
        }
        mission.fleets.push(request.ship_ids);
        mission.formation_at = now;
        state.mission = Some(mission);
        state.mission_fleets.clear();
        crate::guild::weekly_technology::record_weekly(
            doc,
            now,
            crate::guild::weekly_technology::WeeklyAction::Dispatch,
        );
        Ok(())
    });
    Some(Sc61008 {
        result: if write.is_some_and(|result| result.is_ok()) {
            RESULT_OK
        } else {
            RESULT_INVALID
        },
    })
}

pub fn my_assault_fleet(ctx: &Ctx<'_>, commander: Commander, _request: Cs61009) -> Option<Sc61010> {
    let snapshot = ctx.snapshot?;
    let result = ctx.player_state?.read(Some(commander.0), |doc| {
        if !matches!(doc.guild_membership, Membership::Joined) {
            return None;
        }
        let state = doc.guild_requests.as_ref();
        let fleet = state.map(|state| &state.assault_fleet);
        let roster = Roster::new(snapshot, ctx.grant, doc);
        Some(
            fleet
                .into_iter()
                .flat_map(|fleet| fleet.iter())
                .filter_map(|(position, entry)| {
                    Some(ShipidPosInfo {
                        pos: *position,
                        ship: assault_shipinfo(&roster, doc, entry)?,
                        last_time: entry.updated_at,
                    })
                })
                .collect::<Vec<_>>(),
        )
    })?;
    Some(Sc61010 {
        result: if result.is_some() {
            RESULT_OK
        } else {
            RESULT_INVALID
        },
        person_ships: result.unwrap_or_default(),
    })
}

pub fn get_assault_fleet(
    ctx: &Ctx<'_>,
    commander: Commander,
    _request: Cs61011,
) -> Option<Sc61012> {
    let snapshot = ctx.snapshot?;
    let result = ctx.player_state?.read(Some(commander.0), |doc| {
        if !matches!(doc.guild_membership, Membership::Joined) {
            return None;
        }
        let roster = Roster::new(snapshot, ctx.grant, doc);
        let state = doc.guild_requests.as_ref();
        let ships = state
            .into_iter()
            .flat_map(|state| state.assault_fleet.values())
            .filter_map(|entry| assault_shipinfo(&roster, doc, entry))
            .collect();
        let recommends = state
            .into_iter()
            .flat_map(|state| &state.recommended_assault_ships)
            .map(|entry| TeamCell {
                user_id: entry.user_id,
                ship_id: entry.ship_id,
            })
            .collect();
        Some((ships, recommends))
    })?;
    let (ships, recommends) = result.map_or_else(
        || (Vec::new(), Vec::new()),
        |(ships, recommends)| {
            (
                vec![TeamChunk {
                    user_id: commander.0,
                    ships,
                }],
                recommends,
            )
        },
    );
    Some(Sc61012 {
        result: if ships.is_empty() {
            RESULT_INVALID
        } else {
            RESULT_OK
        },
        ships,
        recommends,
    })
}

fn assault_equipment(
    roster: &Roster<'_>,
    doc: &crate::player::document::PlayerDocument,
    id: u32,
) -> Vec<(u32, u32)> {
    let slots =
        crate::ship::equipment_build_quick::effective_slots(roster, doc, id).unwrap_or_default();
    (1..=slots.keys().copied().max().unwrap_or(0))
        .map(|pos| {
            slots
                .get(&pos)
                .map_or((0, 0), |item| (item.id, item.skin_id))
        })
        .collect()
}

fn assault_shipinfo(
    roster: &Roster<'_>,
    doc: &crate::player::document::PlayerDocument,
    entry: &AssaultFleetPosition,
) -> Option<Shipinfo> {
    let view = roster.ship(entry.ship_id)?;
    let bytes = roster.ship_bytes(entry.ship_id)?;
    let bytes = crate::login::snapshot::normalize_snapshot_ship(&bytes)?;
    let mut ship = Shipinfo::decode(bytes.as_slice()).ok()?;
    ship.equip_info_list = entry
        .equipment
        .clone()
        .unwrap_or_else(|| assault_equipment(roster, doc, entry.ship_id))
        .into_iter()
        .map(|(id, skin_id)| crate::proto::EquipskinInfo { id, skin_id })
        .collect();
    crate::ship::equipment_build_quick::fill_empty_slots(&mut ship.equip_info_list);
    ship.is_locked = u32::from(view.effective_locked);
    ship.skin_id = view.current_skin_id;
    ship.propose = u32::from(view.proposed);
    ship.name = view.name;
    ship.change_name_timestamp = Some(view.rename_time);
    ship.common_flag = Some(view.effective_preference);
    Some(ship)
}

fn valid_fleet(entries: &[crate::proto::ShipidPos], owned: &BTreeSet<u32>) -> bool {
    if entries.is_empty() || entries.len() > MAX_ASSAULT_FLEET_POSITIONS as usize {
        return false;
    }
    let mut positions = BTreeSet::new();
    let mut ships = BTreeSet::new();
    entries.iter().all(|entry| {
        (1..=MAX_ASSAULT_FLEET_POSITIONS).contains(&entry.pos)
            && positions.insert(entry.pos)
            && (entry.ship_id == 0
                || (owned.contains(&entry.ship_id) && ships.insert(entry.ship_id)))
    })
}

fn can_update_fleet(
    state: &GuildRequestState,
    entries: &[(u32, AssaultFleetPosition)],
    now: u32,
) -> bool {
    entries.iter().any(|(pos, entry)| {
        state.assault_fleet.get(pos).is_none_or(|saved| {
            saved.ship_id != entry.ship_id || saved.equipment != entry.equipment
        })
    }) && entries.iter().all(|(pos, _)| {
        state.assault_fleet.get(pos).is_none_or(|saved| {
            now >= saved
                .updated_at
                .saturating_add(ASSAULT_FLEET_POSITION_COOLDOWN_SECONDS)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_timer_survives_round_trip_and_completion_at_deadline() {
        let mut state = GuildRequestState {
            operations: Some(GuildOperationState {
                chapter_id: 1,
                capital: 19_000,
                active_event_count: 1,
                started_at: 100,
            }),
            joined_operation_at: Some(100),
            mission: Some(MissionDispatch {
                started_at: 110,
                formation_at: 130,
                complete_at: 3_710,
                fleets: vec![vec![11], vec![22, 33]],
            }),
            ..Default::default()
        };
        state = serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        let operation = state.active_operation(3_709).unwrap();
        let (active, completed) = state.mission_info(operation, 3_709);
        let active = active.unwrap();
        assert!(completed.is_none());
        assert_eq!((active.start_time, active.complete_time), (110, 3_710));
        assert_eq!(active.personship[1].page_id, 2);
        assert_eq!(active.personship[1].ship_ids, [22, 33]);
        let (active, _) = state.mission_info(operation, 830);
        assert_eq!(
            active
                .unwrap()
                .eventnodes
                .iter()
                .map(|node| node.status)
                .collect::<Vec<_>>(),
            [1, 0, 0]
        );
        let (active, completed) = state.mission_info(operation, 3_710);
        assert!(active.is_none());
        assert_eq!(completed.unwrap().event_id, MISSION_EVENT_ID);
        assert!(
            state
                .active_operation(100 + OPERATION_DURATION - 1)
                .is_some()
        );
        assert!(state.active_operation(100 + OPERATION_DURATION).is_none());
    }

    #[test]
    fn operation_catalog_matches_lua_unlock_and_cost_values() {
        assert_eq!(
            OPERATION_CONFIG,
            &[(1, 1, 1_000), (2, 3, 2_000), (3, 5, 3_000), (4, 7, 5_000)]
        );
    }

    #[test]
    fn assault_fleet_accepts_two_owned_distinct_positions_and_empty_slots() {
        let owned = BTreeSet::from([91, 17]);
        let entries = vec![
            crate::proto::ShipidPos {
                pos: 1,
                ship_id: 17,
            },
            crate::proto::ShipidPos { pos: 2, ship_id: 0 },
        ];
        assert!(valid_fleet(&entries, &owned));
    }

    #[test]
    fn assault_fleet_rejects_duplicate_positions_unowned_and_out_of_range() {
        let owned = BTreeSet::from([17]);
        assert!(!valid_fleet(
            &[
                crate::proto::ShipidPos {
                    pos: 1,
                    ship_id: 17
                },
                crate::proto::ShipidPos { pos: 1, ship_id: 0 },
            ],
            &owned
        ));
        assert!(!valid_fleet(
            &[crate::proto::ShipidPos {
                pos: 3,
                ship_id: 17
            }],
            &owned
        ));
        assert!(!valid_fleet(
            &[crate::proto::ShipidPos {
                pos: 1,
                ship_id: 18
            }],
            &owned
        ));
    }

    #[test]
    fn assault_fleet_updates_require_change_and_respect_position_cooldown() {
        let saved = AssaultFleetPosition {
            ship_id: 91,
            updated_at: 1_000,
            equipment: Some(vec![(10, 0)]),
        };
        let entries = [(
            1,
            AssaultFleetPosition {
                equipment: Some(vec![(20, 0)]),
                ..saved.clone()
            },
        )];
        let state = GuildRequestState {
            assault_fleet: BTreeMap::from([(1, saved.clone())]),
            ..Default::default()
        };
        assert!(!can_update_fleet(&state, &entries, 2_799));
        assert!(can_update_fleet(&state, &entries, 2_800));
        assert!(!can_update_fleet(&state, &[(1, saved)], 4_000));
    }
}
