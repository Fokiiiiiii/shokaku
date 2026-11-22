use prost::Message;
use std::collections::BTreeSet;

pub const REQUEST_PACKET_ID: u16 = 18001;
pub const RESPONSE_PACKET_ID: u16 = 18002;

#[derive(Clone, PartialEq, Message)]
struct Request {
    #[prost(uint32, optional, tag = "1")]
    kind: Option<u32>,
}

const UPDATE_REQUEST_PACKET_ID: u16 = 18_008;
const UPDATE_RESPONSE_PACKET_ID: u16 = 18_009;

#[derive(Clone, PartialEq, Message, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct ExerciseData {
    #[prost(uint32, required, tag = "1")]
    pub score: u32,
    #[prost(uint32, required, tag = "2")]
    pub rank: u32,
    #[prost(uint32, required, tag = "3")]
    pub fight_count: u32,
    #[prost(uint32, required, tag = "4")]
    pub fight_count_reset_time: u32,
    #[prost(uint32, required, tag = "5")]
    pub flash_target_count: u32,
    #[prost(uint32, repeated, packed = "false", tag = "6")]
    pub vanguard_ship_id_list: Vec<u32>,
    #[prost(uint32, repeated, packed = "false", tag = "7")]
    pub main_ship_id_list: Vec<u32>,
    #[prost(bytes = "vec", repeated, tag = "8")]
    pub target_list: Vec<Vec<u8>>,
}

pub fn handle(
    frame: &crate::protocol::Frame,
    data: Option<&ExerciseData>,
) -> Option<crate::protocol::Frame> {
    if frame.marker != 0 || frame.packet_id != REQUEST_PACKET_ID {
        return None;
    }
    if Request::decode(frame.payload.as_slice()).ok()?.kind != Some(0) {
        return None;
    }
    let payload = data?.encode_to_vec();
    crate::protocol::encode_frame(RESPONSE_PACKET_ID, frame.packet_index, &payload)?;
    Some(crate::protocol::Frame {
        marker: 0,
        packet_id: RESPONSE_PACKET_ID,
        packet_index: frame.packet_index,
        payload,
    })
}

#[derive(Clone, PartialEq, Message)]
pub struct UpdateRequest {
    #[prost(uint32, repeated, tag = "1")]
    pub vanguard_ship_id_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "2")]
    pub main_ship_id_list: Vec<u32>,
}

#[derive(Clone, PartialEq, Message)]
struct UpdateResponse {
    #[prost(uint32, required, tag = "1")]
    result: u32,
}

pub fn update(
    frame: &crate::protocol::Frame,
    owned_ship_ids: &BTreeSet<u32>,
    persist: impl FnOnce(&[u32], &[u32]) -> bool,
) -> Option<crate::protocol::Frame> {
    if frame.marker != 0 || frame.packet_id != UPDATE_REQUEST_PACKET_ID {
        return None;
    }
    let request = UpdateRequest::decode(frame.payload.as_slice()).ok()?;
    let valid = (1..=3).contains(&request.vanguard_ship_id_list.len())
        && (1..=3).contains(&request.main_ship_id_list.len())
        && request
            .vanguard_ship_id_list
            .iter()
            .chain(&request.main_ship_id_list)
            .all(|id| owned_ship_ids.contains(id));
    let result = if valid && persist(&request.vanguard_ship_id_list, &request.main_ship_id_list) {
        0
    } else {
        1
    };
    let payload = UpdateResponse { result }.encode_to_vec();
    crate::protocol::encode_frame(UPDATE_RESPONSE_PACKET_ID, frame.packet_index, &payload)?;
    Some(crate::protocol::Frame {
        marker: 0,
        packet_id: UPDATE_RESPONSE_PACKET_ID,
        packet_index: frame.packet_index,
        payload,
    })
}
