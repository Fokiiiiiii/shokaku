use prost::Message;

use crate::{packet::Required, proto, protocol::Frame};

pub const REQUEST_PACKET_ID: u16 = 11_800;
pub const RESPONSE_PACKET_ID: u16 = 11_801;
pub const BATCH_REQUEST_PACKET_ID: u16 = 12_212;
pub const BATCH_RESPONSE_PACKET_ID: u16 = 12_213;

pub fn known_research_ships(
    snapshot: Option<&[u8]>,
    research: Option<&crate::fleet::technology_start::TechnologyResearchState>,
) -> std::collections::BTreeSet<u32> {
    let mut ids = snapshot
        .and_then(|bytes| proto::Sc63100::decode(bytes).ok())
        .into_iter()
        .flat_map(|list| list.blueprint_list.into_iter().map(|entry| entry.ship_id))
        .filter(|id| *id != 0)
        .collect::<std::collections::BTreeSet<_>>();
    if let Some(research) = research {
        ids.extend(research.active_ship_id);
        ids.extend(research.blueprint_ids.values().copied());
        for bytes in research
            .blueprint_ship
            .iter()
            .chain(research.unlocked_blueprint_ships.values())
        {
            if let Ok(ship) = proto::Shipinfo::decode(bytes.as_slice())
                && ship.id != 0
            {
                ids.insert(ship.id);
            }
        }
    }
    ids
}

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
    is_research_ship: impl Fn(u32) -> bool,
) -> Option<Frame> {
    if frame.marker != 0 || frame.packet_id != BATCH_REQUEST_PACKET_ID {
        return None;
    }
    let request = proto::Cs12212::decode(frame.payload.as_slice()).ok()?;
    let response = proto::Sc12213 {
        ship_count_list: phantom_progress(request.ship_id_list, |id| {
            owned_ship_ids.contains(&id) && is_research_ship(id)
        }),
    };
    crate::protocol::reply(frame, BATCH_RESPONSE_PACKET_ID, &response)
}

pub fn phantom_progress(
    ids: impl IntoIterator<Item = u32>,
    mut is_research_ship: impl FnMut(u32) -> bool,
) -> Vec<proto::Kvdata> {
    let mut seen = std::collections::BTreeSet::new();
    ids.into_iter()
        .filter(|id| seen.insert(*id) && is_research_ship(*id))
        .map(|key| proto::Kvdata { key, value: 0 })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_research_ships_combines_login_and_saved_research() {
        let snapshot = proto::Sc63100 {
            blueprint_list: vec![proto::Bluprintinfo {
                ship_id: 12,
                ..Default::default()
            }],
            ..Default::default()
        }
        .encode_to_vec();
        let ship = |id| {
            proto::Shipinfo {
                id,
                ..Default::default()
            }
            .encode_to_vec()
        };
        let research = crate::fleet::technology_start::TechnologyResearchState {
            blueprint_ship: Some(ship(13)),
            unlocked_blueprint_ships: [(1, ship(14))].into(),
            ..Default::default()
        };
        assert_eq!(
            known_research_ships(Some(&snapshot), Some(&research)),
            [12, 13, 14].into()
        );
        assert!(known_research_ships(None, None).is_empty());
    }

    fn total_request(kind: u32, index: u16) -> Frame {
        crate::network::testkit::frame(REQUEST_PACKET_ID, index, &proto::Cs11800 { r#type: kind })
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
                &crate::network::testkit::payload_frame(REQUEST_PACKET_ID, 0, vec![0xff]),
                &[],
            )
            .is_none()
        );
        assert!(
            handle_total(
                &crate::network::testkit::payload_frame(REQUEST_PACKET_ID, 0, vec![]),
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
    fn batch_returns_owned_research_ship_ids_once_in_request_order() {
        let request = crate::network::testkit::frame(
            BATCH_REQUEST_PACKET_ID,
            456,
            &proto::Cs12212 {
                ship_id_list: vec![3, 1, 3, 4, 9999],
            },
        );
        let response = handle_batch(&request, &[1, 2, 3, 4], |id| matches!(id, 1..=3)).unwrap();
        assert_eq!(batch(&response), [(3, 0), (1, 0)]);
        assert_eq!(response.packet_id, BATCH_RESPONSE_PACKET_ID);
        assert_eq!(response.packet_index, 456);
    }

    #[test]
    fn batch_empty_request_returns_empty_result() {
        let request = crate::network::testkit::frame(
            BATCH_REQUEST_PACKET_ID,
            1,
            &proto::Cs12212 {
                ship_id_list: Vec::new(),
            },
        );
        assert!(batch(&handle_batch(&request, &[1], |_| true).unwrap()).is_empty());
    }

    #[test]
    fn batch_rejects_malformed_wrong_marker_or_packet() {
        assert!(
            handle_batch(
                &crate::network::testkit::payload_frame(BATCH_REQUEST_PACKET_ID, 0, vec![0xff]),
                &[],
                |_| false,
            )
            .is_none()
        );
        let mut wrong_marker =
            crate::network::testkit::frame(BATCH_REQUEST_PACKET_ID, 0, &proto::Cs12212::default());
        wrong_marker.marker = 1;
        assert!(handle_batch(&wrong_marker, &[], |_| false).is_none());
        let mut wrong_packet =
            crate::network::testkit::frame(BATCH_REQUEST_PACKET_ID, 0, &proto::Cs12212::default());
        wrong_packet.packet_id = 1;
        assert!(handle_batch(&wrong_packet, &[], |_| false).is_none());
    }
}
