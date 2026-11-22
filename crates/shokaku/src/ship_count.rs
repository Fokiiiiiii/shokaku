use prost::Message;

use crate::{packet::Required, proto, protocol::Frame};

pub const REQUEST_PACKET_ID: u16 = 11_800;
pub const RESPONSE_PACKET_ID: u16 = 11_801;
pub const BATCH_REQUEST_PACKET_ID: u16 = 12_212;
pub const BATCH_RESPONSE_PACKET_ID: u16 = 12_213;

pub fn handle_total(frame: &Frame, owned_ship_ids: &[u32]) -> Option<Frame> {
    if frame.marker != 0 || frame.packet_id != REQUEST_PACKET_ID {
        return None;
    }
    let request = proto::Cs11800::decode(frame.payload.as_slice()).ok()?;
    if !crate::wire::has_fields(&frame.payload, proto::Cs11800::REQUIRED) {
        return None;
    }
    if request.r#type != 0 {
        return None;
    }
    crate::protocol::reply(
        frame,
        RESPONSE_PACKET_ID,
        &proto::Sc11801 {
            ship_count: u32::try_from(owned_ship_ids.len()).unwrap_or(u32::MAX),
        },
    )
}

pub fn handle_batch(
    frame: &Frame,
    owned_ship_ids: &[u32],
    template_id_for_ship: impl Fn(u32) -> Option<u32>,
) -> Option<Frame> {
    if frame.marker != 0 || frame.packet_id != BATCH_REQUEST_PACKET_ID {
        return None;
    }
    let request = proto::Cs12212::decode(frame.payload.as_slice()).ok()?;
    let mut counts = std::collections::BTreeMap::<u32, u32>::new();
    for ship_id in owned_ship_ids {
        if let Some(template_id) = template_id_for_ship(*ship_id) {
            let count = counts.entry(template_id).or_default();
            *count = count.saturating_add(1);
        }
    }
    let response = proto::Sc12213 {
        ship_count_list: request
            .ship_id_list
            .into_iter()
            .map(|template_id| proto::Kvdata {
                key: template_id,
                value: counts.get(&template_id).copied().unwrap_or(0),
            })
            .collect(),
    };
    crate::protocol::reply(frame, BATCH_RESPONSE_PACKET_ID, &response)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total_request(kind: u32, index: u16) -> Frame {
        crate::testkit::frame(REQUEST_PACKET_ID, index, &proto::Cs11800 { r#type: kind })
    }

    fn total(frame: &Frame) -> u32 {
        proto::Sc11801::decode(frame.payload.as_slice())
            .unwrap()
            .ship_count
    }

    fn batch(frame: &Frame) -> Vec<(u32, u32)> {
        proto::Sc12213::decode(frame.payload.as_slice())
            .unwrap()
            .ship_count_list
            .into_iter()
            .map(|pair| (pair.key, pair.value))
            .collect()
    }

    #[test]
    fn total_returns_number_of_owned_ships_and_preserves_index() {
        let request = total_request(0, 123);
        let response = handle_total(&request, &[8, 9, 10]).unwrap();
        assert_eq!(total(&response), 3);
        assert_eq!(response.packet_id, RESPONSE_PACKET_ID);
        assert_eq!(response.packet_index, 123);
        assert_eq!(total(&handle_total(&request, &[]).unwrap()), 0);
    }

    #[test]
    fn total_rejects_unsupported_type() {
        assert!(handle_total(&total_request(1, 0), &[8]).is_none());
    }

    #[test]
    fn total_silently_rejects_malformed_missing_required_and_wrong_frame() {
        assert!(
            handle_total(
                &crate::testkit::payload_frame(REQUEST_PACKET_ID, 0, vec![0xff]),
                &[],
            )
            .is_none()
        );
        assert!(
            handle_total(
                &crate::testkit::payload_frame(REQUEST_PACKET_ID, 0, vec![]),
                &[],
            )
            .is_none()
        );
        let mut wrong_marker = total_request(0, 0);
        wrong_marker.marker = 1;
        assert!(handle_total(&wrong_marker, &[]).is_none());
        let mut wrong_packet = total_request(0, 0);
        wrong_packet.packet_id = 1;
        assert!(handle_total(&wrong_packet, &[]).is_none());
    }

    #[test]
    fn batch_counts_templates_in_request_order_including_duplicates_and_zeros() {
        let request = crate::testkit::frame(
            BATCH_REQUEST_PACKET_ID,
            456,
            &proto::Cs12212 {
                ship_id_list: vec![1001, 1002, 1001, 9999],
            },
        );
        let response = handle_batch(&request, &[1, 2, 3, 4], |id| match id {
            1 | 2 => Some(1001),
            3 => Some(1002),
            _ => None,
        })
        .unwrap();
        assert_eq!(
            batch(&response),
            [(1001, 2), (1002, 1), (1001, 2), (9999, 0)]
        );
        assert_eq!(response.packet_id, BATCH_RESPONSE_PACKET_ID);
        assert_eq!(response.packet_index, 456);
    }

    #[test]
    fn batch_empty_request_returns_empty_result() {
        let request = crate::testkit::frame(
            BATCH_REQUEST_PACKET_ID,
            1,
            &proto::Cs12212 {
                ship_id_list: Vec::new(),
            },
        );
        assert!(batch(&handle_batch(&request, &[1], |_| Some(1001)).unwrap()).is_empty());
    }

    #[test]
    fn batch_rejects_malformed_wrong_marker_or_packet() {
        assert!(
            handle_batch(
                &crate::testkit::payload_frame(BATCH_REQUEST_PACKET_ID, 0, vec![0xff]),
                &[],
                |_| None,
            )
            .is_none()
        );
        let mut wrong_marker =
            crate::testkit::frame(BATCH_REQUEST_PACKET_ID, 0, &proto::Cs12212::default());
        wrong_marker.marker = 1;
        assert!(handle_batch(&wrong_marker, &[], |_| None).is_none());
        let mut wrong_packet =
            crate::testkit::frame(BATCH_REQUEST_PACKET_ID, 0, &proto::Cs12212::default());
        wrong_packet.packet_id = 1;
        assert!(handle_batch(&wrong_packet, &[], |_| None).is_none());
    }
}
