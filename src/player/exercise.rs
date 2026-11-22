use prost::Message;

pub const REQUEST_PACKET_ID: u16 = 18001;
pub const RESPONSE_PACKET_ID: u16 = 18002;

#[derive(Clone, PartialEq, Message)]
struct Request {
    #[prost(uint32, optional, tag = "1")]
    kind: Option<u32>,
}

#[derive(Clone, PartialEq, Message, serde::Deserialize)]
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
