use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::{Packet, Required},
    player::{document::PlayerDocument, store::StoreError},
};
use prost::Message;
use serde::Deserialize;
use serde_json::Value;
use shokaku_core::proto;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

const MAX_SESSION_BYTES: usize = 2_000_000;
const FULL_HP: u32 = 10_000;
const DUE_EXTRA: u32 = 365 * 24 * 3600;
const NONE: u32 = 0;
const BOX_CELL: u32 = 2;
const ENEMY: u32 = 6;
const ELITE: u32 = 4;
const BOSS: u32 = 8;
const OP_RETREAT: u32 = 0;
const OP_MOVE: u32 = 1;
const OP_BOX: u32 = 2;
const OP_AMBUSH: u32 = 4;
const OP_ENEMY_ROUND: u32 = 8;
const OP_SUB_STATE: u32 = 9;
const OP_REQUEST: u32 = 49;

pub(crate) fn deserialize_session<'de, D>(deserializer: D) -> Result<Option<Vec<u8>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let session = Option::<Vec<u8>>::deserialize(deserializer)?;
    if session.as_ref().is_some_and(|bytes| {
        bytes.len() > MAX_SESSION_BYTES || CurrentChapter::decode(bytes.as_slice()).is_err()
    }) {
        return Err(serde::de::Error::custom("invalid chapter session"));
    }
    Ok(session)
}

#[derive(Clone, PartialEq, Message)]
pub struct FleetRequest {
    #[prost(uint32, required, tag = "1")]
    id: u32,
    #[prost(bytes, optional, tag = "2")]
    fleet: Option<Vec<u8>>,
    #[prost(uint32, optional, tag = "3")]
    operation_item: Option<u32>,
    #[prost(uint32, optional, tag = "4")]
    loop_flag: Option<u32>,
}
impl Required for FleetRequest {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, Message)]
pub struct FleetResponse {
    #[prost(uint32, required, tag = "1")]
    result: u32,
    #[prost(bytes, optional, tag = "2")]
    current_chapter: Option<Vec<u8>>,
}

#[derive(Clone, PartialEq, Message)]
pub struct OpRequest {
    #[prost(uint32, required, tag = "1")]
    act: u32,
    #[prost(uint32, required, tag = "2")]
    group_id: u32,
    #[prost(uint32, optional, tag = "3")]
    arg1: Option<u32>,
    #[prost(uint32, optional, tag = "4")]
    arg2: Option<u32>,
    #[prost(uint32, optional, tag = "5")]
    arg3: Option<u32>,
    #[prost(uint32, optional, tag = "6")]
    arg4: Option<u32>,
    #[prost(uint32, optional, tag = "7")]
    arg5: Option<u32>,
}
impl Required for OpRequest {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, Message)]
pub struct OpResponse {
    #[prost(uint32, required, tag = "1")]
    result: u32,
    #[prost(message, repeated, tag = "2")]
    move_path: Vec<ChapterPos>,
    #[prost(message, repeated, tag = "4")]
    map_update: Vec<ChapterCell>,
    #[prost(message, repeated, tag = "5")]
    ship_update: Vec<ChapterShip>,
    #[prost(message, repeated, tag = "14")]
    cell_flag_list: Vec<CellFlag>,
    #[prost(uint32, optional, tag = "16")]
    auto_battle_time_update: Option<u32>,
}

#[derive(Clone, PartialEq, Message)]
pub struct BattleRequest {
    #[prost(uint32, required, tag = "1")]
    arg: u32,
}
impl Required for BattleRequest {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, Message)]
pub struct BattleResponse {
    #[prost(message, repeated, tag = "1")]
    map_update: Vec<ChapterCell>,
}

#[derive(Clone, PartialEq, Message)]
pub struct CustomFleetRequest {
    #[prost(uint32, required, tag = "1")]
    id: u32,
    #[prost(bytes, required, tag = "2")]
    fleet: Vec<u8>,
}
impl Required for CustomFleetRequest {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, Message)]
pub struct CustomFleetResponse {
    #[prost(uint32, required, tag = "1")]
    result: u32,
}

pub struct Tracking;
impl Packet for Tracking {
    const REQUEST: u16 = 13101;
    const RESPONSE: u16 = 13102;
    type Request = FleetRequest;
    type Response = FleetResponse;
}
pub struct ChapterOp;
impl Packet for ChapterOp {
    const REQUEST: u16 = 13103;
    const RESPONSE: u16 = 13104;
    type Request = OpRequest;
    type Response = OpResponse;
}
pub struct BattleResult;
impl Packet for BattleResult {
    const REQUEST: u16 = 13106;
    const RESPONSE: u16 = 13105;
    type Request = BattleRequest;
    type Response = BattleResponse;
}
pub struct UpdateCustomFleet;
impl Packet for UpdateCustomFleet {
    const REQUEST: u16 = 13107;
    const RESPONSE: u16 = 13108;
    type Request = CustomFleetRequest;
    type Response = CustomFleetResponse;
}

#[derive(Clone, PartialEq, Message)]
pub struct ChapterPos {
    #[prost(uint32, required, tag = "1")]
    pub row: u32,
    #[prost(uint32, required, tag = "2")]
    pub column: u32,
}
impl Required for ChapterPos {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, Message)]
pub struct ChapterCell {
    #[prost(message, required, tag = "1")]
    pub pos: ChapterPos,
    #[prost(uint32, optional, tag = "2")]
    pub item_type: Option<u32>,
    #[prost(uint32, optional, tag = "3")]
    pub item_id: Option<u32>,
    #[prost(uint32, optional, tag = "4")]
    pub item_flag: Option<u32>,
    #[prost(uint32, optional, tag = "5")]
    pub item_data: Option<u32>,
    #[prost(uint32, optional, tag = "6")]
    pub extra_id: Option<u32>,
}
impl Required for ChapterCell {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, Message)]
pub struct ChapterShip {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub hp_rant: u32,
}
impl Required for ChapterShip {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, Message)]
struct ChapterGroup {
    #[prost(uint32, required, tag = "1")]
    id: u32,
    #[prost(message, repeated, tag = "2")]
    ship_list: Vec<ChapterShip>,
    #[prost(message, required, tag = "3")]
    pos: ChapterPos,
    #[prost(uint32, required, tag = "4")]
    step_count: u32,
    #[prost(uint32, required, tag = "8")]
    bullet: u32,
    #[prost(message, required, tag = "9")]
    start_pos: ChapterPos,
    #[prost(message, repeated, tag = "10")]
    commander_list: Vec<proto::Commandersinfo>,
    #[prost(uint32, required, tag = "11")]
    move_step_down: u32,
    #[prost(uint32, required, tag = "12")]
    kill_count: u32,
    #[prost(uint32, required, tag = "13")]
    fleet_id: u32,
    #[prost(uint32, required, tag = "14")]
    vision_lv: u32,
}
impl Required for ChapterGroup {
    const REQUIRED: &'static [u32] = &[1, 3, 4, 8, 9, 11, 12, 13, 14];
}

#[derive(Clone, PartialEq, Message)]
pub struct CellFlag {
    #[prost(message, required, tag = "1")]
    pub pos: ChapterPos,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub flag_list: Vec<u32>,
}
impl Required for CellFlag {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, Message)]
struct CurrentChapter {
    #[prost(uint32, required, tag = "1")]
    id: u32,
    #[prost(uint32, required, tag = "2")]
    time: u32,
    #[prost(message, repeated, tag = "3")]
    cell_list: Vec<ChapterCell>,
    #[prost(message, repeated, tag = "4")]
    main_group_list: Vec<ChapterGroup>,
    #[prost(uint32, required, tag = "7")]
    round: u32,
    #[prost(uint32, optional, tag = "8")]
    submarine_auto: Option<u32>,
    #[prost(uint32, optional, tag = "10")]
    model_act_count: Option<u32>,
    #[prost(uint32, optional, tag = "12")]
    loop_flag: Option<u32>,
    #[prost(message, repeated, tag = "14")]
    cell_flag_list: Vec<CellFlag>,
    #[prost(uint32, required, tag = "15")]
    chapter_hp: u32,
    #[prost(uint32, required, tag = "17")]
    kill_count: u32,
    #[prost(uint32, required, tag = "18")]
    init_ship_count: u32,
    #[prost(uint32, required, tag = "19")]
    continuous_kill_count: u32,
    #[prost(uint32, required, tag = "22")]
    move_step_count: u32,
    #[prost(uint32, required, tag = "25")]
    start_time: u32,
}
impl Required for CurrentChapter {
    const REQUIRED: &'static [u32] = &[1, 2, 7, 15, 17, 18, 19, 22, 25];
}

