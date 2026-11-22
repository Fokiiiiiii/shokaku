use prost::Message;
use std::collections::BTreeSet;

use crate::protocol::Frame;

pub const REQUEST_PACKET_ID: u16 = 12_022;
pub const RESPONSE_PACKET_ID: u16 = 12_023;

#[derive(Clone, PartialEq, Message)]
struct UpdateShipLockRequest {
    #[prost(uint32, repeated, tag = "1")]
    ship_id_list: Vec<u32>,
    #[prost(uint32, optional, tag = "2")]
    is_locked: Option<u32>,
}

#[derive(Clone, PartialEq, Message)]
struct UpdateShipLockResponse {
    #[prost(uint32, required, tag = "1")]
    result: u32,
}

fn response(frame: &Frame, result: u32) -> Option<Frame> {
    let payload = UpdateShipLockResponse { result }.encode_to_vec();
    crate::protocol::encode_frame(RESPONSE_PACKET_ID, frame.packet_index, &payload)?;
    Some(Frame {
        marker: 0,
        packet_id: RESPONSE_PACKET_ID,
        packet_index: frame.packet_index,
        payload,
    })
}

pub fn handle(
    frame: &Frame,
    owned_ids: &BTreeSet<u32>,
    persist: impl FnOnce(&[u32], bool) -> bool,
) -> Option<Frame> {
    if frame.marker != 0 || frame.packet_id != REQUEST_PACKET_ID {
        return None;
    }
    let request = UpdateShipLockRequest::decode(frame.payload.as_slice()).ok()?;
    let locked = request.is_locked?;
    if locked > 1 || request.ship_id_list.is_empty() || request.ship_id_list.contains(&0) {
        return None;
    }
    let valid = request.ship_id_list.iter().all(|id| owned_ids.contains(id));
    let success = valid && persist(&request.ship_id_list, locked != 0);
    response(frame, if success { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(payload: Vec<u8>) -> Frame {
        Frame {
            packet_id: REQUEST_PACKET_ID,
            packet_index: 0x1234,
            marker: 0,
            payload,
        }
    }

    #[test]
    fn persists_owned_ids_in_request_order() {
        let request = frame(
            UpdateShipLockRequest {
                ship_id_list: vec![91, 17, 42],
                is_locked: Some(1),
            }
            .encode_to_vec(),
        );
        let owned = BTreeSet::from([17, 42, 91]);
        let mut called = false;
        let output = handle(&request, &owned, |ids, locked| {
            called = true;
            assert_eq!(ids, [91, 17, 42]);
            assert!(locked);
            true
        })
        .unwrap();
        assert!(called);
        assert_eq!(output.packet_id, RESPONSE_PACKET_ID);
        assert_eq!(output.packet_index, request.packet_index);
        assert_eq!(
            UpdateShipLockResponse::decode(output.payload.as_slice())
                .unwrap()
                .result,
            0
        );
    }

    #[test]
    fn rejects_the_whole_request_when_any_ship_is_unowned() {
        let request = frame(
            UpdateShipLockRequest {
                ship_id_list: vec![17, 999, 42],
                is_locked: Some(0),
            }
            .encode_to_vec(),
        );
        let owned = BTreeSet::from([17, 42]);
        let output = handle(&request, &owned, |_, _| panic!("must not persist")).unwrap();
        assert_eq!(
            UpdateShipLockResponse::decode(output.payload.as_slice())
                .unwrap()
                .result,
            1
        );
    }

    #[test]
    fn malformed_and_missing_required_fields_are_silent() {
        let owned = BTreeSet::from([17]);
        assert!(handle(&frame(vec![0x08]), &owned, |_, _| true).is_none());
        let missing_lock = frame(
            UpdateShipLockRequest {
                ship_id_list: vec![17],
                is_locked: None,
            }
            .encode_to_vec(),
        );
        assert!(handle(&missing_lock, &owned, |_, _| true).is_none());
    }
}
