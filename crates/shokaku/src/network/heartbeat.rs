use crate::protocol::{Frame, encode_frame};

const HEARTBEAT_REQUEST: u16 = 10_100;
const HEARTBEAT_RESPONSE: u16 = 10_101;
const HEARTBEAT_STATE_OK: [u8; 2] = [0x08, 0x00];

pub fn dispatch(request: &Frame) -> Option<Vec<u8>> {
    match request.packet_id {
        HEARTBEAT_REQUEST => encode_frame(
            HEARTBEAT_RESPONSE,
            request.packet_index,
            &HEARTBEAT_STATE_OK,
        ),
        _ => None,
    }
}
