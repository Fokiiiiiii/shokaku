use prost::Message;

use crate::{packet::Required, proto, protocol::Frame};

pub const REQUEST_PACKET_ID: u16 = 17_107;
pub const RESPONSE_PACKET_ID: u16 = 17_108;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShipLike {
    pub ship_group_id: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LikeError {
    InvalidGroup,
    PersistenceFailed,
}

impl From<LikeError> for u32 {
    fn from(_: LikeError) -> Self {
        1
    }
}

pub fn handle(frame: &Frame, persist: impl FnOnce(ShipLike) -> bool) -> Option<Frame> {
    if frame.marker != 0 || frame.packet_id != REQUEST_PACKET_ID {
        return None;
    }
    let request = proto::Cs17107::decode(frame.payload.as_slice()).ok()?;
    if !crate::wire::has_fields(&frame.payload, proto::Cs17107::REQUIRED) {
        return None;
    }
    let error = if request.ship_group_id == 0 {
        Some(LikeError::InvalidGroup)
    } else if !persist(ShipLike {
        ship_group_id: request.ship_group_id,
    }) {
        Some(LikeError::PersistenceFailed)
    } else {
        None
    };
    crate::protocol::reply(
        frame,
        RESPONSE_PACKET_ID,
        &proto::Sc17108 {
            result: error.map_or(0, u32::from),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(group_id: u32, index: u16) -> Frame {
        crate::network::testkit::frame(
            REQUEST_PACKET_ID,
            index,
            &proto::Cs17107 {
                ship_group_id: group_id,
            },
        )
    }

    fn result(response: &Frame) -> u32 {
        proto::Sc17108::decode(response.payload.as_slice())
            .unwrap()
            .result
    }

    #[test]
    fn accepts_group_and_persists_group_id_with_packet_index() {
        let request = request(700, 55);
        let response = handle(&request, |like| {
            assert_eq!(like.ship_group_id, 700);
            true
        })
        .unwrap();
        assert_eq!(result(&response), 0);
        assert_eq!(response.packet_index, 55);
        assert_eq!(response.packet_id, RESPONSE_PACKET_ID);
    }

    #[test]
    fn rejects_zero_group_without_persisting() {
        let response = handle(&request(0, 1), |_| panic!("must not persist")).unwrap();
        assert_eq!(result(&response), 1);
    }

    #[test]
    fn rejects_persistence_failure() {
        let response = handle(&request(700, 1), |_| false).unwrap();
        assert_eq!(result(&response), 1);
    }

    #[test]
    fn rejects_each_error_to_result_mapping() {
        assert_eq!(u32::from(LikeError::InvalidGroup), 1);
        assert_eq!(u32::from(LikeError::PersistenceFailed), 1);
    }

    #[test]
    fn malformed_missing_required_wrong_marker_or_packet_is_silent() {
        assert!(
            handle(
                &crate::network::testkit::payload_frame(REQUEST_PACKET_ID, 1, vec![0xff]),
                |_| true
            )
            .is_none()
        );
        assert!(
            handle(
                &crate::network::testkit::payload_frame(REQUEST_PACKET_ID, 1, vec![]),
                |_| true
            )
            .is_none()
        );
        let mut wrong_marker = request(700, 1);
        wrong_marker.marker = 1;
        assert!(handle(&wrong_marker, |_| true).is_none());
        let mut wrong_packet = request(700, 1);
        wrong_packet.packet_id = 1;
        assert!(handle(&wrong_packet, |_| true).is_none());
    }
}
