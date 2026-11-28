use prost::Message;
use std::collections::BTreeSet;

use crate::protocol::Frame;
use shokaku_core::{
    packet::Required,
    proto::{Cs12202, Sc12203},
};

pub const REQUEST_PACKET_ID: u16 = 12_202;
pub const RESPONSE_PACKET_ID: u16 = 12_203;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SkinError {
    Success,
    InvalidShip,
    InvalidSkin,
    InvalidShadow,
    Persistence,
}

impl From<SkinError> for u32 {
    fn from(value: SkinError) -> Self {
        match value {
            SkinError::Success => 0,
            SkinError::InvalidShip
            | SkinError::InvalidSkin
            | SkinError::InvalidShadow
            | SkinError::Persistence => 1,
        }
    }
}

pub struct ShipFacts<'a> {
    pub owned: bool,
    pub ship_group: u32,
    pub owned_skin_ids: &'a BTreeSet<u32>,
    pub valid_shadow_ids: &'a BTreeSet<u32>,
}

pub fn remoulded(
    data: &crate::player::gamedata::GameData,
    group: u32,
    ship: &crate::proto::Shipinfo,
) -> bool {
    data.ship_trans(group).is_some_and(|trans| {
        trans.transform_list.iter().flatten().any(|(_, id)| {
            data.transform_node(*id).is_some_and(|node| {
                node.skin_id.is_some_and(|skin| skin != 0)
                    && node.max_level.is_some_and(|max| {
                        ship.transform_list
                            .iter()
                            .any(|entry| entry.id == *id && entry.level == max)
                    })
            })
        })
    })
}

pub fn shared_skin_allowed(
    share_groups: &[u32],
    skin_group: u32,
    skin_type: i32,
    intimacy: u32,
    proposed: bool,
) -> bool {
    share_groups.contains(&skin_group)
        && match skin_type {
            -1 | 2 | 3 => false,
            1 => proposed,
            _ => intimacy >= 10_000,
        }
}

pub fn validate(
    ship_id: u32,
    skin_id: u32,
    skin_shadow: u32,
    facts: &ShipFacts<'_>,
    skin_group: impl FnOnce(u32) -> Option<u32>,
) -> Result<(), SkinError> {
    if ship_id == 0 || !facts.owned {
        return Err(SkinError::InvalidShip);
    }
    if skin_shadow != 0 && !facts.valid_shadow_ids.contains(&skin_shadow) {
        return Err(SkinError::InvalidShadow);
    }
    if skin_id != 0 {
        let group_match = skin_group(skin_id) == Some(facts.ship_group);
        if !facts.owned_skin_ids.contains(&skin_id) || !group_match {
            return Err(SkinError::InvalidSkin);
        }
    }
    Ok(())
}

