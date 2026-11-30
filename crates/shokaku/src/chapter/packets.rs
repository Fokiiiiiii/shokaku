use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::{Packet, Required},
    player::{document::PlayerDocument, gamedata::GameData, store::StoreError},
};
use prost::Message;
use serde::Deserialize;
use serde_json::Value;
use shokaku_core::proto;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

const MAX_SESSION_BYTES: usize = 2_000_000;
const FULL_HP: u32 = 10_000;
const NONE: u32 = 0;
const BOX_CELL: u32 = 2;
const AMBUSH: u32 = 5;
const ENEMY: u32 = 6;
const STORY: u32 = 9;
const ELITE: u32 = 4;
const BOSS: u32 = 8;
const OP_RETREAT: u32 = 0;
const OP_MOVE: u32 = 1;
const OP_BOX: u32 = 2;
const OP_AMBUSH: u32 = 4;
const OP_STRATEGY: u32 = 5;
const OP_REPAIR: u32 = 6;
const OP_SUPPLY: u32 = 7;
const OP_ENEMY_ROUND: u32 = 8;
const OP_SUB_STATE: u32 = 9;
const OP_STORY: u32 = 10;
const OP_BARRIER: u32 = 16;
const OP_SUB_TELEPORT: u32 = 19;
const OP_PRE_CLEAR: u32 = 30;
const OP_SUB_STRIKE: u32 = 31;
const OP_REQUEST: u32 = 49;
const OP_SKIP_BATTLE: u32 = 99;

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
    #[prost(message, repeated, tag = "5")]
    fleet_duties: Vec<FleetDuty>,
}
impl Required for FleetRequest {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, Message)]
struct FleetDuty {
    #[prost(uint32, required, tag = "1")]
    key: u32,
    #[prost(uint32, required, tag = "2")]
    value: u32,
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
    #[prost(message, repeated, tag = "3")]
    drop_list: Vec<proto::Dropinfo>,
    #[prost(message, repeated, tag = "15")]
    extra_drop_list: Vec<proto::Dropinfo>,
    #[prost(uint32, repeated, packed = "false", tag = "11")]
    buff_list: Vec<u32>,
    #[prost(message, repeated, tag = "4")]
    map_update: Vec<ChapterCell>,
    #[prost(message, repeated, tag = "5")]
    ship_update: Vec<ChapterShip>,
    #[prost(message, repeated, tag = "7")]
    ai_act_list: Vec<TacticAction>,
    #[prost(message, repeated, tag = "14")]
    cell_flag_list: Vec<CellFlag>,
    #[prost(uint32, optional, tag = "16")]
    auto_battle_time_update: Option<u32>,
}