fn num(row: &Value, key: &str, default: u32) -> u32 {
    row.get(key)
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(default)
}
fn values(row: &Value, key: &str) -> Vec<u32> {
    row.get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64)
        .filter_map(|v| u32::try_from(v).ok())
        .collect()
}
fn pos(row: u32, column: u32) -> ChapterPos {
    ChapterPos { row, column }
}
fn set_attachment(cell: &mut ChapterCell, kind: u32, id: u32) {
    cell.item_type = Some(kind);
    cell.item_id = Some(id);
    cell.item_flag = Some(0);
    cell.item_data = Some(0);
}

fn chapter_random_index(chapter_id: u32, kill_count: u32, total: u64) -> usize {
    if total == 0 {
        0
    } else {
        ((u64::from(chapter_id) * 31 + u64::from(kill_count)) % total) as usize
    }
}

fn weighted_enemy_id(template: &Value, chapter_id: u32, kill_count: u32) -> u32 {
    let candidates = template
        .get("expedition_id_weight_list")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|row| {
            let row = row.as_array()?;
            Some((
                u32::try_from(row.first()?.as_u64()?).ok()?,
                row.get(1)?.as_u64()?,
            ))
        })
        .filter(|(_, weight)| *weight > 0)
        .collect::<Vec<_>>();
    let total = candidates.iter().map(|(_, weight)| weight).sum::<u64>();
    if total == 0 {
        return candidates.first().map_or(0, |(id, _)| *id);
    }
    let mut pick = chapter_random_index(chapter_id, kill_count, total) as u64;
    for (id, weight) in candidates {
        if pick < weight {
            return id;
        }
        pick -= weight;
    }
    0
}

fn free_cells(chapter: &CurrentChapter, template: &Value, kind: u32) -> Vec<(u32, u32)> {
    template
        .get("grids")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|grid| {
            let fields = grid.as_array()?;
            if fields.get(3)?.as_u64()? != u64::from(kind) {
                return None;
            }
            Some((
                u32::try_from(fields.first()?.as_u64()?).ok()?,
                u32::try_from(fields.get(1)?.as_u64()?).ok()?,
            ))
        })
        .filter(|(row, column)| {
            !chapter
                .main_group_list
                .iter()
                .any(|group| group.pos.row == *row && group.pos.column == *column)
                && chapter.cell_list.iter().any(|cell| {
                    cell.pos.row == *row
                        && cell.pos.column == *column
                        && cell.item_type == Some(NONE)
                })
        })
        .collect()
}

fn spawn_next_wave(chapter: &mut CurrentChapter, template: &Value) -> Vec<ChapterCell> {
    if chapter.cell_list.iter().any(|cell| {
        [ENEMY, ELITE].contains(&cell.item_type.unwrap_or(NONE)) && cell.item_flag == Some(0)
    }) {
        return Vec::new();
    }
    let enemy_refresh = values(template, "enemy_refresh");
    let elite_refresh = values(template, "elite_refresh");
    let mut cleared = chapter
        .cell_list
        .iter()
        .filter(|cell| {
            [ENEMY, ELITE].contains(&cell.item_type.unwrap_or(NONE)) && cell.item_flag == Some(1)
        })
        .count() as u32;
    let mut wave = 0;
    while wave < enemy_refresh.len() {
        let count =
            enemy_refresh[wave].saturating_add(elite_refresh.get(wave).copied().unwrap_or(0));
        if cleared < count {
            break;
        }
        cleared -= count;
        wave += 1;
    }
    if wave == 0 || wave >= enemy_refresh.len() {
        return Vec::new();
    }
    let mut spawned = Vec::new();
    for (row, column) in free_cells(chapter, template, ENEMY)
        .into_iter()
        .take(enemy_refresh[wave] as usize)
    {
        if let Some(cell) = chapter
            .cell_list
            .iter_mut()
            .find(|cell| cell.pos.row == row && cell.pos.column == column)
        {
            set_attachment(
                cell,
                ENEMY,
                weighted_enemy_id(template, chapter.id, chapter.kill_count),
            );
            spawned.push(cell.clone());
        }
    }
    let elite_ids = values(template, "elite_expedition_list");
    if !elite_ids.is_empty() {
        for (index, (row, column)) in free_cells(chapter, template, ELITE)
            .into_iter()
            .take(elite_refresh.get(wave).copied().unwrap_or(0) as usize)
            .enumerate()
        {
            if let Some(cell) = chapter
                .cell_list
                .iter_mut()
                .find(|cell| cell.pos.row == row && cell.pos.column == column)
            {
                let id = elite_ids[chapter_random_index(
                    chapter.id,
                    chapter.kill_count + index as u32,
                    elite_ids.len() as u64,
                )];
                set_attachment(cell, ELITE, id);
                spawned.push(cell.clone());
            }
        }
    }
    spawned
}

fn spawn_boss(chapter: &mut CurrentChapter, template: &Value) -> Option<ChapterCell> {
    if chapter.kill_count < num(template, "boss_refresh", u32::MAX)
        || chapter
            .cell_list
            .iter()
            .any(|cell| cell.item_type == Some(BOSS))
    {
        return None;
    }
    let boss_ids = values(template, "boss_expedition_id");
    let (row, column) = free_cells(chapter, template, BOSS).into_iter().next()?;
    let cell = chapter
        .cell_list
        .iter_mut()
        .find(|cell| cell.pos.row == row && cell.pos.column == column)?;
    let id = boss_ids.first().copied()?;
    set_attachment(cell, BOSS, id);
    Some(cell.clone())
}