pub fn handle(
    frame: &Frame,
    facts: &ShipFacts<'_>,
    skin_group: impl FnOnce(u32) -> Option<u32>,
    persist: impl FnOnce(u32, u32, u32) -> bool,
) -> Option<Frame> {
    if frame.marker != 0 || frame.packet_id != REQUEST_PACKET_ID {
        return None;
    }
    if !crate::wire::has_fields(&frame.payload, Cs12202::REQUIRED) {
        return None;
    }
    let request = Cs12202::decode(frame.payload.as_slice()).ok()?;
    let validation = validate(
        request.ship_id,
        request.skin_id,
        request.skin_shadow,
        facts,
        skin_group,
    );
    let result = match validation {
        Ok(()) if persist(request.ship_id, request.skin_id, request.skin_shadow) => {
            SkinError::Success
        }
        Ok(()) => SkinError::Persistence,
        Err(error) => error,
    };
    crate::protocol::reply(
        frame,
        RESPONSE_PACKET_ID,
        &Sc12203 {
            result: result.into(),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts<'a>(skins: &'a BTreeSet<u32>, shadows: &'a BTreeSet<u32>) -> ShipFacts<'a> {
        ShipFacts {
            owned: true,
            ship_group: 10,
            owned_skin_ids: skins,
            valid_shadow_ids: shadows,
        }
    }

    #[test]
    fn shared_skins_require_compatible_group_and_affinity_or_oath() {
        assert!(shared_skin_allowed(&[11], 11, 0, 10_000, false));
        assert!(!shared_skin_allowed(&[11], 11, 0, 9_999, false));
        assert!(shared_skin_allowed(&[11], 11, 1, 0, true));
        assert!(!shared_skin_allowed(&[11], 11, 1, 10_000, false));
        assert!(!shared_skin_allowed(&[11], 11, 2, 10_000, true));
        assert!(!shared_skin_allowed(&[12], 11, 0, 10_000, true));
    }

    #[test]
    fn requires_owned_skin_and_matching_group() {
        let skins = BTreeSet::from([77]);
        let shadows = BTreeSet::from([2]);
        let ship = facts(&skins, &shadows);
        assert_eq!(validate(1, 0, 0, &ship, |_| None), Ok(()));
        assert_eq!(validate(1, 77, 0, &ship, |_| Some(10)), Ok(()));
        assert_eq!(
            validate(1, 77, 0, &ship, |_| Some(11)),
            Err(SkinError::InvalidSkin)
        );
        let unowned = BTreeSet::new();
        let ship_without_skin = facts(&unowned, &shadows);
        assert_eq!(
            validate(1, 88, 0, &ship_without_skin, |_| Some(10)),
            Err(SkinError::InvalidSkin)
        );
    }

    #[test]
    fn rejects_each_invalid_fact() {
        let skins = BTreeSet::new();
        let shadows = BTreeSet::from([2]);
        let mut ship = facts(&skins, &shadows);
        assert_eq!(
            validate(0, 0, 0, &ship, |_| None),
            Err(SkinError::InvalidShip)
        );
        ship.owned = false;
        assert_eq!(
            validate(1, 0, 0, &ship, |_| None),
            Err(SkinError::InvalidShip)
        );
        ship.owned = true;
        assert_eq!(
            validate(1, 88, 0, &ship, |_| Some(11)),
            Err(SkinError::InvalidSkin)
        );
        assert_eq!(
            validate(1, 0, 3, &ship, |_| None),
            Err(SkinError::InvalidShadow)
        );
    }

    #[test]
    fn result_codes_cover_every_variant() {
        assert_eq!(u32::from(SkinError::Success), 0);
        for error in [
            SkinError::InvalidShip,
            SkinError::InvalidSkin,
            SkinError::InvalidShadow,
            SkinError::Persistence,
        ] {
            assert_eq!(u32::from(error), 1);
        }
    }

    #[test]
    fn adapter_persists_and_keeps_packet_index() {
        let skins = BTreeSet::from([77]);
        let shadows = BTreeSet::from([2]);
        let ship = facts(&skins, &shadows);
        let request = crate::network::testkit::payload_frame(
            REQUEST_PACKET_ID,
            0x1234,
            Cs12202 {
                ship_id: 9,
                skin_id: 77,
                skin_shadow: 2,
            }
            .encode_to_vec(),
        );
        let mut called = false;
        let response = handle(
            &request,
            &ship,
            |_| Some(10),
            |id, skin, shadow| {
                called = true;
                assert_eq!((id, skin, shadow), (9, 77, 2));
                true
            },
        )
        .unwrap();
        assert!(called);
        assert_eq!(response.packet_index, request.packet_index);
        assert_eq!(
            Sc12203::decode(response.payload.as_slice()).unwrap().result,
            0
        );
    }

    #[test]
    fn adapter_responds_with_rejections_without_persisting_and_is_silent_on_malformed() {
        let skins = BTreeSet::new();
        let shadows = BTreeSet::from([2]);
        let ship = facts(&skins, &shadows);
        for request in [
            Cs12202 {
                ship_id: 9,
                skin_id: 999,
                skin_shadow: 0,
            },
            Cs12202 {
                ship_id: 9,
                skin_id: 0,
                skin_shadow: 3,
            },
        ] {
            let frame = crate::network::testkit::payload_frame(
                REQUEST_PACKET_ID,
                4,
                request.encode_to_vec(),
            );
            let response = handle(
                &frame,
                &ship,
                |_| None,
                |_, _, _| panic!("must not persist"),
            )
            .unwrap();
            assert_eq!(
                Sc12203::decode(response.payload.as_slice()).unwrap().result,
                1
            );
        }
        assert!(
            handle(
                &crate::network::testkit::payload_frame(REQUEST_PACKET_ID, 4, vec![0xff]),
                &ship,
                |_| None,
                |_, _, _| true
            )
            .is_none()
        );
        assert!(
            handle(
                &crate::network::testkit::payload_frame(REQUEST_PACKET_ID, 4, vec![]),
                &ship,
                |_| None,
                |_, _, _| true
            )
            .is_none()
        );
        assert!(
            handle(
                &crate::network::testkit::payload_frame(REQUEST_PACKET_ID + 1, 4, vec![]),
                &ship,
                |_| None,
                |_, _, _| true
            )
            .is_none()
        );
    }
}