#[derive(Clone, PartialEq, Message)]
struct TacticAction {
    #[prost(message, required, tag = "1")]
    ai_pos: ChapterPos,
    #[prost(message, optional, tag = "3")]
    target_pos: Option<ChapterPos>,
    #[prost(message, repeated, tag = "5")]
    map_update: Vec<ChapterCell>,
    #[prost(uint32, optional, tag = "8")]
    act_type: Option<u32>,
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
struct StrategyCount {
    #[prost(uint32, required, tag = "1")]
    id: u32,
    #[prost(uint32, required, tag = "3")]
    count: u32,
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
    #[prost(message, repeated, tag = "6")]
    used_strategies: Vec<StrategyCount>,
    #[prost(message, repeated, tag = "5")]
    box_strategies: Vec<StrategyCount>,
    #[prost(uint32, repeated, packed = "false", tag = "7")]
    strategy_ids: Vec<u32>,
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
    #[prost(uint32, repeated, packed = "false", tag = "9")]
    operation_buff: Vec<u32>,
    #[prost(uint32, optional, tag = "10")]
    model_act_count: Option<u32>,
    #[prost(uint32, repeated, packed = "false", tag = "11")]
    buff_list: Vec<u32>,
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
    #[prost(message, repeated, tag = "21")]
    fleet_duties: Vec<FleetDuty>,
    #[prost(uint32, required, tag = "22")]
    move_step_count: u32,
    #[prost(message, repeated, tag = "23")]
    submarine_group_list: Vec<ChapterGroup>,
    #[prost(message, repeated, tag = "24")]
    support_group_list: Vec<ChapterGroup>,
    #[prost(uint32, required, tag = "25")]
    start_time: u32,
    #[prost(uint32, optional, tag = "26")]
    last_group: Option<u32>,
    #[prost(uint32, optional, tag = "27")]
    sub_strike_score: Option<u32>,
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
    spawned.extend(spawn_boxes(chapter, template, wave));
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
    let mut sub_born = Vec::new();
    let mut enemy_cells = Vec::new();
    let mut boss_cells = Vec::new();
    for grid in grids {
        let fields = grid.as_array()?;
        let r = u32::try_from(fields.first()?.as_u64()?).ok()?;
        let c = u32::try_from(fields.get(1)?.as_u64()?).ok()?;
        let kind = u32::try_from(fields.get(3)?.as_u64()?).ok()?;
        let mut cell = ChapterCell {
            pos: pos(r, c),
            item_type: Some(NONE),
            item_id: Some(0),
            item_flag: Some(0),
            item_data: Some(0),
            extra_id: Some(0),
        };
        match kind {
            1 => born.push(pos(r, c)),
            3 => set_attachment(&mut cell, 3, num(row, "ammo_total", 5)),
            6 => enemy_cells.push((r, c)),
            8 => boss_cells.push((r, c)),
            16 => sub_born.push(pos(r, c)),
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
    let main_count = teams.len();
    let sub_count = fleet
        .submarine_team
        .iter()
        .filter(|team| !team.ship_list.is_empty())
        .count();
    let mut ship_count = 0;
    for (index, team) in teams
        .into_iter()
        .chain(
            fleet
                .submarine_team
                .into_iter()
                .filter(|t| !t.ship_list.is_empty()),
        )
        .chain(
            fleet
                .support_team
                .into_iter()
                .filter(|t| !t.ship_list.is_empty()),
        )
        .enumerate()
    {
        let start = if index < main_count {
            born.get(index)
        } else if index < main_count + sub_count {
            sub_born.get(index - main_count)
        } else {
            born.first()
        }
        .or_else(|| born.first())
        .cloned()
        .unwrap_or_else(|| pos(0, 0));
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
            strategy_ids: Vec::new(),
            used_strategies: Vec::new(),
            box_strategies: Vec::new(),
            bullet: num(
                row,
                if index < main_count {
                    "ammo_total"
                } else {
                    "ammo_submarine"
                },
                5,
            ),
            start_pos: start,
            commander_list: commanders,
            move_step_down: 0,
            kill_count: 0,
            fleet_id: team.id,
            vision_lv: 0,
        });
    }
    let support_group_list = groups.split_off(main_count + sub_count);
    let submarine_group_list = groups.split_off(main_count);
    Some(CurrentChapter {
        id,
        time: now.saturating_add(num(row, "time", 86_400)),
        cell_list: cells,
        main_group_list: groups,
        round: 0,
        submarine_auto: Some(1),
        operation_buff: Vec::new(),
        model_act_count: Some(0),
        buff_list: Vec::new(),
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
        fleet_duties: Vec::new(),
        move_step_count: 0,
        submarine_group_list,
        support_group_list,
        start_time: now,
        last_group: None,
        sub_strike_score: None,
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
    if !doc.chapter_auto_records.is_empty() || !doc.chapter_clear_days.is_empty() {
        let mut packet = proto::Sc13001::decode(payload.as_slice()).ok()?;
        packet
            .chapter_auto_record_list
            .retain(|entry| entry.r#type != 1 || !doc.chapter_auto_records.contains_key(&entry.id));
        packet
            .chapter_auto_record_list
            .extend(doc.chapter_auto_records.iter().map(|(&id, &seconds)| {
                proto::ChapterAutoRecord {
                    r#type: 1,
                    id,
                    seconds,
                }
            }));
        let day = crate::meowfficer::economy::day(now, &doc.region);
        for entry in &mut packet.chapter_list {
            if doc
                .chapter_clear_days
                .get(&entry.id)
                .is_some_and(|&saved| saved != day)
            {
                entry.today_defeat_count = 0;
            }
        }
        payload = packet.encode_to_vec();
    }
    Some(payload)
}

pub(crate) fn project_hard_daily(
    payload: &[u8],
    doc: &PlayerDocument,
    now: u32,
) -> Option<Vec<u8>> {
    let mut packet = proto::Sc13201::decode(payload).ok()?;
    let day = crate::meowfficer::economy::day(now, &doc.region);
    if let Some((saved, count)) = doc.chapter_daily {
        packet.elite_expedition_count = if saved == day { count } else { 0 };
    }
    packet
        .chapter_count_list
        .retain(|entry| !doc.chapter_clear_days.contains_key(&entry.id));
    packet
        .chapter_count_list
        .extend(doc.chapter_clear_days.iter().filter_map(|(&id, &saved)| {
            if saved != day {
                return None;
            }
            let progress =
                proto::Chapterinfo::decode(doc.chapter_progress.get(&id)?.as_slice()).ok()?;
            Some(proto::ExpeditionDailyCount {
                id,
                count: progress.today_defeat_count,
            })
        }));
    Some(packet.encode_to_vec())
}

pub(crate) fn repair_count(doc: &PlayerDocument, now: u32, baseline: Option<&[u8]>) -> u32 {
    let day = crate::meowfficer::economy::day(now, &doc.region);
    match doc.chapter_repairs {
        Some((saved, count)) if saved == day => count,
        Some(_) => 0,
        None => baseline
            .and_then(crate::wire::WireMessage::parse)
            .and_then(|packet| u32::try_from(packet.last_varint(1)?).ok())
            .unwrap_or(0),
    }
}

fn operation_cost_percent(data: &crate::player::gamedata::GameData, buffs: &[u32]) -> u64 {
    let total = buffs
        .iter()
        .filter_map(|&id| {
            let row = data.world_config("benefit_buff_template", id)?;
            (row.get("benefit_type")?.as_str()? == "more_oil").then_some(())?;
            let value = row.get("benefit_effect")?;
            value.as_i64().or_else(|| value.as_str()?.parse().ok())
        })
        .sum::<i64>();
    (100 + total).max(100) as u64
}

fn sortie_buffs(data: &crate::player::gamedata::GameData, item: u32) -> Option<Vec<u32>> {
    if item == 0 {
        return Some(Vec::new());
    }
    let item = data.item(item)?;
    if item.usage.as_deref() != Some("usage_special_operation") {
        return None;
    }
    let args = item.usage_arg.as_ref()?;
    let parsed;
    let args = if let Some(args) = args.as_str() {
        parsed = serde_json::from_str::<Value>(args).ok()?;
        &parsed
    } else {
        args
    };
    let buffs: Vec<_> = args
        .as_array()?
        .iter()
        .map(|value| u32::try_from(value.as_u64()?).ok())
        .collect::<Option<_>>()?;
    (!buffs.is_empty()
        && buffs
            .iter()
            .all(|&id| data.world_config("benefit_buff_template", id).is_some()))
    .then_some(buffs)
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
    let data = ctx.gamedata?;
    let item = request.operation_item.unwrap_or(0);
    let is_support_sub = num(template, "support_group_num", 0) > 0
        && fleet
            .support_team
            .iter()
            .any(|team| !team.ship_list.is_empty())
        && template
            .get("misc_arg")
            .and_then(Value::as_array)
            .is_some_and(|args| {
                args.iter().any(|arg| {
                    arg.get(0).and_then(Value::as_str) == Some("submarine_support")
                        && arg
                            .get(1)
                            .is_some_and(|value| !value.is_null() && value.as_bool() != Some(false))
                })
            });
    let support_oil = if is_support_sub {
        data.gameset("submarine_support_oil_consume")
            .and_then(|row| u32::try_from(row.key_value).ok())
            .unwrap_or(0)
    } else {
        0
    };
    let inventory =
        Inventory::from_login(ctx.snapshot?.payload(11003)?, ctx.snapshot?.payload(15001)?)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if doc.chapter_session.is_some() || !valid_fleet(&fleet, &owned(ctx, doc).ok_or(())?) {
            return Err(());
        }
        let mut chapter =
            build_chapter(request.id, template, fleet, ctx.clock.unix_seconds()).ok_or(())?;
        chapter.operation_buff = sortie_buffs(data, item).ok_or(())?;
        let oil = u64::from(num(template, "oil", 0) + support_oil)
            * operation_cost_percent(data, &chapter.operation_buff)
            / 100;
        doc.chapter_battle_update.clear();
        let mut costs = vec![Cost {
            kind: DropKind::Resource,
            id: 2,
            count: oil,
        }];
        if item != 0 {
            costs.push(Cost {
                kind: DropKind::Item,
                id: item,
                count: 1,
            });
        }
        let ledger = doc.inventory.clone().unwrap_or_default();
        doc.inventory = Some(inventory.spend(&ledger, &costs).map_err(|_| ())?);
        crate::chapter::remaster_tickets::spend(
            doc,
            &campaign,
            data,
            ctx.clock.unix_seconds(),
            crate::chapter::remaster_tickets::campaign_cost(data, request.id),
        )?;
        if let Some(flag) = request.loop_flag {
            chapter.loop_flag = Some(flag);
        }
        initialize_encounters(&mut chapter, template, data);
        let roster = crate::login::roster::Roster::new(ctx.snapshot.ok_or(())?, ctx.grant, doc)
            .with_ship_index();
        for group in &mut chapter.main_group_list {
            group.bullet = fleet_ammo(group, template, data, &roster, false);
        }
        for group in &mut chapter.submarine_group_list {
            group.bullet = fleet_ammo(group, template, data, &roster, true);
        }
        chapter.fleet_duties = request.fleet_duties;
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
                .is_some_and(|cell| {
                    let active = !matches!(cell.item_flag, Some(1 | 4));
                    active
                        && ((cell.item_type == Some(BOX_CELL) && cell.item_id == Some(20001))
                            || (cell.item_type == Some(STORY) && cell.item_data == Some(2))
                            || (cell.item_type.unwrap_or(0) != NONE && next != goal))
                })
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
        .filter(|cell| cell.item_type == Some(BOX_CELL) && cell.item_flag == Some(0))?;
    let collected = cell.clone();
    set_attachment(cell, NONE, 0);
    cell.extra_id = Some(0);
    Some(collected)
}

fn repair_group(group: &mut ChapterGroup, amount: u32, updates: &mut Vec<ChapterShip>) {
    for ship in &mut group.ship_list {
        if ship.hp_rant < FULL_HP && (ship.hp_rant != 0 || amount == FULL_HP) {
            ship.hp_rant = ship.hp_rant.saturating_add(amount).min(FULL_HP);
            updates.push(ship.clone());
        }
    }
}

fn consume_strategy(group: &mut ChapterGroup, id: u32) {
    if let Some(row) = group.used_strategies.iter_mut().find(|row| row.id == id) {
        row.count = row.count.saturating_add(1);
    } else {
        group.used_strategies.push(StrategyCount { id, count: 1 });
    }
}

fn apply_targeted_strategy(
    chapter: &mut CurrentChapter,
    template: &Value,
    request: &OpRequest,
    available: impl Fn(&ChapterGroup, u32) -> u32,
) -> Option<TacticAction> {
    let id = request.arg1?;
    let support = matches!(id, 1000 | 1001);
    let groups = if support {
        &mut chapter.support_group_list
    } else {
        &mut chapter.main_group_list
    };
    let group = groups.iter_mut().find(|g| g.id == request.group_id)?;
    let spent = group
        .used_strategies
        .iter()
        .find(|row| row.id == id)
        .map_or(0, |row| row.count);
    if spent >= available(group, id) {
        return None;
    }
    let walkable = |point: &ChapterPos| {
        template
            .get("grids")
            .and_then(Value::as_array)
            .is_some_and(|grids| {
                grids.iter().any(|grid| {
                    grid.get(0).and_then(Value::as_u64) == Some(u64::from(point.row))
                        && grid.get(1).and_then(Value::as_u64) == Some(u64::from(point.column))
                        && grid.get(2).and_then(Value::as_bool) != Some(false)
                })
            })
    };
    let target = pos(request.arg2?, request.arg3?);
    if !walkable(&target) {
        return None;
    }
    let mut action = TacticAction {
        ai_pos: group.pos.clone(),
        target_pos: Some(target.clone()),
        act_type: Some(3),
        ..Default::default()
    };
    match id {
        18 | 1000 => {
            for cell in &mut chapter.cell_list {
                let in_area = cell.pos == target
                    || (id == 1000
                        && cell.pos.column == target.column
                        && cell.pos.row.checked_add(1) == Some(target.row));
                if in_area
                    && cell.item_flag == Some(0)
                    && matches!(cell.item_type, Some(ELITE | ENEMY))
                {
                    let previous = cell.item_data.unwrap_or(0);
                    cell.item_data = Some(previous.saturating_add(2000).min(9000).max(previous));
                    action.map_update.push(cell.clone());
                }
            }
        }
        1001 => {
            let destination = pos(request.arg4?, request.arg5?);
            if !walkable(&destination)
                || target
                    .row
                    .abs_diff(destination.row)
                    .saturating_add(target.column.abs_diff(destination.column))
                    != 1
                || chapter
                    .main_group_list
                    .iter()
                    .chain(&chapter.submarine_group_list)
                    .any(|g| g.pos == destination)
            {
                return None;
            }
            let source_index = chapter.cell_list.iter().position(|cell| {
                cell.pos == target
                    && cell.item_flag == Some(0)
                    && matches!(cell.item_type, Some(ELITE | ENEMY))
            })?;
            let destination_index = chapter
                .cell_list
                .iter()
                .position(|cell| cell.pos == destination && cell.item_type == Some(NONE))?;
            let mut moved = chapter.cell_list[source_index].clone();
            set_attachment(&mut chapter.cell_list[source_index], NONE, 0);
            moved.pos = destination.clone();
            chapter.cell_list[destination_index] = moved.clone();
            action.act_type = Some(4);
            action.target_pos = Some(destination);
            action.map_update.push(moved);
        }
        _ => return None,
    }
    let groups = if support {
        &mut chapter.support_group_list
    } else {
        &mut chapter.main_group_list
    };
    consume_strategy(groups.iter_mut().find(|g| g.id == request.group_id)?, id);
    Some(action)
}

#[cfg(test)]
#[test]
fn targeted_tactics_use_the_correct_group_and_persist_the_map_and_uses() {
    let fleet = |id| ChapterGroup {
        id,
        ..Default::default()
    };
    let cell = |row, column, kind| ChapterCell {
        pos: pos(row, column),
        item_type: Some(kind),
        item_flag: Some(0),
        ..Default::default()
    };
    let mut chapter = CurrentChapter {
        main_group_list: vec![fleet(1)],
        support_group_list: vec![fleet(2)],
        cell_list: vec![cell(1, 0, ENEMY), cell(0, 0, ELITE), cell(1, 1, NONE)],
        ..Default::default()
    };
    let template = serde_json::json!({"grids": [[1,0,true], [0,0,true], [1,1,true]]});
    let available = |_: &ChapterGroup, _: u32| 1;
    let mut request = OpRequest {
        act: OP_STRATEGY,
        group_id: 1,
        arg1: Some(18),
        arg2: Some(1),
        arg3: Some(0),
        ..Default::default()
    };
    let action = apply_targeted_strategy(&mut chapter, &template, &request, available).unwrap();
    assert_eq!(action.act_type, Some(3));
    assert_eq!(action.map_update.len(), 1);
    assert_eq!(action.map_update[0].item_data, Some(2000));
    let mut chapter = CurrentChapter::decode(chapter.encode_to_vec().as_slice()).unwrap();
    assert!(apply_targeted_strategy(&mut chapter, &template, &request, available).is_none());
    request.arg1 = Some(1000);
    assert!(apply_targeted_strategy(&mut chapter, &template, &request, available).is_none());
    request.group_id = 2;
    let action = apply_targeted_strategy(&mut chapter, &template, &request, available).unwrap();
    assert_eq!(action.map_update.len(), 2);
    assert_eq!(chapter.cell_list[0].item_data, Some(4000));
    request.arg1 = Some(1001);
    request.arg4 = Some(1);
    request.arg5 = Some(1);
    let action = apply_targeted_strategy(&mut chapter, &template, &request, available).unwrap();
    assert_eq!(action.act_type, Some(4));
    assert_eq!(chapter.cell_list[0].item_type, Some(NONE));
    assert_eq!(chapter.cell_list[2].item_data, Some(4000));
}

fn json_number(value: Option<&Value>) -> Option<u32> {
    u32::try_from(value?.as_u64()?).ok()
}

fn json_pos(value: &Value) -> Option<ChapterPos> {
    Some(pos(json_number(value.get(0))?, json_number(value.get(1))?))
}

fn initialize_encounters(chapter: &mut CurrentChapter, template: &Value, data: &GameData) {
    spawn_boxes(chapter, template, 0);
    if let Some(events) = data.world_config("map_event_list", chapter.id) {
        let event_list = if chapter.loop_flag == Some(1) {
            "event_list_loop"
        } else {
            "event_list"
        };
        for id in values(events, event_list) {
            let Some(event) = data.world_config("map_event_template", id) else {
                continue;
            };
            let Some(position) = event.get("address").and_then(json_pos) else {
                continue;
            };
            let (flag, kind) = match (num(event, "preinstall", u32::MAX), num(event, "type", 0)) {
                (0, 1) if num(event, "memory", 0) != 0 => (0, 1),
                (3, kind @ (2 | 3)) => (3, kind),
                _ => continue,
            };
            if let Some(cell) = chapter
                .cell_list
                .iter_mut()
                .find(|cell| cell.pos == position && cell.item_type == Some(NONE))
            {
                set_attachment(cell, STORY, id);
                cell.item_flag = Some(flag);
                cell.item_data = Some(kind);
            }
        }
    }
}

fn spawn_boxes(chapter: &mut CurrentChapter, template: &Value, wave: usize) -> Vec<ChapterCell> {
    let count = values(template, "box_refresh")
        .get(wave)
        .copied()
        .unwrap_or(0);
    let mut updates = Vec::new();
    for entry in template
        .get("box_list")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if updates.len() >= count as usize {
            break;
        }
        if let Some(position) = json_pos(entry)
            && let Some(ids) = entry
                .get(2)
                .and_then(Value::as_array)
                .filter(|ids| !ids.is_empty())
            && let Some(id) = json_number(ids.get(wave % ids.len()))
            && let Some(cell) = chapter
                .cell_list
                .iter_mut()
                .find(|cell| cell.pos == position && cell.item_type == Some(NONE))
        {
            set_attachment(cell, BOX_CELL, id);
            updates.push(cell.clone());
        }
    }
    updates
}

fn fleet_ammo(
    group: &ChapterGroup,
    template: &Value,
    data: &GameData,
    roster: &crate::login::roster::Roster<'_>,
    submarine: bool,
) -> u32 {
    let category = |ship: &proto::Shipinfo| match data
        .ship_statistics(ship.template_id)
        .and_then(|stats| stats.kind)
    {
        Some(1 | 2 | 3 | 9 | 11 | 18 | 19 | 20 | 23) => 1,
        Some(4 | 5 | 6 | 7 | 10 | 12 | 13 | 21 | 24) => 2,
        Some(8 | 17 | 22) => 3,
        _ => 0,
    };
    let ships: Vec<_> = group
        .ship_list
        .iter()
        .filter_map(|member| roster.effective_ship(member.id))
        .collect();
    let bonuses = ships.iter().map(|ship| {
        let kind = category(ship);
        let team_size = ships.iter().filter(|other| category(other) == kind).count() as u32;
        ship_ammo(data, ship, team_size)
    });
    if submarine {
        bonuses.fold(num(template, "ammo_submarine", 5), u32::saturating_add)
    } else {
        num(template, "ammo_total", 5).saturating_add(bonuses.max().unwrap_or(0))
    }
}

fn ship_ammo(data: &GameData, ship: &proto::Shipinfo, team_size: u32) -> u32 {
    let mut ammo = data
        .ship_statistics(ship.template_id)
        .map_or(0, |row| row.ammo);
    let mut skills: BTreeMap<_, _> = ship
        .skill_id_list
        .iter()
        .map(|skill| (skill.skill_id, skill.skill_lv))
        .collect();
    for equip in ship.equip_info_list.iter().filter(|equip| equip.id != 0) {
        if let Some(row) = data.world_config("equip_data_statistics", equip.id) {
            ammo =
                ammo.saturating_add(row.get("equip_parameters").map_or(0, |p| num(p, "ammo", 0)));
            if let Some(skill) = row.get("skill_id").and_then(|rows| rows.get(0))
                && let Some((id, level)) = json_number(skill.get(0)).zip(json_number(skill.get(1)))
            {
                skills.insert(id, level);
            }
        }
    }
    for (id, level) in skills {
        if let Some(row) = id
            .checked_mul(100)
            .and_then(|id| id.checked_add(level))
            .and_then(|key| data.world_config("skill_benefit_template", key))
        {
            let limits = values(row, "limit");
            let active = match num(row, "type", 0) {
                2 => limits.first().is_none_or(|limit| *limit == team_size),
                3 => ship
                    .equip_info_list
                    .iter()
                    .any(|equip| limits.contains(&equip.id)),
                _ => false,
            };
            if active {
                ammo = ammo.saturating_add(values(row, "effect").first().copied().unwrap_or(0));
            }
        }
    }
    ammo
}

fn misc_arg<'a>(template: &'a Value, name: &str) -> Option<&'a Value> {
    template
        .get("misc_arg")?
        .as_array()?
        .iter()
        .find(|entry| entry.get(0).and_then(Value::as_str) == Some(name))?
        .get(1)
}

fn box_drops(data: &GameData, id: u32) -> Option<Vec<proto::Dropinfo>> {
    if let Some(pack) = data.world_config("drop_packs", id) {
        return pack
            .get("drops")
            .or_else(|| pack.get("fixed"))?
            .as_array()?
            .iter()
            .map(|drop| {
                Some(proto::Dropinfo {
                    r#type: json_number(drop.get(0))?,
                    id: json_number(drop.get(1))?,
                    number: json_number(drop.get(2))?,
                })
            })
            .collect();
    }
    if id == 10001 {
        return Some(vec![proto::Dropinfo {
            r#type: 1,
            id: 1,
            number: 20,
        }]);
    }
    None
}

fn open_box(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    chapter: &mut CurrentChapter,
    group_id: u32,
    response: &mut OpResponse,
) -> Option<()> {
    let data = ctx.gamedata?;
    let box_cell = collect_box(chapter, group_id)?;
    let config = data.world_config("box_data_template", box_cell.item_id?)?;
    let effect = num(config, "effect_id", 0);
    let extra = num(config, "effect_arg", 0);
    let group = chapter
        .main_group_list
        .iter_mut()
        .find(|group| group.id == group_id)?;
    match num(config, "type", 0) {
        1 => {
            response.drop_list = box_drops(data, effect)?;
            if extra != 0 {
                response.extra_drop_list = box_drops(data, extra)?;
            }
            let inventory = Inventory::from_login(
                ctx.snapshot?.payload(11003)?,
                ctx.snapshot?.payload(15001)?,
            )?;
            let ledger = doc.inventory.clone().unwrap_or_default();
            let drops = response
                .drop_list
                .iter()
                .chain(&response.extra_drop_list)
                .map(|drop| Drop {
                    kind: DropKind::from_lua(drop.r#type),
                    id: drop.id,
                    count: u64::from(drop.number),
                })
                .collect::<Vec<_>>();
            doc.inventory = Some(inventory.grant(&ledger, &drops).ok()?);
        }
        2 => {
            if let Some(strategy) = group
                .box_strategies
                .iter_mut()
                .find(|entry| entry.id == effect)
            {
                strategy.count = strategy.count.saturating_add(extra);
            } else {
                group.box_strategies.push(StrategyCount {
                    id: effect,
                    count: extra,
                });
            }
        }
        5 if data.expedition(effect).is_some() => {
            let cell = chapter
                .cell_list
                .iter_mut()
                .find(|cell| cell.pos == box_cell.pos)?;
            set_attachment(cell, ENEMY, effect);
            response.map_update.push(cell.clone());
        }
        6 => {
            let roster =
                crate::login::roster::Roster::new(ctx.snapshot?, ctx.grant, doc).with_ship_index();
            let max = fleet_ammo(
                group,
                data.chapter_templates.get(&chapter.id)?,
                data,
                &roster,
                false,
            );
            group.bullet += effect.min(max.saturating_sub(group.bullet));
        }
        _ => return None,
    }
    Some(())
}

fn ambush_bonus(template: &Value, at: &ChapterPos) -> (f64, f64) {
    template
        .get("ambush_ratio_extra")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .fold((0.0, 0.0), |(global, local), row| {
            if row.as_array().is_some_and(|row| row.len() == 1) {
                (
                    row.get(0).and_then(Value::as_f64).unwrap_or(0.0) / 10_000.0,
                    local,
                )
            } else if json_pos(row).as_ref() == Some(at) {
                (
                    global,
                    row.get(2).and_then(Value::as_f64).unwrap_or(0.0) / 10_000.0,
                )
            } else {
                (global, local)
            }
        })
}

#[derive(Default)]
struct Recon {
    dodge: f64,
    investigation: f64,
    dodge_bonus: f64,
    ambush_reduction: f64,
}

fn recon(ctx: &Ctx<'_>, doc: &PlayerDocument, group: &ChapterGroup) -> Recon {
    let mut result = Recon::default();
    let Some((data, snapshot)) = ctx.gamedata.zip(ctx.snapshot) else {
        return result;
    };
    let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc).with_ship_index();
    for member in group.ship_list.iter().filter(|member| member.hp_rant > 0) {
        let Some(ship) = roster.effective_ship(member.id) else {
            continue;
        };
        let Some(row) = data.ship_statistics(ship.template_id) else {
            continue;
        };
        let attribute = |index: usize| {
            row.attrs.get(index).and_then(Value::as_f64).unwrap_or(0.0)
                + row
                    .attrs_growth
                    .get(index)
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0)
                    * f64::from(ship.level.saturating_sub(1))
                    / 1000.0
        };
        let dodge = attribute(8);
        result.dodge += dodge;
        result.investigation += dodge + attribute(4);
        for equip in ship.equip_info_list {
            if let Some(params) = data
                .world_config("equip_data_statistics", equip.id)
                .and_then(|row| row.get("equip_parameters"))
            {
                result.dodge_bonus = result
                    .dodge_bonus
                    .max(f64::from(num(params, "avoid_extra", 0)) / 10_000.0);
                result.ambush_reduction = result
                    .ambush_reduction
                    .max(f64::from(num(params, "ambush_extra", 0)) / 10_000.0);
            }
        }
    }
    result.dodge = result.dodge.powf(2.0 / 3.0);
    result.investigation = result.investigation.powf(2.0 / 3.0);
    result
}