fn build_chapter(
    id: u32,
    row: &Value,
    fleet: proto::FleetInfo,
    now: u32,
) -> Option<CurrentChapter> {
    let grids = row.get("grids")?.as_array()?;
    let mut cells = Vec::new();
    let mut born = Vec::new();
    let mut enemy_cells = Vec::new();
    let mut boss_cells = Vec::new();
    for grid in grids {
        let fields = grid.as_array()?;
        let r = u32::try_from(fields.first()?.as_u64()?).ok()?;
        let c = u32::try_from(fields.get(1)?.as_u64()?).ok()?;
        let kind = u32::try_from(fields.get(3)?.as_u64()?).ok()?;
        let cell = ChapterCell {
            pos: pos(r, c),
            item_type: Some(NONE),
            item_id: Some(0),
            item_flag: Some(0),
            item_data: Some(0),
            extra_id: Some(0),
        };
        match kind {
            1 => born.push(pos(r, c)),
            6 => enemy_cells.push((r, c)),
            8 => boss_cells.push((r, c)),
            _ => {}
        }
        cells.push(cell);
    }
    let enemy_ids = row
        .get("expedition_id_weight_list")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|e| e.as_array()?.first()?.as_u64())
        .filter_map(|v| u32::try_from(v).ok())
        .collect::<Vec<_>>();
    let enemy_count = values(row, "enemy_refresh").first().copied().unwrap_or(1) as usize;
    for (index, (r, c)) in enemy_cells.iter().copied().take(enemy_count).enumerate() {
        if let Some(cell) = cells
            .iter_mut()
            .find(|cell| cell.pos.row == r && cell.pos.column == c)
        {
            set_attachment(
                cell,
                ENEMY,
                enemy_ids
                    .get(index % enemy_ids.len().max(1))
                    .copied()
                    .unwrap_or(0),
            );
        }
    }
    let elite_count = values(row, "elite_refresh").first().copied().unwrap_or(0) as usize;
    let elite_ids = values(row, "elite_expedition_list");
    for (index, (r, c)) in grids
        .iter()
        .filter_map(|grid| {
            let fields = grid.as_array()?;
            (fields.get(3)?.as_u64()? == u64::from(ELITE))
                .then(|| {
                    Some((
                        u32::try_from(fields[0].as_u64()?).ok()?,
                        u32::try_from(fields[1].as_u64()?).ok()?,
                    ))
                })
                .flatten()
        })
        .take(elite_count)
        .enumerate()
    {
        if let Some(cell) = cells
            .iter_mut()
            .find(|cell| cell.pos.row == r && cell.pos.column == c)
        {
            set_attachment(
                cell,
                ELITE,
                elite_ids
                    .get(index % elite_ids.len().max(1))
                    .copied()
                    .unwrap_or(0),
            );
        }
    }
    let teams = fleet
        .main_team
        .into_iter()
        .filter(|team| !team.ship_list.is_empty())
        .collect::<Vec<_>>();
    if teams.is_empty() {
        return None;
    }
    let mut groups = Vec::new();
    let mut ship_count = 0;
    for (index, team) in teams.into_iter().enumerate() {
        let start = born.get(index).cloned().unwrap_or_else(|| pos(0, 0));
        let ships = team
            .ship_list
            .iter()
            .map(|id| ChapterShip {
                id: *id,
                hp_rant: FULL_HP,
            })
            .collect::<Vec<_>>();
        ship_count += ships.len() as u32;
        let commanders = [team.commander_main, team.commander_sub]
            .into_iter()
            .enumerate()
            .filter_map(|(index, id)| {
                id.map(|id| proto::Commandersinfo {
                    pos: index as u32 + 1,
                    id,
                })
            })
            .collect();
        groups.push(ChapterGroup {
            id: index as u32 + 1,
            ship_list: ships,
            pos: start.clone(),
            step_count: 0,
            bullet: num(row, "ammo_total", 5),
            start_pos: pos(0, 0),
            commander_list: commanders,
            move_step_down: 0,
            kill_count: 0,
            fleet_id: index as u32 + 1,
            vision_lv: 0,
        });
    }
    Some(CurrentChapter {
        id,
        time: now
            .saturating_add(num(row, "time", 86_400))
            .saturating_add(DUE_EXTRA),
        cell_list: cells,
        main_group_list: groups,
        round: 0,
        submarine_auto: Some(1),
        model_act_count: Some(0),
        loop_flag: Some(0),
        cell_flag_list: boss_cells
            .into_iter()
            .map(|(r, c)| CellFlag {
                pos: pos(r, c),
                flag_list: vec![1],
            })
            .collect(),
        chapter_hp: 0,
        kill_count: 0,
        init_ship_count: ship_count,
        continuous_kill_count: 0,
        move_step_count: 0,
        start_time: now,
    })
}

fn valid_fleet(fleet: &proto::FleetInfo, owned: &BTreeSet<u32>) -> bool {
    let mut ids = BTreeSet::new();
    fleet
        .main_team
        .iter()
        .chain(&fleet.submarine_team)
        .chain(&fleet.support_team)
        .flat_map(|team| team.ship_list.iter())
        .all(|id| *id > 0 && owned.contains(id) && ids.insert(*id))
}

fn owned(ctx: &Ctx<'_>, doc: &PlayerDocument) -> Option<BTreeSet<u32>> {
    Some(
        crate::login::roster::Roster::new(ctx.snapshot?, ctx.grant, doc)
            .owned_ids()
            .clone(),
    )
}

fn store_chapter(doc: &mut PlayerDocument, chapter: &CurrentChapter) -> bool {
    let encoded = chapter.encode_to_vec();
    if encoded.len() > MAX_SESSION_BYTES {
        return false;
    }
    doc.chapter_session = Some(encoded);
    true
}

pub(crate) fn project_campaign_extras(
    mut payload: Vec<u8>,
    doc: &crate::player::document::PlayerDocument,
    now: u32,
) -> Option<Vec<u8>> {
    if let Some(state) = &doc.remaster_tickets {
        payload = crate::chapter::remaster_tickets::project(&payload, state, now, &doc.region)?;
    }
    if let Some(state) = &doc.chapter_auto_time {
        payload = crate::chapter::auto_time::project(&payload, state, now, &doc.region)?;
    }
    if let Some(state) = &doc.chapter_auto_ops {
        payload = crate::chapter::auto::project(&payload, state, now, &doc.region)?;
    }
    if let Some(state) = &doc.chapter_auto_run {
        payload = crate::chapter::auto_run::project(&payload, state)?;
    }
    if let Some(state) = &doc.chapter_elite {
        payload = crate::chapter::elite::project(&payload, state)?;
    }
    Some(payload)
}

pub fn tracking(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: FleetRequest,
) -> Option<FleetResponse> {
    let Some(template) = ctx
        .gamedata
        .and_then(|config| config.chapter_templates.get(&request.id))
    else {
        return Some(FleetResponse {
            result: 1,
            current_chapter: None,
        });
    };
    let campaign = ctx
        .snapshot
        .and_then(|snapshot| proto::Sc13001::decode(snapshot.payload(13001)?).ok())
        .unwrap_or_default();
    let unlocked = campaign
        .chapter_list
        .iter()
        .any(|chapter| chapter.id == request.id)
        || ctx
            .player_state
            .and_then(|state| {
                state.read(Some(commander.0), |doc| {
                    let cleared = |id| {
                        doc.chapter_progress
                            .get(&id)
                            .and_then(|bytes| proto::Chapterinfo::decode(bytes.as_slice()).ok())
                            .or_else(|| {
                                campaign
                                    .chapter_list
                                    .iter()
                                    .find(|chapter| chapter.id == id)
                                    .cloned()
                            })
                            .is_some_and(|chapter| chapter.progress >= 100)
                    };
                    doc.chapter_progress.contains_key(&request.id)
                        || (request.id == 102 && cleared(101))
                        || (num(template, "pre_story", 0) == 0
                            && template
                                .get("pre_chapter")
                                .and_then(Value::as_array)
                                .is_some_and(|groups| {
                                    groups.iter().filter_map(Value::as_array).any(|group| {
                                        !group.is_empty()
                                            && group.iter().all(|id| {
                                                id.as_u64()
                                                    .and_then(|id| u32::try_from(id).ok())
                                                    .is_some_and(|id| id == 0 || cleared(id))
                                            })
                                    })
                                }))
                })
            })
            .unwrap_or(false);
    let event_open = ctx.player_state?.read(Some(commander.0), |doc| {
        crate::gm::event::chapter_is_open(doc, request.id, ctx.clock.unix_seconds())
    })?;
    if !unlocked || !event_open {
        return Some(FleetResponse {
            result: 1,
            current_chapter: None,
        });
    }
    let Some(fleet) = request
        .fleet
        .as_deref()
        .and_then(|bytes| proto::FleetInfo::decode(bytes).ok())
    else {
        return Some(FleetResponse {
            result: 1,
            current_chapter: None,
        });
    };
    let oil = num(template, "oil", 0);
    let inventory =
        Inventory::from_login(ctx.snapshot?.payload(11003)?, ctx.snapshot?.payload(15001)?)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if doc.chapter_session.is_some() || !valid_fleet(&fleet, &owned(ctx, doc).ok_or(())?) {
            return Err(());
        }
        let mut chapter =
            build_chapter(request.id, template, fleet, ctx.clock.unix_seconds()).ok_or(())?;
        let ledger = doc.inventory.clone().unwrap_or_default();
        doc.inventory = Some(
            inventory
                .spend(
                    &ledger,
                    &[Cost {
                        kind: DropKind::Resource,
                        id: 2,
                        count: u64::from(oil),
                    }],
                )
                .map_err(|_| ())?,
        );
        if let Some(flag) = request.loop_flag {
            chapter.loop_flag = Some(flag);
        }
        if !store_chapter(doc, &chapter) {
            return Err(());
        }
        Ok(chapter)
    })?;
    match result {
        Ok(chapter) => Some(FleetResponse {
            result: 0,
            current_chapter: Some(chapter.encode_to_vec()),
        }),
        Err(StoreError::Rejected(())) => Some(FleetResponse {
            result: 1,
            current_chapter: None,
        }),
        Err(StoreError::Persist(_)) => None,
    }
}

