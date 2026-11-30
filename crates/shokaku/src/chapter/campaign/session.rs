use crate::{packet::Required, player::document::PlayerDocument};
use prost::Message;
use serde::Deserialize;
use serde_json::Value;
use shokaku_core::proto;

const MAX_SESSION_BYTES: usize = 2_000_000;
pub(super) const FULL_HP: u32 = 10_000;
pub(super) const NONE: u32 = 0;
pub(super) const BOX_CELL: u32 = 2;
pub(super) const AMBUSH: u32 = 5;
pub(super) const ENEMY: u32 = 6;
pub(super) const STORY: u32 = 9;
pub(super) const ELITE: u32 = 4;
pub(super) const BOSS: u32 = 8;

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
pub(super) struct FleetDuty {
    #[prost(uint32, required, tag = "1")]
    pub(super) key: u32,
    #[prost(uint32, required, tag = "2")]
    pub(super) value: u32,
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
pub(super) struct StrategyCount {
    #[prost(uint32, required, tag = "1")]
    pub(super) id: u32,
    #[prost(uint32, required, tag = "3")]
    pub(super) count: u32,
}

#[derive(Clone, PartialEq, Message)]
pub(super) struct ChapterGroup {
    #[prost(uint32, required, tag = "1")]
    pub(super) id: u32,
    #[prost(message, repeated, tag = "2")]
    pub(super) ship_list: Vec<ChapterShip>,
    #[prost(message, required, tag = "3")]
    pub(super) pos: ChapterPos,
    #[prost(uint32, required, tag = "4")]
    pub(super) step_count: u32,
    #[prost(message, repeated, tag = "6")]
    pub(super) used_strategies: Vec<StrategyCount>,
    #[prost(message, repeated, tag = "5")]
    pub(super) box_strategies: Vec<StrategyCount>,
    #[prost(uint32, repeated, packed = "false", tag = "7")]
    pub(super) strategy_ids: Vec<u32>,
    #[prost(uint32, required, tag = "8")]
    pub(super) bullet: u32,
    #[prost(message, required, tag = "9")]
    pub(super) start_pos: ChapterPos,
    #[prost(message, repeated, tag = "10")]
    pub(super) commander_list: Vec<proto::Commandersinfo>,
    #[prost(uint32, required, tag = "11")]
    pub(super) move_step_down: u32,
    #[prost(uint32, required, tag = "12")]
    pub(super) kill_count: u32,
    #[prost(uint32, required, tag = "13")]
    pub(super) fleet_id: u32,
    #[prost(uint32, required, tag = "14")]
    pub(super) vision_lv: u32,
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
pub(super) struct CurrentChapter {
    #[prost(uint32, required, tag = "1")]
    pub(super) id: u32,
    #[prost(uint32, required, tag = "2")]
    pub(super) time: u32,
    #[prost(message, repeated, tag = "3")]
    pub(super) cell_list: Vec<ChapterCell>,
    #[prost(message, repeated, tag = "4")]
    pub(super) main_group_list: Vec<ChapterGroup>,
    #[prost(uint32, required, tag = "7")]
    pub(super) round: u32,
    #[prost(uint32, optional, tag = "8")]
    pub(super) submarine_auto: Option<u32>,
    #[prost(uint32, repeated, packed = "false", tag = "9")]
    pub(super) operation_buff: Vec<u32>,
    #[prost(uint32, optional, tag = "10")]
    pub(super) model_act_count: Option<u32>,
    #[prost(uint32, repeated, packed = "false", tag = "11")]
    pub(super) buff_list: Vec<u32>,
    #[prost(uint32, optional, tag = "12")]
    pub(super) loop_flag: Option<u32>,
    #[prost(message, repeated, tag = "14")]
    pub(super) cell_flag_list: Vec<CellFlag>,
    #[prost(uint32, required, tag = "15")]
    pub(super) chapter_hp: u32,
    #[prost(uint32, required, tag = "17")]
    pub(super) kill_count: u32,
    #[prost(uint32, required, tag = "18")]
    pub(super) init_ship_count: u32,
    #[prost(uint32, required, tag = "19")]
    pub(super) continuous_kill_count: u32,
    #[prost(message, repeated, tag = "21")]
    pub(super) fleet_duties: Vec<FleetDuty>,
    #[prost(uint32, required, tag = "22")]
    pub(super) move_step_count: u32,
    #[prost(message, repeated, tag = "23")]
    pub(super) submarine_group_list: Vec<ChapterGroup>,
    #[prost(message, repeated, tag = "24")]
    pub(super) support_group_list: Vec<ChapterGroup>,
    #[prost(uint32, required, tag = "25")]
    pub(super) start_time: u32,
    #[prost(uint32, optional, tag = "26")]
    pub(super) last_group: Option<u32>,
    #[prost(uint32, optional, tag = "27")]
    pub(super) sub_strike_score: Option<u32>,
}
impl Required for CurrentChapter {
    const REQUIRED: &'static [u32] = &[1, 2, 7, 15, 17, 18, 19, 22, 25];
}

pub(super) fn num(row: &Value, key: &str, default: u32) -> u32 {
    row.get(key)
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(default)
}
pub(super) fn values(row: &Value, key: &str) -> Vec<u32> {
    row.get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64)
        .filter_map(|v| u32::try_from(v).ok())
        .collect()
}
pub(super) fn pos(row: u32, column: u32) -> ChapterPos {
    ChapterPos { row, column }
}
pub(super) fn set_attachment(cell: &mut ChapterCell, kind: u32, id: u32) {
    cell.item_type = Some(kind);
    cell.item_id = Some(id);
    cell.item_flag = Some(0);
    cell.item_data = Some(0);
}

pub(super) fn json_number(value: Option<&Value>) -> Option<u32> {
    u32::try_from(value?.as_u64()?).ok()
}

pub(super) fn json_pos(value: &Value) -> Option<ChapterPos> {
    Some(pos(json_number(value.get(0))?, json_number(value.get(1))?))
}

pub(super) fn misc_arg<'a>(template: &'a Value, name: &str) -> Option<&'a Value> {
    template
        .get("misc_arg")?
        .as_array()?
        .iter()
        .find(|entry| entry.get(0).and_then(Value::as_str) == Some(name))?
        .get(1)
}

pub(super) fn store_chapter(doc: &mut PlayerDocument, chapter: &CurrentChapter) -> bool {
    let encoded = chapter.encode_to_vec();
    if encoded.len() > MAX_SESSION_BYTES {
        return false;
    }
    doc.chapter_session = Some(encoded);
    true
}

pub(crate) fn active_chapter_id(doc: &PlayerDocument) -> Option<u32> {
    Some(
        CurrentChapter::decode(doc.chapter_session.as_deref()?)
            .ok()?
            .id,
    )
}