fn chance(probability: f64) -> bool {
    probability >= 1.0
        || (probability > 0.0
            && getrandom::u32()
                .is_ok_and(|n| f64::from(n) / (f64::from(u32::MAX) + 1.0) < probability))
}

fn resolve_ambush(cell: &mut ChapterCell, evade: bool) -> Option<ChapterCell> {
    if cell.item_type != Some(AMBUSH) || cell.item_flag != Some(2) {
        return None;
    }
    cell.item_flag = Some(if evade { 1 } else { 0 });
    let update = cell.clone();
    if evade {
        set_attachment(cell, NONE, 0);
        cell.item_data = Some(1);
    }
    Some(update)
}

fn supply_group(chapter: &mut CurrentChapter, group_id: u32, max: u32) -> Option<()> {
    let group = chapter
        .main_group_list
        .iter_mut()
        .find(|g| g.id == group_id)?;
    let cell = chapter
        .cell_list
        .iter_mut()
        .find(|cell| cell.pos == group.pos && matches!(cell.item_type, Some(3 | 26)))?;
    let stock = cell.item_id?;
    let amount = stock.min(max.saturating_sub(group.bullet));
    if amount == 0 {
        return None;
    }
    cell.item_id = Some(stock - amount);
    group.bullet += amount;
    Some(())
}