fn path(
    chapter: &CurrentChapter,
    start: (u32, u32),
    goal: (u32, u32),
    template: &Value,
) -> Option<Vec<(u32, u32)>> {
    if start == goal {
        return None;
    }
    let grids = template.get("grids")?.as_array()?;
    let mut walkable = BTreeMap::new();
    for grid in grids {
        let fields = grid.as_array()?;
        let position = (
            u32::try_from(fields.first()?.as_u64()?).ok()?,
            u32::try_from(fields.get(1)?.as_u64()?).ok()?,
        );
        let forbidden = match fields.get(2) {
            None | Some(Value::Null | Value::Bool(true)) => 0,
            Some(Value::Number(mask)) => mask.as_u64()? & 15,
            _ => continue,
        };
        walkable.insert(position, forbidden);
    }
    if !walkable.contains_key(&goal) {
        return None;
    }
    let mut queue = VecDeque::from([start]);
    let mut prev = BTreeMap::new();
    while let Some(at) = queue.pop_front() {
        if at == goal {
            break;
        }
        let forbidden = walkable.get(&at).copied().unwrap_or_default();
        for (next, direction) in [
            ((at.0.wrapping_sub(1), at.1), 8),
            ((at.0 + 1, at.1), 4),
            ((at.0, at.1.wrapping_sub(1)), 2),
            ((at.0, at.1 + 1), 1),
        ] {
            if forbidden & direction != 0
                || !walkable.contains_key(&next)
                || prev.contains_key(&next)
                || chapter
                    .main_group_list
                    .iter()
                    .any(|g| (g.pos.row, g.pos.column) == next && next != start)
            {
                continue;
            }
            if chapter
                .cell_list
                .iter()
                .find(|c| (c.pos.row, c.pos.column) == next)
                .is_some_and(|cell| cell.item_type.unwrap_or(0) != 0 && next != goal)
            {
                continue;
            }
            prev.insert(next, at);
            queue.push_back(next);
        }
    }
    if !prev.contains_key(&goal) {
        return None;
    }
    let mut out = vec![goal];
    let mut at = goal;
    while at != start {
        at = *prev.get(&at)?;
        if at != start {
            out.push(at);
        }
    }
    out.reverse();
    Some(out)
}

fn collect_box(chapter: &mut CurrentChapter, group_id: u32) -> Option<ChapterCell> {
    let group = chapter
        .main_group_list
        .iter()
        .find(|group| group.id == group_id)?;
    let coordinates = (group.pos.row, group.pos.column);
    let cell = chapter
        .cell_list
        .iter_mut()
        .find(|cell| (cell.pos.row, cell.pos.column) == coordinates)
        .filter(|cell| cell.item_type == Some(BOX_CELL))?;
    cell.item_type = Some(NONE);
    cell.item_id = Some(0);
    cell.item_flag = Some(0);
    cell.item_data = Some(0);
    cell.extra_id = Some(0);
    Some(cell.clone())
}

pub fn operation(ctx: &Ctx<'_>, commander: Commander, request: OpRequest) -> Option<OpResponse> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let Some(bytes) = doc.chapter_session.as_ref() else {
            return Err(());
        };
        let mut chapter = CurrentChapter::decode(bytes.as_slice()).map_err(|_| ())?;
        let mut response = OpResponse {
            result: 0,
            move_path: Vec::new(),
            map_update: Vec::new(),
            ship_update: Vec::new(),
            cell_flag_list: Vec::new(),
            auto_battle_time_update: Some(0),
        };
        match request.act {
            OP_RETREAT => {
                if request.group_id == 0 || chapter.main_group_list.len() <= 1 {
                    if chapter
                        .cell_list
                        .iter()
                        .any(|cell| cell.item_type == Some(BOSS) && cell.item_flag == Some(1))
                    {
                        let mut progress = doc
                            .chapter_progress
                            .get(&chapter.id)
                            .and_then(|bytes| proto::Chapterinfo::decode(bytes.as_slice()).ok())
                            .or_else(|| {
                                ctx.snapshot
                                    .and_then(|snapshot| {
                                        proto::Sc13001::decode(snapshot.payload(13001)?).ok()
                                    })
                                    .and_then(|campaign| {
                                        campaign
                                            .chapter_list
                                            .into_iter()
                                            .find(|entry| entry.id == chapter.id)
                                    })
                            })
                            .unwrap_or(proto::Chapterinfo {
                                id: chapter.id,
                                ..Default::default()
                            });
                        if progress.progress >= 100 {
                            progress.pass_count = progress.pass_count.saturating_add(1);
                        }
                        let increment = ctx
                            .gamedata
                            .and_then(|data| data.chapter_templates.get(&chapter.id))
                            .map_or(0, |row| num(row, "progress_boss", 0));
                        progress.progress = progress.progress.saturating_add(increment).min(100);
                        progress.kill_boss_count = progress.kill_boss_count.saturating_add(1);
                        progress.kill_enemy_count = progress
                            .kill_enemy_count
                            .saturating_add(chapter.kill_count.saturating_sub(1));
                        progress.defeat_count = progress.defeat_count.saturating_add(1);
                        progress.today_defeat_count = progress.today_defeat_count.saturating_add(1);
                        doc.chapter_progress
                            .insert(chapter.id, progress.encode_to_vec());
                    }
                    doc.chapter_session = None;
                } else {
                    if !chapter
                        .main_group_list
                        .iter()
                        .any(|g| g.id == request.group_id)
                    {
                        return Err(());
                    }
                    chapter.main_group_list.retain(|g| g.id != request.group_id);
                    store_chapter(doc, &chapter);
                }
            }
            OP_MOVE => {
                let target = (request.arg1.unwrap_or(0), request.arg2.unwrap_or(0));
                let data = ctx
                    .gamedata
                    .ok_or(())?
                    .chapter_templates
                    .get(&chapter.id)
                    .ok_or(())?;
                let Some(group_index) = chapter
                    .main_group_list
                    .iter()
                    .position(|g| g.id == request.group_id)
                else {
                    return Err(());
                };
                let start = (
                    chapter.main_group_list[group_index].pos.row,
                    chapter.main_group_list[group_index].pos.column,
                );
                let steps = path(&chapter, start, target, data).ok_or(())?;
                for (r, c) in &steps {
                    response.move_path.push(pos(*r, *c));
                }
                if let Some((r, c)) = steps.last().copied() {
                    let group = &mut chapter.main_group_list[group_index];
                    group.pos = pos(r, c);
                    group.step_count = group.step_count.saturating_add(steps.len() as u32);
                }
                chapter.move_step_count =
                    chapter.move_step_count.saturating_add(steps.len() as u32);
                chapter.round = chapter.round.saturating_add(1);
            }
            OP_ENEMY_ROUND => chapter.round = chapter.round.saturating_add(1),
            OP_SUB_STATE => chapter.submarine_auto = request.arg1,
            OP_AMBUSH => {}
            OP_BOX => {
                response
                    .map_update
                    .push(collect_box(&mut chapter, request.group_id).ok_or(())?);
            }
            OP_REQUEST => {
                if let Some(group) = chapter
                    .main_group_list
                    .iter()
                    .find(|g| g.id == request.group_id)
                {
                    response.move_path.push(group.pos.clone());
                    response.ship_update = group.ship_list.clone();
                }
                response.map_update = chapter.cell_list.clone();
                response.cell_flag_list = chapter.cell_flag_list.clone();
            }
            _ => {}
        }
        if doc.chapter_session.is_some() && !store_chapter(doc, &chapter) {
            return Err(());
        }
        Ok(response)
    })?;
    match result {
        Ok(response) => Some(response),
        Err(StoreError::Rejected(())) => Some(OpResponse {
            result: 1,
            move_path: Vec::new(),
            map_update: Vec::new(),
            ship_update: Vec::new(),
            cell_flag_list: Vec::new(),
            auto_battle_time_update: Some(0),
        }),
        Err(StoreError::Persist(_)) => None,
    }
}