pub fn operation(ctx: &Ctx<'_>, commander: Commander, request: OpRequest) -> Option<OpResponse> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let Some(bytes) = doc.chapter_session.as_ref() else {
            return Err(());
        };
        let mut chapter = CurrentChapter::decode(bytes.as_slice()).map_err(|_| ())?;
        let mut response = OpResponse {
            result: 0,
            auto_battle_time_update: Some(0),
            ..Default::default()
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
                        let now = ctx.clock.unix_seconds();
                        let day = crate::meowfficer::economy::day(now, &doc.region);
                        if doc.chapter_clear_days.insert(chapter.id, day) != Some(day) {
                            progress.today_defeat_count = 0;
                        }
                        progress.today_defeat_count = progress.today_defeat_count.saturating_add(1);
                        if let Some(data) = ctx.gamedata {
                            if chapter_is_hard(data, chapter.id)
                                && crate::meowfficer::economy::day(chapter.start_time, &doc.region)
                                    == day
                            {
                                let base = match doc.chapter_daily {
                                    Some((saved, count)) if saved == day => count,
                                    Some(_) => 0,
                                    None => ctx
                                        .snapshot
                                        .and_then(|s| {
                                            proto::Sc13201::decode(s.payload(13201)?).ok()
                                        })
                                        .map_or(0, |p| p.elite_expedition_count),
                                };
                                let quota = data
                                    .gameset("elite_quota")
                                    .and_then(|row| u32::try_from(row.key_value).ok())
                                    .unwrap_or(3);
                                doc.chapter_daily = Some((day, base.saturating_add(1).min(quota)));
                            }
                            if request.arg1 == Some(1)
                                && data.chapter_auto_statistics.contains_key(&chapter.id)
                            {
                                let seconds = now.saturating_sub(chapter.start_time).max(1);
                                let baseline = ctx
                                    .snapshot
                                    .and_then(|s| proto::Sc13001::decode(s.payload(13001)?).ok())
                                    .and_then(|p| {
                                        p.chapter_auto_record_list
                                            .into_iter()
                                            .find(|r| r.r#type == 1 && r.id == chapter.id)
                                    })
                                    .map_or(seconds, |r| {
                                        if r.seconds == 0 { seconds } else { r.seconds }
                                    });
                                let record = doc
                                    .chapter_auto_records
                                    .entry(chapter.id)
                                    .or_insert(baseline);
                                *record = (*record).min(seconds);
                                response.auto_battle_time_update = Some(*record);
                            }
                            crate::chapter::remaster_award::record_clear(
                                doc, data, 0, chapter.id, 1,
                            );
                        }
                        doc.chapter_progress
                            .insert(chapter.id, progress.encode_to_vec());
                    }
                    doc.chapter_session = None;
                    doc.chapter_battle_update.clear();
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
                let fleet = &chapter.main_group_list[group_index];
                let scouting = recon(ctx, doc, fleet);
                let ambushes = values(data, "ambush_expedition_list");
                let ambush_enabled = num(data, "is_ambush", 0) == 1
                    && chapter.loop_flag != Some(1)
                    && !chapter.main_group_list.iter().any(|group| {
                        recon(ctx, doc, group).investigation
                            >= f64::from(num(data, "avoid_require", 0))
                    });
                for (offset, (r, c)) in steps.into_iter().enumerate() {
                    let at = pos(r, c);
                    response.move_path.push(at.clone());
                    if ambush_enabled && let Some(id) = ambushes.first() {
                        let (global, local) = ambush_bonus(data, &at);
                        let ratio = f64::from(num(data, "investigation_ratio", 0));
                        let scaled = ratio / (ratio + scouting.investigation).max(1.0);
                        let step = fleet.step_count.saturating_add(offset as u32);
                        let mut probability =
                            0.05 + scaled / 4.0 * f64::from(step) + global + local;
                        if global + local == 0.0 {
                            probability -= scouting.ambush_reduction;
                        }
                        if chance(probability)
                            && let Some(cell) = chapter.cell_list.iter_mut().find(|cell| {
                                cell.pos == at
                                    && cell.item_type == Some(NONE)
                                    && cell.item_data != Some(1)
                            })
                        {
                            set_attachment(cell, AMBUSH, *id);
                            cell.item_flag = Some(2);
                            response.map_update.push(cell.clone());
                            break;
                        }
                    }
                }
                let steps = response.move_path.len() as u32;
                if let Some(at) = response.move_path.last() {
                    let group = &mut chapter.main_group_list[group_index];
                    group.pos = at.clone();
                    group.step_count = group.step_count.saturating_add(steps);
                }
                chapter.move_step_count = chapter.move_step_count.saturating_add(steps);
                chapter.round = chapter.round.saturating_add(1);
            }
            OP_ENEMY_ROUND => chapter.round = chapter.round.saturating_add(1),
            OP_SUB_STATE => chapter.submarine_auto = request.arg1,
            OP_AMBUSH => {
                let template = ctx
                    .gamedata
                    .ok_or(())?
                    .chapter_templates
                    .get(&chapter.id)
                    .ok_or(())?;
                let group = chapter
                    .main_group_list
                    .iter()
                    .find(|g| g.id == request.group_id)
                    .ok_or(())?;
                let evade = match request.arg1.unwrap_or(0) {
                    0 => false,
                    1 => {
                        let recon = recon(ctx, doc, group);
                        let (_, local) = ambush_bonus(template, &group.pos);
                        let ratio = f64::from(num(template, "avoid_ratio", 0));
                        let probability = recon.dodge / (recon.dodge + ratio).max(f64::EPSILON)
                            + if local == 0.0 { recon.dodge_bonus } else { 0.0 };
                        (chapter.id == 101 && local > 0.0) || chance(probability)
                    }
                    _ => return Err(()),
                };
                let cell = chapter
                    .cell_list
                    .iter_mut()
                    .find(|cell| cell.pos == group.pos)
                    .ok_or(())?;
                response
                    .map_update
                    .push(resolve_ambush(cell, evade).ok_or(())?);
            }
            OP_BOX => open_box(ctx, doc, &mut chapter, request.group_id, &mut response).ok_or(())?,
            OP_REPAIR => {
                let now = ctx.clock.unix_seconds();
                let repairs = repair_count(doc, now, ctx.snapshot.and_then(|s| s.payload(13000)));
                if repairs >= 3 {
                    return Err(());
                }
                if repairs >= 1 {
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
                                    id: 4,
                                    count: 100,
                                }],
                            )
                            .map_err(|_| ())?,
                    );
                }
                for group in &mut chapter.main_group_list {
                    repair_group(group, FULL_HP, &mut response.ship_update);
                }
                if response.ship_update.is_empty() {
                    return Err(());
                }
                doc.chapter_repairs = Some((
                    crate::meowfficer::economy::day(now, &doc.region),
                    repairs + 1,
                ));
            }
            OP_SUPPLY => {
                let data = ctx.gamedata.ok_or(())?;
                let template = data.chapter_templates.get(&chapter.id).ok_or(())?;
                let group = chapter
                    .main_group_list
                    .iter()
                    .find(|group| group.id == request.group_id)
                    .ok_or(())?;
                let roster =
                    crate::login::roster::Roster::new(ctx.snapshot.ok_or(())?, ctx.grant, doc)
                        .with_ship_index();
                let max = fleet_ammo(group, template, data, &roster, false);
                supply_group(&mut chapter, request.group_id, max).ok_or(())?;
            }
            OP_STRATEGY => {
                let id = request.arg1.ok_or(())?;
                let data = ctx.gamedata.ok_or(())?;
                let strategy = data.world_config("strategy_data_template", id).ok_or(())?;
                let kind = num(strategy, "type", 0);
                if matches!((kind, id), (2, 18) | (7, 1000 | 1001)) {
                    let roster =
                        crate::login::roster::Roster::new(ctx.snapshot.ok_or(())?, ctx.grant, doc)
                            .with_ship_index();
                    let template = data.chapter_templates.get(&chapter.id).ok_or(())?;
                    response.ai_act_list.push(
                        apply_targeted_strategy(&mut chapter, template, &request, |group, id| {
                            group
                                .ship_list
                                .iter()
                                .filter(|ship| ship.hp_rant > 0)
                                .filter_map(|ship| {
                                    data.ship_statistics(roster.ship(ship.id)?.template_id)
                                })
                                .flat_map(|ship| &ship.strategy_list)
                                .filter(|entry| entry[0] == id)
                                .fold(0u32, |sum, entry| sum.saturating_add(entry[1]))
                        })
                        .ok_or(())?,
                    );
                } else {
                    let index = chapter
                        .main_group_list
                        .iter()
                        .position(|g| g.id == request.group_id)
                        .ok_or(())?;
                    match (kind, id) {
                        (1, _) => {
                            let group = &mut chapter.main_group_list[index];
                            group.strategy_ids.retain(|id| {
                                data.world_config("strategy_data_template", *id)
                                    .is_none_or(|row| num(row, "type", 0) != 1)
                            });
                            group.strategy_ids.push(id);
                        }
                        (2, 4) => {
                            let percent = strategy
                                .get("arg")
                                .and_then(|arg| arg.get("2").or_else(|| arg.get(1)))
                                .and_then(Value::as_u64)
                                .unwrap_or(10) as u32;
                            repair_group(
                                &mut chapter.main_group_list[index],
                                FULL_HP * percent.min(100) / 100,
                                &mut response.ship_update,
                            );
                            if response.ship_update.is_empty() {
                                return Err(());
                            }
                            consume_strategy(&mut chapter.main_group_list[index], id);
                        }
                        (2, 9) => {
                            let other = chapter
                                .main_group_list
                                .iter()
                                .position(|g| Some(g.id) == request.arg2)
                                .ok_or(())?;
                            let a = chapter.main_group_list[index].pos.clone();
                            let b = chapter.main_group_list[other].pos.clone();
                            if a.row.abs_diff(b.row) + a.column.abs_diff(b.column) != 1 {
                                return Err(());
                            }
                            chapter.main_group_list[index].pos = b;
                            chapter.main_group_list[other].pos = a;
                            consume_strategy(&mut chapter.main_group_list[index], id);
                        }
                        _ => return Err(()),
                    }
                }
            }
            OP_STORY => {
                let at = chapter
                    .main_group_list
                    .iter()
                    .find(|g| g.id == request.group_id)
                    .ok_or(())?
                    .pos
                    .clone();
                let cell = chapter
                    .cell_list
                    .iter_mut()
                    .find(|cell| {
                        cell.pos == at && cell.item_type == Some(STORY) && cell.item_flag == Some(0)
                    })
                    .ok_or(())?;
                cell.item_flag = Some(1);
                response.map_update.push(cell.clone());
            }
            OP_BARRIER => {
                let position = pos(request.arg1.ok_or(())?, request.arg2.ok_or(())?);
                let data = ctx.gamedata.ok_or(())?;
                let (id, _) = data
                    .world_table("box_data_template")
                    .ok_or(())?
                    .iter()
                    .find(|(_, row)| num(row, "type", u32::MAX) == 0)
                    .ok_or(())?;
                let cell = chapter
                    .cell_list
                    .iter_mut()
                    .find(|cell| cell.pos == position)
                    .ok_or(())?;
                if cell.item_type == Some(BOX_CELL)
                    && cell.item_id == Some(*id)
                    && cell.item_flag == Some(0)
                {
                    cell.item_flag = Some(1);
                    chapter.model_act_count =
                        Some(chapter.model_act_count.unwrap_or(0).saturating_add(1));
                } else {
                    if cell.item_type != Some(NONE) && cell.item_flag != Some(1) {
                        return Err(());
                    }
                    set_attachment(cell, BOX_CELL, *id);
                    chapter.model_act_count =
                        Some(chapter.model_act_count.unwrap_or(0).saturating_sub(1));
                }
            }
            OP_SUB_TELEPORT => {
                let target = pos(request.arg1.ok_or(())?, request.arg2.ok_or(())?);
                let template = ctx
                    .gamedata
                    .ok_or(())?
                    .chapter_templates
                    .get(&chapter.id)
                    .ok_or(())?;
                if !template
                    .get("grids")
                    .and_then(Value::as_array)
                    .is_some_and(|grids| {
                        grids.iter().any(|grid| {
                            grid.get(0).and_then(Value::as_u64) == Some(u64::from(target.row))
                                && grid.get(1).and_then(Value::as_u64)
                                    == Some(u64::from(target.column))
                                && grid.get(2).and_then(Value::as_bool) != Some(false)
                        })
                    })
                {
                    return Err(());
                }
                let group = chapter
                    .submarine_group_list
                    .iter_mut()
                    .find(|g| g.id == request.group_id)
                    .ok_or(())?;
                group.pos = target.clone();
                group.start_pos = target.clone();
                response.move_path.push(target);
            }
            OP_SKIP_BATTLE | OP_PRE_CLEAR => {
                let template = ctx
                    .gamedata
                    .ok_or(())?
                    .chapter_templates
                    .get(&chapter.id)
                    .ok_or(())?;
                let group = chapter
                    .main_group_list
                    .iter_mut()
                    .find(|g| g.id == request.group_id)
                    .ok_or(())?;
                let cell = chapter
                    .cell_list
                    .iter_mut()
                    .find(|cell| {
                        cell.pos == group.pos
                            && [ENEMY, ELITE, BOSS].contains(&cell.item_type.unwrap_or_default())
                            && cell.item_flag == Some(0)
                    })
                    .ok_or(())?;
                if request.act == OP_PRE_CLEAR
                    && ctx
                        .gamedata
                        .ok_or(())?
                        .expedition(cell.item_id.ok_or(())?)
                        .and_then(|enemy| enemy.dungeon_id)
                        != Some(0)
                {
                    return Err(());
                }
                group.kill_count = group.kill_count.saturating_add(1);
                chapter.kill_count = chapter.kill_count.saturating_add(1);
                chapter.continuous_kill_count = chapter.continuous_kill_count.saturating_add(1);
                cell.item_flag = Some(1);
                response.map_update.push(cell.clone());
                let updates = advance_wave(&mut chapter, Some(template));
                if request.act == OP_SKIP_BATTLE {
                    doc.chapter_battle_update = BattleResponse {
                        map_update: updates,
                    }
                    .encode_to_vec();
                } else {
                    response.map_update.extend(updates);
                }
            }
            OP_SUB_STRIKE => {
                let template = ctx
                    .gamedata
                    .ok_or(())?
                    .chapter_templates
                    .get(&chapter.id)
                    .ok_or(())?;
                let score = request.arg1.filter(|score| *score <= 4).ok_or(())?;
                let group_id = if request.group_id == 0 {
                    chapter
                        .last_group
                        .or_else(|| chapter.main_group_list.first().map(|g| g.id))
                        .ok_or(())?
                } else {
                    request.group_id
                };
                settle_sub_strike(&mut chapter, template, group_id, score, &mut response)
                    .ok_or(())?;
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
        if request.group_id > 0
            && chapter
                .main_group_list
                .iter()
                .any(|group| group.id == request.group_id)
        {
            chapter.last_group = Some(request.group_id);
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
            auto_battle_time_update: Some(0),
            ..Default::default()
        }),
        Err(StoreError::Persist(_)) => None,
    }
}

fn settle_sub_strike(
    chapter: &mut CurrentChapter,
    template: &Value,
    group_id: u32,
    score: u32,
    response: &mut OpResponse,
) -> Option<()> {
    let buffs = misc_arg(template, "submarine_support_buff")?.as_array()?;
    if misc_arg(template, "submarine_support")
        .and_then(Value::as_u64)
        .unwrap_or(0)
        == 0
        || (chapter.support_group_list.is_empty() && score != 1)
        || chapter.sub_strike_score.is_some()
    {
        return None;
    }
    let group = chapter
        .main_group_list
        .iter_mut()
        .find(|group| group.id == group_id)?;
    if !chapter.support_group_list.is_empty() {
        group.bullet = group.bullet.saturating_sub(1);
    }
    chapter.sub_strike_score = Some(score);
    if let Some(buff) = buffs
        .iter()
        .find(|row| json_number(row.get(0)) == Some(score))
        .and_then(|row| json_number(row.get(1)))
    {
        chapter.buff_list.push(buff);
        response.buff_list.push(buff);
    }
    if score == 4
        && let Some(cell) = chapter.cell_list.iter_mut().find(|cell| {
            cell.pos == group.pos
                && cell.item_flag == Some(0)
                && matches!(cell.item_type, Some(ENEMY | ELITE | BOSS | AMBUSH))
        })
    {
        cell.item_flag = Some(1);
        response.map_update.push(cell.clone());
    }
    Some(())
}