fn battle_group<'a>(
    chapter: &'a CurrentChapter,
    enemy_id: u32,
    ships: &[u32],
) -> Option<&'a ChapterGroup> {
    if ships.is_empty() {
        return None;
    }
    chapter.main_group_list.iter().find(|group| {
        ships
            .iter()
            .all(|id| group.ship_list.iter().any(|ship| ship.id == *id))
            && chapter.cell_list.iter().any(|cell| {
                cell.pos == group.pos
                    && cell.item_id == Some(enemy_id)
                    && [ENEMY, ELITE, BOSS].contains(&cell.item_type.unwrap_or(0))
                    && cell.item_flag == Some(0)
            })
    })
}

pub(crate) fn battle_fleet(doc: &PlayerDocument, enemy_id: u32, ships: &[u32]) -> bool {
    doc.chapter_session
        .as_ref()
        .and_then(|bytes| CurrentChapter::decode(bytes.as_slice()).ok())
        .is_some_and(|chapter| battle_group(&chapter, enemy_id, ships).is_some())
}

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, Deserialize)]
pub(crate) struct ScenarioBattle {
    chapter_id: u32,
    chapter_start: u32,
    fleet_id: u32,
    enemy_id: u32,
    row: u32,
    column: u32,
}

pub(crate) fn battle_oil(
    doc: &PlayerDocument,
    enemy_id: u32,
    ships: &[u32],
    config: &crate::player::gamedata::GameData,
    ship_cost: impl Fn(u32) -> (u64, u64),
) -> Option<(ScenarioBattle, u64, u64)> {
    let chapter = CurrentChapter::decode(doc.chapter_session.as_ref()?.as_slice()).ok()?;
    let group = battle_group(&chapter, enemy_id, ships)?;
    let battle = ScenarioBattle {
        chapter_id: chapter.id,
        chapter_start: chapter.start_time,
        fleet_id: group.id,
        enemy_id,
        row: group.pos.row,
        column: group.pos.column,
    };
    let template = config.world_config("chapter_template", chapter.id);
    if template.is_some_and(|row| num(row, "model", 0) == 5) {
        return Some((battle, 0, 0));
    }
    let (start, end) = group
        .ship_list
        .iter()
        .filter(|ship| ship.hp_rant > 0)
        .map(|ship| ship_cost(ship.id))
        .fold((0u64, 0u64), |(start, end), (a, b)| (start + a, end + b));
    let limit = if chapter.loop_flag == Some(1) {
        let boss = config
            .expedition(enemy_id)
            .is_some_and(|row| matches!(row.kind, Some(94 | 99)));
        template
            .and_then(|row| row.get("use_oil_limit"))
            .and_then(|limits| {
                limits
                    .get(usize::from(boss))
                    .or_else(|| limits.get(if boss { "2" } else { "1" }))
            })
            .and_then(Value::as_u64)
            .unwrap_or(9999)
    } else {
        9999
    };
    Some((battle, start, end.min(limit.saturating_sub(start))))
}

pub(crate) fn battle_is_boss(doc: &PlayerDocument, enemy_id: u32) -> bool {
    doc.chapter_session
        .as_ref()
        .and_then(|bytes| CurrentChapter::decode(bytes.as_slice()).ok())
        .is_some_and(|chapter| {
            chapter
                .cell_list
                .iter()
                .any(|cell| cell.item_id == Some(enemy_id) && cell.item_type == Some(BOSS))
        })
}

pub(crate) fn battle_flagship(doc: &PlayerDocument, enemy_id: u32) -> Option<u32> {
    let chapter = CurrentChapter::decode(doc.chapter_session.as_ref()?.as_slice()).ok()?;
    chapter
        .main_group_list
        .iter()
        .find(|group| {
            chapter.cell_list.iter().any(|cell| {
                cell.pos == group.pos && cell.item_id == Some(enemy_id) && cell.item_flag == Some(0)
            })
        })?
        .ship_list
        .first()
        .map(|ship| ship.id)
}

pub(crate) fn active_chapter_id(doc: &PlayerDocument) -> Option<u32> {
    Some(
        CurrentChapter::decode(doc.chapter_session.as_deref()?)
            .ok()?
            .id,
    )
}

pub(crate) fn settle_battle(
    doc: &mut PlayerDocument,
    enemy_id: u32,
    score: u32,
    stats: &[proto::Statisticsinfo],
) -> bool {
    let ids: Vec<u32> = stats.iter().map(|stat| stat.ship_id).collect();
    if ids.is_empty() || score > 4 {
        return false;
    }
    let Some(mut chapter) = doc
        .chapter_session
        .as_ref()
        .and_then(|bytes| CurrentChapter::decode(bytes.as_slice()).ok())
    else {
        return false;
    };
    let Some(group) = chapter.main_group_list.iter_mut().find(|group| {
        ids.iter()
            .any(|id| group.ship_list.iter().any(|ship| ship.id == *id))
            && chapter.cell_list.iter().any(|cell| {
                cell.pos == group.pos
                    && cell.item_id == Some(enemy_id)
                    && [ENEMY, ELITE, BOSS].contains(&cell.item_type.unwrap_or(0))
                    && cell.item_flag == Some(0)
            })
    }) else {
        return false;
    };
    for ship in &mut group.ship_list {
        if let Some(stat) = stats.iter().find(|stat| stat.ship_id == ship.id) {
            ship.hp_rant = stat.hp_rest.min(FULL_HP);
        }
    }
    group.bullet = group.bullet.saturating_sub(1);
    if score > 1 {
        group.kill_count = group.kill_count.saturating_add(1);
        let position = group.pos.clone();
        if let Some(cell) = chapter
            .cell_list
            .iter_mut()
            .find(|cell| cell.pos == position && cell.item_id == Some(enemy_id))
        {
            cell.item_flag = Some(1);
        }
        chapter.kill_count = chapter.kill_count.saturating_add(1);
        chapter.continuous_kill_count = chapter.continuous_kill_count.saturating_add(1);
    } else {
        chapter.continuous_kill_count = 0;
    }
    store_chapter(doc, &chapter)
}

fn complete_chapter_battle(
    chapter: &mut CurrentChapter,
    template: Option<&Value>,
) -> Vec<ChapterCell> {
    let defeated = chapter.main_group_list.iter().find_map(|group| {
        chapter
            .cell_list
            .iter()
            .find(|cell| {
                cell.pos.row == group.pos.row
                    && cell.pos.column == group.pos.column
                    && [ENEMY, ELITE, BOSS].contains(&cell.item_type.unwrap_or(0))
                    && cell.item_flag == Some(0)
            })
            .map(|cell| (cell.pos.row, cell.pos.column))
    });
    if let Some((row, column)) = defeated {
        if let Some(cell) = chapter
            .cell_list
            .iter_mut()
            .find(|cell| cell.pos.row == row && cell.pos.column == column)
        {
            cell.item_flag = Some(1);
            chapter.kill_count = chapter.kill_count.saturating_add(1);
        }
    } else if !chapter.main_group_list.iter().any(|group| {
        chapter.cell_list.iter().any(|cell| {
            cell.pos == group.pos
                && [ENEMY, ELITE, BOSS].contains(&cell.item_type.unwrap_or(0))
                && cell.item_flag == Some(1)
        })
    }) {
        return Vec::new();
    }
    let Some(template) = template else {
        return Vec::new();
    };
    let mut update = spawn_next_wave(chapter, template);
    if let Some(boss) = spawn_boss(chapter, template) {
        update.push(boss);
    }
    update
}

pub fn battle_result(
    ctx: &Ctx<'_>,
    commander: Commander,
    _request: BattleRequest,
) -> Option<BattleResponse> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let Some(bytes) = doc.chapter_session.as_ref() else {
            return Ok::<_, ()>(BattleResponse {
                map_update: Vec::new(),
            });
        };
        let Ok(mut chapter) = CurrentChapter::decode(bytes.as_slice()) else {
            return Ok(BattleResponse {
                map_update: Vec::new(),
            });
        };
        let previous_kill_count = chapter.kill_count;
        let template = ctx
            .gamedata
            .and_then(|data| data.chapter_templates.get(&chapter.id));
        let update = complete_chapter_battle(&mut chapter, template);
        if !update.is_empty() || chapter.kill_count != previous_kill_count {
            store_chapter(doc, &chapter);
        }
        Ok(BattleResponse { map_update: update })
    })?;
    result.ok()
}