fn battle_group<'a>(
    chapter: &'a CurrentChapter,
    enemy_id: u32,
    ships: &[u32],
) -> Option<&'a ChapterGroup> {
    if ships.is_empty() || ships.iter().collect::<BTreeSet<_>>().len() != ships.len() {
        return None;
    }
    chapter.main_group_list.iter().find(|group| {
        ships
            .iter()
            .any(|id| group.ship_list.iter().any(|ship| ship.id == *id))
            && ships.iter().all(|id| {
                std::iter::once(*group)
                    .chain(&chapter.submarine_group_list)
                    .chain(&chapter.support_group_list)
                    .any(|fleet| fleet.ship_list.iter().any(|ship| ship.id == *id))
            })
            && chapter.cell_list.iter().any(|cell| {
                cell.pos == group.pos
                    && cell.item_id == Some(enemy_id)
                    && [ENEMY, ELITE, BOSS, AMBUSH].contains(&cell.item_type.unwrap_or(0))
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
    let rate = operation_cost_percent(config, &chapter.operation_buff);
    Some((
        battle,
        start * rate / 100,
        end.min(limit.saturating_sub(start)) * rate / 100,
    ))
}

fn chapter_is_hard(data: &crate::player::gamedata::GameData, id: u32) -> bool {
    data.chapter_templates
        .get(&id)
        .and_then(|row| data.world_config("expedition_data_by_map", num(row, "map", 0)))
        .is_some_and(|row| num(row, "type", 0) == 2)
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
    template: Option<&Value>,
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
    let Some(group_id) = battle_group(&chapter, enemy_id, &ids).map(|group| group.id) else {
        return false;
    };
    let mut position = None;
    for group in chapter
        .main_group_list
        .iter_mut()
        .filter(|group| group.id == group_id)
        .chain(&mut chapter.submarine_group_list)
        .chain(&mut chapter.support_group_list)
    {
        for ship in &mut group.ship_list {
            if let Some(stat) = stats.iter().find(|stat| stat.ship_id == ship.id) {
                ship.hp_rant = stat.hp_rest.min(FULL_HP);
            }
        }
        if group.id == group_id {
            group.bullet = group.bullet.saturating_sub(1);
            if score > 1 {
                group.kill_count = group.kill_count.saturating_add(1);
                position = Some(group.pos.clone());
            }
        }
    }
    let mut response = BattleResponse::default();
    if let Some(position) = position {
        if let Some(cell) = chapter
            .cell_list
            .iter_mut()
            .find(|cell| cell.pos == position && cell.item_id == Some(enemy_id))
        {
            cell.item_flag = Some(1);
            response.map_update.push(cell.clone());
        }
        chapter.kill_count = chapter.kill_count.saturating_add(1);
        chapter.continuous_kill_count = chapter.continuous_kill_count.saturating_add(1);
        response
            .map_update
            .extend(advance_wave(&mut chapter, template));
    } else {
        chapter.continuous_kill_count = 0;
    }
    doc.chapter_battle_update = response.encode_to_vec();
    store_chapter(doc, &chapter)
}

fn advance_wave(chapter: &mut CurrentChapter, template: Option<&Value>) -> Vec<ChapterCell> {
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
        Ok::<_, ()>(
            BattleResponse::decode(std::mem::take(&mut doc.chapter_battle_update).as_slice())
                .unwrap_or_default(),
        )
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
        let formation = num(template, "formation", 0);
        let snapshot = ctx
            .snapshot
            .and_then(|s| proto::Sc13001::decode(s.payload(13001)?).ok());
        doc.chapter_elite = Some(
            super::elite::update(doc.chapter_elite.as_ref(), snapshot, formation, fleet)
                .ok_or(())?,
        );
        Ok(())
    })?;
    Some(CustomFleetResponse {
        result: u32::from(result.is_err()),
    })
}

#[cfg(test)]
mod tests {
    fn move_to_target(ctx: &Ctx<'_>, commander: Commander, target: &ChapterPos) {
        for _ in 0..10 {
            let moved = operation(
                ctx,
                commander,
                OpRequest {
                    act: OP_MOVE,
                    group_id: 1,
                    arg1: Some(target.row),
                    arg2: Some(target.column),
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(moved.result, 0);
            if moved.move_path.last() == Some(target) {
                return;
            }
            assert!(
                moved
                    .map_update
                    .iter()
                    .any(|cell| cell.item_type == Some(AMBUSH) && cell.item_flag == Some(2))
            );
            let evaded = operation(
                ctx,
                commander,
                OpRequest {
                    act: OP_AMBUSH,
                    group_id: 1,
                    arg1: Some(1),
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(evaded.result, 0);
            assert_eq!(evaded.map_update[0].item_flag, Some(1));
        }
        panic!("fleet did not reach the target");
    }
    #[test]
    fn audit_operations_persist_rewards_ammo_story_and_battle_updates() {
        let dir = std::env::temp_dir().join(format!("shokaku-audit-s01-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let config = [
            ("gameset", "{}"),
            ("item_data_statistics", "{}"),
            ("ship_data_template", r#"{"101171":{"group_type":10117}}"#),
            ("ship_skin_template", "{}"),
            (
                "chapter_template",
                r#"{"102":{"grids":[[0,0,true,1],[0,1,true,2],[0,2,true,3],[0,3,true,0],[0,4,true,6],[0,5,true,8]],
                "box_list":[[0,1,[1]]],"box_refresh":[1],"ammo_total":5,"expedition_id_weight_list":[[1645011,100]],
                "boss_refresh":1,"boss_expedition_id":[2000],"misc_arg":[["submarine_support",7],["submarine_support_buff",[[1,9741],[4,9729]]]]}}"#,
            ),
            ("map_event_list", r#"{"102":{"event_list":[36,37]}}"#),
            (
                "map_event_template",
                r#"{"36":{"address":[0,3],"preinstall":0,"type":1,"memory":40045},
                "37":{"address":[0,0],"preinstall":4,"type":1,"memory":40046}}"#,
            ),
            (
                "box_data_template",
                r#"{"1":{"type":1,"effect_id":10001,"effect_arg":10002}}"#,
            ),
            (
                "drop_packs",
                r#"{"10001":{"drops":[[1,1,31]]},"10002":{"drops":[[1,1,7]]}}"#,
            ),
            (
                "expedition_data_template",
                r#"{"1645011":{"dungeon_id":0}}"#,
            ),
            (
                "ship_data_statistics",
                r#"{"101171":{"name":"Ship","nationality":1,"ammo":1}}"#,
            ),
        ];
        for (name, json) in config {
            std::fs::write(dir.join(format!("{name}.json")), json).unwrap();
        }
        let data = GameData::load(&dir).unwrap();
        let snapshot = crate::login::new_account::generate_created_without_data(
            crate::login::new_account::NewAccount {
                name: "Player".into(),
                ship_id: 101171,
                account_id: 77,
                now: 50,
            },
            crate::login::Region::Jp,
        )
        .unwrap();
        let path = dir.join("player.json");
        std::fs::write(&path, r#"{"region":"JP","account_id":77,"commander_id":77,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#).unwrap();
        let load = || {
            crate::player::state::PlayerState::load(
                &path,
                crate::login::Region::Jp,
                snapshot.authenticated_profile(77).unwrap(),
                snapshot.owned_ship_ids(),
            )
            .unwrap()
        };
        let player = load();
        let ctx = Ctx {
            player_state: Some(&player),
            grant: None,
            snapshot: Some(&snapshot),
            gamedata: Some(&data),
            clock: &crate::network::router::FixedClock(50),
        };
        let commander = Commander(77);
        let template = &data.chapter_templates[&102];
        let fresh = || {
            let mut chapter = build_chapter(
                102,
                template,
                proto::FleetInfo {
                    main_team: vec![proto::TeamInfo {
                        id: 1,
                        ship_list: vec![*snapshot.owned_ship_ids().first().unwrap()],
                        ..Default::default()
                    }],
                    ..Default::default()
                },
                50,
            )
            .unwrap();
            initialize_encounters(&mut chapter, template, &data);
            chapter
        };
        let place = |chapter: &mut CurrentChapter, column| {
            chapter.main_group_list[0].pos = pos(0, column);
            assert!(matches!(
                player.write(Some(77), |doc| {
                    assert!(store_chapter(doc, chapter));
                    Ok::<_, ()>(())
                }),
                Some(Ok(()))
            ));
        };
        let op = |act, group_id, arg1| {
            operation(
                &ctx,
                commander,
                OpRequest {
                    act,
                    group_id,
                    arg1,
                    ..Default::default()
                },
            )
            .unwrap()
        };
        let saved = || {
            player
                .read(Some(77), |doc| {
                    CurrentChapter::decode(doc.chapter_session.as_deref().unwrap()).unwrap()
                })
                .unwrap()
        };
        let mut chapter = fresh();
        assert_eq!(chapter.cell_list[1].item_id, Some(1));
        assert_eq!(chapter.cell_list[3].item_id, Some(36));
        assert_eq!(chapter.cell_list[0].item_type, Some(NONE));

        place(&mut chapter, 1);
        let response = op(OP_BOX, 1, None);
        assert_eq!(
            (
                response.drop_list[0].number,
                response.extra_drop_list[0].number
            ),
            (31, 7)
        );
        assert_eq!(saved().cell_list[1].item_type, Some(NONE));
        assert_eq!(op(OP_BOX, 1, None).result, 1);
        let inventory = Inventory::from_login(
            snapshot.payload(11003).unwrap(),
            snapshot.payload(15001).unwrap(),
        )
        .unwrap();
        player
            .read(Some(77), |doc| {
                assert_eq!(
                    inventory
                        .effective(doc.inventory.as_ref().unwrap())
                        .balance(DropKind::Resource, 1),
                    inventory.balance(DropKind::Resource, 1) + 38
                );
            })
            .unwrap();

        chapter = saved();
        place(&mut chapter, 2);
        assert_eq!(op(OP_SUPPLY, 1, None).result, 0);
        chapter = saved();
        assert_eq!(
            (
                chapter.main_group_list[0].bullet,
                chapter.cell_list[2].item_id
            ),
            (6, Some(4))
        );

        place(&mut chapter, 3);
        assert_eq!(op(OP_STORY, 1, Some(1)).map_update[0].item_flag, Some(1));
        assert_eq!(op(OP_STORY, 1, Some(1)).result, 1);
        assert_eq!(saved().cell_list[3].item_flag, Some(1));

        chapter = saved();
        set_attachment(&mut chapter.cell_list[0], AMBUSH, 3000);
        chapter.cell_list[0].item_flag = Some(2);
        place(&mut chapter, 0);
        assert_eq!(op(OP_AMBUSH, 1, Some(0)).map_update[0].item_flag, Some(0));
        assert_eq!(saved().cell_list[0].item_flag, Some(0));
        assert_eq!(op(OP_AMBUSH, 1, Some(0)).result, 1);
        assert!(resolve_ambush(&mut chapter.cell_list[0], true).is_some());
        assert_eq!(chapter.cell_list[0].item_type, Some(NONE));

        chapter = fresh();
        place(&mut chapter, 4);
        assert_eq!(op(OP_PRE_CLEAR, 1, None).result, 0);
        assert_eq!(saved().cell_list[4].item_flag, Some(1));
        assert_eq!(saved().kill_count, 1);
        assert_eq!(op(OP_PRE_CLEAR, 1, None).result, 1);

        chapter = fresh();
        place(&mut chapter, 4);
        assert_eq!(op(OP_SKIP_BATTLE, 1, None).result, 0);
        assert_eq!(saved().main_group_list[0].bullet, 5);
        assert_eq!(
            battle_result(&ctx, commander, BattleRequest { arg: 1 })
                .unwrap()
                .map_update[0]
                .item_type,
            Some(BOSS)
        );

        chapter = saved();
        place(&mut chapter, 0);
        assert_eq!(op(OP_SUB_STRIKE, 0, Some(1)).buff_list, [9741]);
        assert_eq!(op(OP_SUB_STRIKE, 0, Some(1)).result, 1);
        drop(player);
        let reloaded = load();
        reloaded
            .read(Some(77), |doc| {
                let chapter =
                    CurrentChapter::decode(doc.chapter_session.as_deref().unwrap()).unwrap();
                assert_eq!(chapter.buff_list, [9741]);
                assert_eq!(chapter.main_group_list[0].bullet, 5);
            })
            .unwrap();
        drop(reloaded);
        std::fs::remove_dir_all(dir).unwrap();
    }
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
                fleet_duties: vec![],
            },
        )
        .unwrap();
        assert_eq!(response.result, 0);
        let chapter = CurrentChapter::decode(response.current_chapter.unwrap().as_slice()).unwrap();
        assert_eq!(
            chapter.time,
            chapter.start_time + num(&data.chapter_templates[&101], "time", 0)
        );
        let enemy = chapter
            .cell_list
            .iter()
            .find(|cell| cell.item_type == Some(ENEMY))
            .unwrap();
        assert_ne!(enemy.item_id, Some(0));
        move_to_target(&ctx, Commander(77), &enemy.pos);
        let enemy_id = enemy.item_id.unwrap();
        assert!(
            battle_result(&ctx, Commander(77), BattleRequest { arg: 0 })
                .unwrap()
                .map_update
                .is_empty()
        );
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
                fleet_duties: vec![],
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
        move_to_target(&ctx, Commander(77), &enemy.pos);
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
        move_to_target(&ctx, Commander(77), &boss.pos);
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
        let ship_drop = finish
            .drop_info
            .iter()
            .find(|drop| drop.r#type == 4)
            .unwrap();
        assert_eq!(
            super::super::queries::chapter_drop_ships(
                &ctx,
                Commander(77),
                proto::Cs13109 { id: 101 }
            )
            .unwrap()
            .drop_ship_list,
            vec![ship_drop.id]
        );
        battle_result(&ctx, Commander(77), BattleRequest { arg: 0 }).unwrap();
        let retreat = operation(
            &ctx,
            Commander(77),
            OpRequest {
                act: OP_RETREAT,
                group_id: 0,
                arg1: Some(1),
                arg2: None,
                arg3: None,
                arg4: None,
                arg5: None,
            },
        )
        .unwrap();
        assert_eq!(retreat.result, 0);
        assert_eq!(retreat.auto_battle_time_update, Some(1));
        let progress = player
            .read(Some(77), |doc| {
                proto::Chapterinfo::decode(doc.chapter_progress.get(&101).unwrap().as_slice())
                    .unwrap()
            })
            .unwrap();
        assert_eq!(progress.progress, 100);
        let before = player
            .write(Some(77), |doc| {
                doc.chapter_auto_time = Some(crate::chapter::auto_time::AutoTime {
                    day: crate::meowfficer::economy::day(clock.0, &doc.region),
                    extra: 0,
                    tickets: vec![crate::chapter::auto_time::Ticket {
                        kind: 1,
                        expires: clock.0 + 3600,
                        count: 1,
                    }],
                });
                Ok::<_, ()>(doc.inventory.clone().unwrap_or_default())
            })
            .unwrap()
            .ok()
            .unwrap();
        let start = crate::chapter::auto::start(
            &ctx,
            Commander(77),
            proto::Cs13012 {
                r#type: 1,
                id: 101,
                num: 1,
                ticket_num: 1,
            },
        )
        .unwrap();
        assert_eq!(start.result, 0);
        let base = Inventory::from_login(
            snapshot.payload(11003).unwrap(),
            snapshot.payload(15001).unwrap(),
        )
        .unwrap();
        let before = base.effective(&before);
        player
            .read(Some(77), |doc| {
                let after = base.effective(doc.inventory.as_ref().unwrap());
                assert_eq!(
                    before.balance(DropKind::Resource, 2) - after.balance(DropKind::Resource, 2),
                    16
                );
                assert_eq!(
                    after.balance(DropKind::Resource, 4),
                    before.balance(DropKind::Resource, 4)
                );
                let projected = project_campaign_extras(
                    snapshot.payload(13001).unwrap().to_vec(),
                    doc,
                    clock.0,
                )
                .unwrap();
                let projected = proto::Sc13001::decode(projected.as_slice()).unwrap();
                assert!(
                    projected
                        .chapter_auto_record_list
                        .iter()
                        .any(|r| r.id == 101 && r.seconds == 1)
                );
            })
            .unwrap();
        let after = crate::network::router::FixedClock(clock.0 + 1);
        let after_ctx = Ctx {
            clock: &after,
            ..ctx
        };
        let completed =
            crate::chapter::auto::end(&after_ctx, Commander(77), proto::Cs13014 { num: 1 })
                .unwrap();
        assert_eq!(completed.class_exp, 5);
        let proficiency = player
            .read(Some(77), |doc| {
                doc.academy.as_ref().unwrap().auto_proficiency
            })
            .unwrap();
        assert_eq!(proficiency, Some(5));
        let ship = crate::fleet::naval_academy::ship_from_state(&ctx, Commander(77), 1).unwrap();
        let skill = ship.skill_id_list.first().unwrap();
        let inventory = Inventory::from_login(
            snapshot.payload(11003).unwrap(),
            snapshot.payload(15001).unwrap(),
        )
        .unwrap();
        let ledger_before = crate::fleet::naval_academy::with_state(&ctx, Commander(77), |doc| {
            let ledger = inventory
                .grant(
                    &doc.inventory.clone().unwrap_or_default(),
                    &[
                        crate::inventory::ledger::Drop {
                            kind: DropKind::Item,
                            id: 16001,
                            count: 1,
                        },
                        crate::inventory::ledger::Drop {
                            kind: DropKind::Item,
                            id: 61001,
                            count: 1,
                        },
                    ],
                )
                .map_err(|_| ())?;
            doc.inventory = Some(ledger.clone());
            Ok(ledger)
        })
        .unwrap()
        .unwrap();
        let lesson = crate::fleet::tactical_lessons::start_lesson(
            &ctx,
            Commander(77),
            proto::Cs22201 {
                room_id: 1,
                skill_pos: skill.skill_id,
                ship_id: 1,
                item_id: 16001,
            },
        )
        .unwrap();
        assert_eq!(lesson.result, 0);
        let finish_clock =
            crate::network::router::FixedClock(lesson.class_info.unwrap().finish_time);
        let finish = crate::fleet::tactical_lessons::end_lesson(
            &Ctx {
                clock: &finish_clock,
                ..ctx
            },
            Commander(77),
            proto::Cs22203 {
                room_id: 1,
                r#type: 0,
            },
        )
        .unwrap();
        assert_eq!(finish.result, 0);
        player
            .read(Some(77), |doc| {
                let academy = doc.academy.as_ref().unwrap();
                let packet = crate::fleet::naval_academy::project_academy(
                    snapshot.payload(22001).unwrap(),
                    academy,
                    "JP",
                    clock.0,
                )
                .unwrap();
                let packet = proto::Sc22001::decode(packet.as_slice()).unwrap();
                assert!(packet.skill_class_list.is_empty());
                assert_eq!(
                    (packet.daily_finish_buff_cnt, packet.class.proficiency),
                    (0, 5)
                );
            })
            .unwrap();
        let updated = crate::fleet::naval_academy::ship_from_state(&ctx, Commander(77), 1).unwrap();
        let updated = updated
            .skill_id_list
            .iter()
            .find(|updated| updated.skill_id == skill.skill_id)
            .unwrap();
        assert!((updated.skill_lv, updated.skill_exp) > (skill.skill_lv, skill.skill_exp));
        let mut request = FleetRequest {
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
            operation_item: Some(61001),
            loop_flag: None,
            fleet_duties: vec![],
        }
        .encode_to_vec();
        request.extend_from_slice(&[0x2a, 4, 8, 1, 16, 1]);
        let request = FleetRequest::decode(request.as_slice()).unwrap();
        let next = tracking(&ctx, Commander(77), request).unwrap();
        assert_eq!(next.result, 0);
        let bytes = next.current_chapter.unwrap();
        assert!(
            bytes
                .windows(7)
                .any(|field| field == [0xaa, 1, 4, 8, 1, 16, 1])
        );
        let active = CurrentChapter::decode(bytes.as_slice()).unwrap();
        assert!(active.operation_buff.contains(&5));
        player
            .read(Some(77), |doc| {
                assert_eq!(doc.chapter_session.as_deref(), Some(bytes.as_slice()));
                let before = inventory.effective(&ledger_before);
                let after = inventory.effective(doc.inventory.as_ref().unwrap());
                assert_eq!(
                    before.balance(DropKind::Item, 61001) - after.balance(DropKind::Item, 61001),
                    1
                );
                assert_eq!(
                    before.balance(DropKind::Resource, 2) - after.balance(DropKind::Resource, 2),
                    u64::from(num(&data.chapter_templates[&102], "oil", 0)) * 2
                );
            })
            .unwrap();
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
        let mut fleet = chapter.submarine_group_list.clone();
        fleet.push(ChapterGroup {
            id: 2,
            ship_list: vec![ChapterShip {
                id: 78,
                hp_rant: FULL_HP,
            }],
            ..Default::default()
        });
        chapter.submarine_group_list = fleet;
        store_chapter(&mut doc, &chapter);
        assert!(battle_fleet(&doc, 101010, &[77, 78]));
        assert!(settle_battle(&mut doc, 101010, 1, &stats, Some(&template)));
        assert!(doc.chapter_battle_update.is_empty());
        assert!(battle_fleet(&doc, 101010, &[77, 78]));
        assert!(settle_battle(&mut doc, 101010, 4, &stats, Some(&template)));
        assert!(!settle_battle(&mut doc, 101010, 4, &stats, Some(&template)));
        let saved = CurrentChapter::decode(doc.chapter_session.unwrap().as_slice()).unwrap();
        assert_eq!(saved.main_group_list[0].ship_list[0].hp_rant, 7000);
        assert_eq!(saved.main_group_list[0].bullet, 3);
        assert_eq!(saved.submarine_group_list[0].ship_list[0].hp_rant, 8000);
        assert_eq!(saved.kill_count, 1);
        assert_eq!(saved.cell_list[1].item_flag, Some(1));
        assert_eq!(
            BattleResponse::decode(doc.chapter_battle_update.as_slice())
                .unwrap()
                .map_update[1]
                .item_id,
            Some(101000)
        );
        assert_eq!(saved.kill_count, 1);
    }

    #[test]
    fn defeated_enemy_does_not_block_movement() {
        let template = serde_json::json!({
            "grids": [[0,0,true,1],[0,1,true,6],[0,2,true,0]],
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
        assert_eq!(path(&chapter, (0, 0), (0, 2), &template), None);
        chapter.cell_list[1].item_flag = Some(1);
        assert_eq!(
            path(&chapter, (0, 0), (0, 2), &template),
            Some(vec![(0, 1), (0, 2)])
        );
    }

    #[test]
    fn repair_and_supply_survive_session_encoding() {
        let at = pos(0, 0);
        let mut chapter = CurrentChapter {
            main_group_list: vec![ChapterGroup {
                id: 1,
                ship_list: vec![ChapterShip {
                    id: 42,
                    hp_rant: 2500,
                }],
                bullet: 1,
                pos: at.clone(),
                ..Default::default()
            }],
            cell_list: vec![ChapterCell {
                pos: at,
                item_type: Some(3),
                item_id: Some(2),
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut updates = Vec::new();
        repair_group(&mut chapter.main_group_list[0], FULL_HP, &mut updates);
        assert_eq!(
            updates,
            vec![ChapterShip {
                id: 42,
                hp_rant: FULL_HP
            }]
        );
        assert!(supply_group(&mut chapter, 1, 5).is_some());
        assert!(supply_group(&mut chapter, 1, 5).is_none());
        let saved = CurrentChapter::decode(chapter.encode_to_vec().as_slice()).unwrap();
        assert_eq!(saved.main_group_list[0].ship_list, updates);
        assert_eq!(saved.main_group_list[0].bullet, 3);
        assert_eq!(saved.cell_list[0].item_id, Some(0));
    }

    #[test]
    fn hard_daily_quota_and_chapter_count_reset_at_next_day() {
        let baseline = proto::Sc13201::default().encode_to_vec();
        let doc = PlayerDocument {
            region: "JP".to_owned(),
            chapter_repairs: Some((crate::meowfficer::economy::day(1_700_000_000, "JP"), 1)),
            chapter_daily: Some((crate::meowfficer::economy::day(1_700_000_000, "JP"), 2)),
            chapter_clear_days: BTreeMap::from([(
                20_101,
                crate::meowfficer::economy::day(1_700_000_000, "JP"),
            )]),
            chapter_progress: BTreeMap::from([(
                20_101,
                proto::Chapterinfo {
                    id: 20_101,
                    today_defeat_count: 2,
                    ..Default::default()
                }
                .encode_to_vec(),
            )]),
            ..Default::default()
        };
        let projected = |now| {
            proto::Sc13201::decode(project_hard_daily(&baseline, &doc, now).unwrap().as_slice())
                .unwrap()
        };
        let today = projected(1_700_000_000);
        assert_eq!(today.elite_expedition_count, 2);
        assert_eq!(today.chapter_count_list[0].count, 2);
        assert_eq!(repair_count(&doc, 1_700_000_000, None), 1);
        let tomorrow = projected(1_700_086_400);
        assert_eq!(tomorrow.elite_expedition_count, 0);
        assert!(tomorrow.chapter_count_list.is_empty());
        assert_eq!(repair_count(&doc, 1_700_086_400, Some(&[8, 1])), 0);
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
                strategy_ids: Vec::new(),
                used_strategies: Vec::new(),
                box_strategies: Vec::new(),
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
            fleet_duties: Vec::new(),
            move_step_count: 0,
            start_time: 0,
            operation_buff: Vec::new(),
            submarine_group_list: Vec::new(),
            ..Default::default()
        };

        let update = collect_box(&mut chapter, 7).unwrap();
        assert_eq!(update.item_type, Some(BOX_CELL));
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