pub fn update_custom_fleet(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: CustomFleetRequest,
) -> Option<CustomFleetResponse> {
    let Some(template) = ctx
        .gamedata
        .and_then(|config| config.chapter_templates.get(&request.id))
    else {
        return Some(CustomFleetResponse { result: 1 });
    };
    let Ok(fleet) = proto::FleetInfo::decode(request.fleet.as_slice()) else {
        return Some(CustomFleetResponse { result: 1 });
    };
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if !valid_fleet(&fleet, &owned(ctx, doc).ok_or(())?) {
            return Err(());
        }
        let formation = num(template, "formation", 1) as usize;
        let mut fleets = doc
            .chapter_elite
            .as_ref()
            .map(|state| state.fleets.clone())
            .unwrap_or_default();
        let encoded = fleet.encode_to_vec();
        if formation == 0 {
            return Err(());
        }
        if fleets.len() < formation {
            fleets.extend((fleets.len()..formation).map(|index| {
                proto::FleetInfo {
                    id: index as u32 + 1,
                    main_team: Vec::new(),
                    submarine_team: Vec::new(),
                    support_team: Vec::new(),
                }
                .encode_to_vec()
            }));
        }
        fleets[formation - 1] = encoded;
        doc.chapter_elite = Some(crate::chapter::elite::EliteFleets { fleets });
        Ok(())
    })?;
    Some(CustomFleetResponse {
        result: u32::from(result.is_err()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn created_account_starts_real_first_chapter() {
        let Ok(path) = std::env::var("SHOKAKU_TEST_GAMEDATA") else {
            eprintln!("skipped: SHOKAKU_TEST_GAMEDATA is not set");
            return;
        };
        let data = crate::player::gamedata::GameData::load(path).unwrap();
        let snapshot = crate::login::new_account::generate_created(
            crate::login::new_account::NewAccount {
                name: "Player".into(),
                ship_id: 301051,
                account_id: 77,
                now: 1_700_000_000,
            },
            &data,
            crate::login::Region::Jp,
        )
        .unwrap();
        let path =
            std::env::temp_dir().join(format!("shokaku-chapter-created-{}", std::process::id()));
        std::fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
        let player = crate::player::state::PlayerState::load(
            &path,
            crate::login::Region::Jp,
            crate::player::commander_lookup::AuthenticatedProfile {
                account_id: 77,
                commander_id: 77,
                level: 1,
            },
            snapshot.owned_ship_ids(),
        )
        .unwrap();
        let clock = crate::network::router::FixedClock(1_700_000_000);
        let ctx = Ctx {
            player_state: Some(&player),
            grant: None,
            snapshot: Some(&snapshot),
            gamedata: Some(&data),
            clock: &clock,
        };
        for payload in [vec![8, 1, 16, 1], vec![8, 11, 16, 2]] {
            let request = crate::protocol::Frame {
                marker: 0,
                packet_id: 12102,
                packet_index: 1,
                payload,
            };
            let response = player
                .respond_fleet_with_created_snapshot(&request, Some(77), Some(&snapshot), None)
                .unwrap();
            assert!(crate::fleet::formation::successful(
                &crate::protocol::read_frame(&mut response.as_slice())
                    .unwrap()
                    .unwrap()
            ));
        }
        let fleet = proto::FleetInfo {
            id: 1,
            main_team: vec![proto::TeamInfo {
                id: 1,
                ship_list: vec![1, 2],
                commander_main: None,
                commander_sub: None,
            }],
            submarine_team: vec![],
            support_team: vec![],
        };
        let response = tracking(
            &ctx,
            Commander(77),
            FleetRequest {
                id: 101,
                fleet: Some(fleet.encode_to_vec()),
                operation_item: None,
                loop_flag: None,
            },
        )
        .unwrap();
        assert_eq!(response.result, 0);
        let chapter = CurrentChapter::decode(response.current_chapter.unwrap().as_slice()).unwrap();
        let enemy = chapter
            .cell_list
            .iter()
            .find(|cell| cell.item_type == Some(ENEMY))
            .unwrap();
        assert_ne!(enemy.item_id, Some(0));
        let moved = operation(
            &ctx,
            Commander(77),
            OpRequest {
                act: OP_MOVE,
                group_id: 1,
                arg1: Some(enemy.pos.row),
                arg2: Some(enemy.pos.column),
                arg3: None,
                arg4: None,
                arg5: None,
            },
        )
        .unwrap();
        assert_eq!(moved.result, 0);
        let enemy_id = enemy.item_id.unwrap();
        let begin = crate::chapter::battle_packets::battle_begin(
            &ctx,
            Commander(77),
            proto::Cs40001 {
                system: 1,
                data: enemy_id,
                ship_id_list: vec![1, 2],
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(begin.result, 0);
        let finish = crate::chapter::battle_packets::battle_finish(
            &ctx,
            Commander(77),
            proto::Cs40003 {
                system: 1,
                data: enemy_id,
                key: begin.key.unwrap(),
                score: Some(4),
                statistics: [1, 2]
                    .into_iter()
                    .map(|ship_id| proto::Statisticsinfo {
                        ship_id,
                        hp_rest: 10000,
                        ..Default::default()
                    })
                    .collect(),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(finish.result, 0);
        assert_eq!(finish.ship_exp_list.len(), 2);
        assert!(!finish.drop_info.is_empty());
        let result = battle_result(&ctx, Commander(77), BattleRequest { arg: 0 }).unwrap();
        assert!(
            result
                .map_update
                .iter()
                .any(|cell| cell.item_type == Some(BOSS))
        );
        drop(player);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(format!("{}.lock", path.display()));
    }

    #[test]
    fn created_account_clears_first_chapter_and_unlocks_second() {
        let Ok(path) = std::env::var("SHOKAKU_TEST_GAMEDATA") else {
            eprintln!("skipped: SHOKAKU_TEST_GAMEDATA is not set");
            return;
        };
        let data = crate::player::gamedata::GameData::load(path).unwrap();
        let snapshot = crate::login::new_account::generate_created(
            crate::login::new_account::NewAccount {
                name: "Player".into(),
                ship_id: 301051,
                account_id: 77,
                now: 1_700_000_000,
            },
            &data,
            crate::login::Region::Jp,
        )
        .unwrap();
        let path =
            std::env::temp_dir().join(format!("shokaku-chapter-clear-{}", std::process::id()));
        std::fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
        let player = crate::player::state::PlayerState::load(
            &path,
            crate::login::Region::Jp,
            crate::player::commander_lookup::AuthenticatedProfile {
                account_id: 77,
                commander_id: 77,
                level: 1,
            },
            snapshot.owned_ship_ids(),
        )
        .unwrap();
        let clock = crate::network::router::FixedClock(1_700_000_000);
        let ctx = Ctx {
            player_state: Some(&player),
            grant: None,
            snapshot: Some(&snapshot),
            gamedata: Some(&data),
            clock: &clock,
        };
        for payload in [vec![8, 1, 16, 1], vec![8, 11, 16, 2]] {
            let request = crate::protocol::Frame {
                marker: 0,
                packet_id: 12102,
                packet_index: 1,
                payload,
            };
            let response = player
                .respond_fleet_with_created_snapshot(&request, Some(77), Some(&snapshot), None)
                .unwrap();
            assert!(crate::fleet::formation::successful(
                &crate::protocol::read_frame(&mut response.as_slice())
                    .unwrap()
                    .unwrap()
            ));
        }
        let fleet = proto::FleetInfo {
            id: 1,
            main_team: vec![proto::TeamInfo {
                id: 1,
                ship_list: vec![1, 2],
                commander_main: None,
                commander_sub: None,
            }],
            submarine_team: vec![],
            support_team: vec![],
        };
        let response = tracking(
            &ctx,
            Commander(77),
            FleetRequest {
                id: 101,
                fleet: Some(fleet.encode_to_vec()),
                operation_item: None,
                loop_flag: None,
            },
        )
        .unwrap();
        assert_eq!(response.result, 0);
        let chapter = CurrentChapter::decode(response.current_chapter.unwrap().as_slice()).unwrap();
        let enemy = chapter
            .cell_list
            .iter()
            .find(|cell| cell.item_type == Some(ENEMY))
            .unwrap();
        assert_ne!(enemy.item_id, Some(0));
        let moved = operation(
            &ctx,
            Commander(77),
            OpRequest {
                act: OP_MOVE,
                group_id: 1,
                arg1: Some(enemy.pos.row),
                arg2: Some(enemy.pos.column),
                arg3: None,
                arg4: None,
                arg5: None,
            },
        )
        .unwrap();
        assert_eq!(moved.result, 0);
        let enemy_id = enemy.item_id.unwrap();
        let begin = crate::chapter::battle_packets::battle_begin(
            &ctx,
            Commander(77),
            proto::Cs40001 {
                system: 1,
                data: enemy_id,
                ship_id_list: vec![1, 2],
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(begin.result, 0);
        let finish = crate::chapter::battle_packets::battle_finish(
            &ctx,
            Commander(77),
            proto::Cs40003 {
                system: 1,
                data: enemy_id,
                key: begin.key.unwrap(),
                score: Some(4),
                statistics: [1, 2]
                    .into_iter()
                    .map(|ship_id| proto::Statisticsinfo {
                        ship_id,
                        hp_rest: 10000,
                        ..Default::default()
                    })
                    .collect(),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(finish.result, 0);
        assert_eq!(finish.ship_exp_list.len(), 2);
        assert!(!finish.drop_info.is_empty());
        let result = battle_result(&ctx, Commander(77), BattleRequest { arg: 0 }).unwrap();
        assert!(
            result
                .map_update
                .iter()
                .any(|cell| cell.item_type == Some(BOSS))
        );
        let login = crate::protocol::Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 0,
            payload: vec![8, 1],
        };
        let projected = player
            .read(Some(77), |doc| {
                crate::login::projection::project_with_data(
                    &snapshot,
                    77,
                    &login,
                    doc,
                    1_700_000_000,
                    None,
                    &Default::default(),
                    Some(&data),
                )
            })
            .unwrap()
            .unwrap();
        let mut frames = projected.as_slice();
        let mut groups = BTreeSet::new();
        while let Some(frame) = crate::protocol::read_frame(&mut frames).unwrap() {
            if frame.packet_id == 17001 {
                groups.extend(
                    proto::Sc17001::decode(frame.payload.as_slice())
                        .unwrap()
                        .ship_info_list
                        .into_iter()
                        .map(|entry| entry.id),
                );
            }
        }
        assert!(groups.contains(&30105));
        assert!(groups.contains(&10601));
        assert!(groups.contains(&30705));
        let boss = result
            .map_update
            .iter()
            .find(|cell| cell.item_type == Some(BOSS))
            .unwrap();
        let moved = operation(
            &ctx,
            Commander(77),
            OpRequest {
                act: OP_MOVE,
                group_id: 1,
                arg1: Some(boss.pos.row),
                arg2: Some(boss.pos.column),
                arg3: None,
                arg4: None,
                arg5: None,
            },
        )
        .unwrap();
        assert_eq!(moved.result, 0);
        let boss_id = boss.item_id.unwrap();
        let begin = crate::chapter::battle_packets::battle_begin(
            &ctx,
            Commander(77),
            proto::Cs40001 {
                system: 1,
                data: boss_id,
                ship_id_list: vec![1, 2],
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(begin.result, 0);
        let finish = crate::chapter::battle_packets::battle_finish(
            &ctx,
            Commander(77),
            proto::Cs40003 {
                system: 1,
                data: boss_id,
                key: begin.key.unwrap(),
                score: Some(4),
                statistics: [1, 2]
                    .into_iter()
                    .map(|ship_id| proto::Statisticsinfo {
                        ship_id,
                        hp_rest: 10000,
                        ..Default::default()
                    })
                    .collect(),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(finish.result, 0);
        assert!(
            finish
                .ship_exp_list
                .iter()
                .all(|entry| entry.intimacy == 10000 && entry.energy == 0)
        );
        battle_result(&ctx, Commander(77), BattleRequest { arg: 0 }).unwrap();
        let retreat = operation(
            &ctx,
            Commander(77),
            OpRequest {
                act: OP_RETREAT,
                group_id: 0,
                arg1: None,
                arg2: None,
                arg3: None,
                arg4: None,
                arg5: None,
            },
        )
        .unwrap();
        assert_eq!(retreat.result, 0);
        let progress = player
            .read(Some(77), |doc| {
                proto::Chapterinfo::decode(doc.chapter_progress.get(&101).unwrap().as_slice())
                    .unwrap()
            })
            .unwrap();
        assert_eq!(progress.progress, 100);
        let next = tracking(
            &ctx,
            Commander(77),
            FleetRequest {
                id: 102,
                fleet: Some(
                    proto::FleetInfo {
                        id: 1,
                        main_team: vec![proto::TeamInfo {
                            id: 1,
                            ship_list: vec![1, 2],
                            commander_main: None,
                            commander_sub: None,
                        }],
                        submarine_team: vec![],
                        support_team: vec![],
                    }
                    .encode_to_vec(),
                ),
                operation_item: None,
                loop_flag: None,
            },
        )
        .unwrap();
        assert_eq!(next.result, 0);
        drop(player);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(format!("{}.lock", path.display()));
    }

    #[test]
    fn creates_playable_chapter_and_finds_walkable_path() {
        let row = serde_json::json!({"time":100,"ammo_total":5,"grids":[[0,0,true,1],[0,1,true,0],[0,2,true,6],[0,3,true,8]],"expedition_id_weight_list":[[101010,10]],"boss_refresh":1});
        let fleet = proto::FleetInfo {
            id: 1,
            main_team: vec![proto::TeamInfo {
                id: 1,
                ship_list: vec![77],
                commander_main: None,
                commander_sub: None,
            }],
            submarine_team: Vec::new(),
            support_team: Vec::new(),
        };
        let chapter = build_chapter(101, &row, fleet, 50).unwrap();
        assert_eq!(chapter.cell_list[2].item_type, Some(ENEMY));
        assert_eq!(chapter.main_group_list[0].ship_list[0].hp_rant, FULL_HP);
        let path = path(&chapter, (0, 0), (0, 2), &row).unwrap();
        assert_eq!(path, vec![(0, 1), (0, 2)]);
        assert_eq!(
            CurrentChapter::decode(chapter.encode_to_vec().as_slice())
                .unwrap()
                .id,
            101
        );
    }

    #[test]
    fn chapter_path_respects_restored_grid_flags() {
        let chapter = CurrentChapter::default();
        let legacy = serde_json::json!({"grids": [[0,0,null,1],[0,1,null,0],[0,2,null,6]]});
        let blocked = serde_json::json!({"grids": [[0,0,true,1],[0,1,false,0],[0,2,true,6]]});
        let oriented = serde_json::json!({"grids": [[0,0,true,1],[0,1,1,0],[0,2,true,6]]});
        assert_eq!(
            path(&chapter, (0, 0), (0, 2), &legacy),
            Some(vec![(0, 1), (0, 2)])
        );
        assert_eq!(path(&chapter, (0, 0), (0, 2), &blocked), None);
        assert_eq!(path(&chapter, (0, 0), (0, 2), &oriented), None);
        assert_eq!(
            path(&chapter, (0, 2), (0, 0), &oriented),
            Some(vec![(0, 1), (0, 0)])
        );
    }

    #[test]
    fn battle_completion_advances_wave_then_spawns_boss() {
        let template = serde_json::json!({
            "grids": [[0,0,true,1],[0,1,true,6],[0,2,true,6],[0,3,true,8]],
            "enemy_refresh": [1,1],
            "elite_refresh": [0,0],
            "boss_refresh": 2,
            "expedition_id_weight_list": [[101010,1],[101011,1]],
            "boss_expedition_id": [101000]
        });
        let fleet = proto::FleetInfo {
            id: 1,
            main_team: vec![proto::TeamInfo {
                id: 1,
                ship_list: vec![77],
                commander_main: None,
                commander_sub: None,
            }],
            submarine_team: Vec::new(),
            support_team: Vec::new(),
        };
        let mut chapter = build_chapter(101, &template, fleet, 50).unwrap();
        let first = chapter
            .cell_list
            .iter_mut()
            .find(|cell| cell.item_type == Some(ENEMY))
            .unwrap();
        first.item_flag = Some(1);
        chapter.kill_count = 1;
        let next = spawn_next_wave(&mut chapter, &template);
        assert_eq!(next.len(), 1);
        assert_eq!(next[0].item_type, Some(ENEMY));
        assert_eq!(
            next[0].item_id,
            Some(101010 + chapter_random_index(101, 1, 2) as u32)
        );
        assert_eq!(spawn_boss(&mut chapter, &template), None);

        let second = chapter
            .cell_list
            .iter_mut()
            .find(|cell| cell.item_type == Some(ENEMY) && cell.item_flag == Some(0))
            .unwrap();
        second.item_flag = Some(1);
        chapter.kill_count = 2;
        assert!(spawn_next_wave(&mut chapter, &template).is_empty());
        let boss = spawn_boss(&mut chapter, &template).unwrap();
        assert_eq!(boss.item_type, Some(BOSS));
        assert_eq!(boss.item_id, Some(101000));
        assert_eq!(spawn_boss(&mut chapter, &template), None);
    }

    #[test]
    fn scenario_battle_persists_hp_ammo_and_enemy_before_wave_update() {
        let template = serde_json::json!({
            "grids": [[0,0,true,1],[0,1,true,6],[0,2,true,8]],
            "enemy_refresh": [1], "boss_refresh": 1,
            "expedition_id_weight_list": [[101010,1]], "boss_expedition_id": [101000]
        });
        let fleet = proto::FleetInfo {
            id: 1,
            main_team: vec![proto::TeamInfo {
                id: 1,
                ship_list: vec![77],
                commander_main: None,
                commander_sub: None,
            }],
            submarine_team: Vec::new(),
            support_team: Vec::new(),
        };
        let mut chapter = build_chapter(101, &template, fleet, 50).unwrap();
        chapter.main_group_list[0].pos = pos(0, 1);
        let mut doc = PlayerDocument {
            chapter_session: Some(chapter.encode_to_vec()),
            ..Default::default()
        };
        assert!(battle_fleet(&doc, 101010, &[77]));
        assert!(!battle_fleet(&doc, 101010, &[78]));
        let stats = vec![
            proto::Statisticsinfo {
                ship_id: 77,
                damage_cause: 20,
                damage_caused: 0,
                hp_rest: 7000,
                max_damage_once: 0,
                ship_gear_score: 0,
            },
            proto::Statisticsinfo {
                ship_id: 78,
                damage_cause: 10,
                damage_caused: 0,
                hp_rest: 8000,
                max_damage_once: 0,
                ship_gear_score: 0,
            },
        ];
        assert!(settle_battle(&mut doc, 101010, 4, &stats));
        assert!(!settle_battle(&mut doc, 101010, 4, &stats));
        let mut saved = CurrentChapter::decode(doc.chapter_session.unwrap().as_slice()).unwrap();
        assert_eq!(saved.main_group_list[0].ship_list[0].hp_rant, 7000);
        assert_eq!(saved.main_group_list[0].bullet, 4);
        assert_eq!(saved.kill_count, 1);
        assert_eq!(saved.cell_list[1].item_flag, Some(1));
        assert_eq!(
            complete_chapter_battle(&mut saved, Some(&template))[0].item_id,
            Some(101000)
        );
        assert_eq!(saved.kill_count, 1);
    }

    #[test]
    fn battle_result_disables_the_engaged_enemy_and_counts_one_win() {
        let template = serde_json::json!({
            "grids": [[0,0,true,1],[0,1,true,6]],
            "expedition_id_weight_list": [[101010,1]]
        });
        let fleet = proto::FleetInfo {
            id: 1,
            main_team: vec![proto::TeamInfo {
                id: 1,
                ship_list: vec![77],
                commander_main: None,
                commander_sub: None,
            }],
            submarine_team: Vec::new(),
            support_team: Vec::new(),
        };
        let mut chapter = build_chapter(101, &template, fleet, 50).unwrap();
        let enemy = chapter
            .cell_list
            .iter()
            .find(|cell| cell.item_type == Some(ENEMY))
            .unwrap();
        let enemy_pos = (enemy.pos.row, enemy.pos.column);
        chapter.main_group_list[0].pos = pos(enemy_pos.0, enemy_pos.1);

        assert!(complete_chapter_battle(&mut chapter, Some(&template)).is_empty());
        assert_eq!(chapter.kill_count, 1);
        assert_eq!(
            chapter
                .cell_list
                .iter()
                .find(|cell| (cell.pos.row, cell.pos.column) == enemy_pos)
                .unwrap()
                .item_flag,
            Some(1)
        );
        assert!(complete_chapter_battle(&mut chapter, Some(&template)).is_empty());
        assert_eq!(chapter.kill_count, 1);
    }

    #[test]
    fn box_operation_clears_the_collected_cell_for_map_update() {
        let mut chapter = CurrentChapter {
            id: 1,
            time: 0,
            cell_list: vec![ChapterCell {
                pos: pos(2, 3),
                item_type: Some(BOX_CELL),
                item_id: Some(9001),
                item_flag: Some(0),
                item_data: Some(0),
                extra_id: None,
            }],
            main_group_list: vec![ChapterGroup {
                id: 7,
                ship_list: Vec::new(),
                pos: pos(2, 3),
                step_count: 0,
                bullet: 0,
                start_pos: pos(2, 3),
                commander_list: Vec::new(),
                move_step_down: 0,
                kill_count: 0,
                fleet_id: 1,
                vision_lv: 0,
            }],
            round: 0,
            submarine_auto: None,
            model_act_count: None,
            loop_flag: None,
            cell_flag_list: Vec::new(),
            chapter_hp: 0,
            kill_count: 0,
            init_ship_count: 0,
            continuous_kill_count: 0,
            move_step_count: 0,
            start_time: 0,
        };

        let update = collect_box(&mut chapter, 7).unwrap();
        assert_eq!(update.item_type, Some(NONE));
        assert_eq!(chapter.cell_list[0].item_id, Some(0));
        assert_eq!(collect_box(&mut chapter, 7), None);
    }

    #[test]
    fn fleet_validation_checks_ownership_and_duplicates() {
        let fleet = proto::FleetInfo {
            id: 1,
            main_team: vec![proto::TeamInfo {
                id: 1,
                ship_list: vec![7, 8],
                commander_main: None,
                commander_sub: None,
            }],
            submarine_team: Vec::new(),
            support_team: Vec::new(),
        };
        assert!(valid_fleet(&fleet, &BTreeSet::from([7, 8])));
        assert!(!valid_fleet(&fleet, &BTreeSet::from([7])));
    }

    #[test]
    fn saved_session_deserialization_rejects_malformed_state() {
        #[derive(Deserialize, serde::Serialize)]
        struct Saved {
            #[serde(deserialize_with = "deserialize_session")]
            chapter_session: Option<Vec<u8>>,
        }

        let chapter = build_chapter(
            101,
            &serde_json::json!({"grids":[[0,0,true,1]],"enemy_refresh":[0]}),
            proto::FleetInfo {
                id: 1,
                main_team: vec![proto::TeamInfo {
                    id: 1,
                    ship_list: vec![7],
                    commander_main: None,
                    commander_sub: None,
                }],
                submarine_team: Vec::new(),
                support_team: Vec::new(),
            },
            10,
        )
        .unwrap();
        let saved = Saved {
            chapter_session: Some(chapter.encode_to_vec()),
        };
        let serialized = serde_json::to_value(&saved).unwrap();
        let restored: Saved = serde_json::from_value(serialized).unwrap();
        assert_eq!(
            CurrentChapter::decode(restored.chapter_session.unwrap().as_slice())
                .unwrap()
                .id,
            101
        );
        let malformed = serde_json::json!({"chapter_session":[255]});
        assert!(serde_json::from_value::<Saved>(malformed).is_err());
    }
}
