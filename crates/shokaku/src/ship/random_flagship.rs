use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use crate::{packet::Required, proto, protocol::Frame};

pub const ENABLE_REQUEST_PACKET_ID: u16 = 12_204;
pub const ENABLE_RESPONSE_PACKET_ID: u16 = 12_205;
pub const MODE_REQUEST_PACKET_ID: u16 = 12_206;
pub const MODE_RESPONSE_PACKET_ID: u16 = 12_207;
pub const SHIPS_REQUEST_PACKET_ID: u16 = 12_208;
pub const SHIPS_RESPONSE_PACKET_ID: u16 = 12_209;
pub const MAX_SHADOW: u32 = 6;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RandomFlagshipShip {
    pub ship_id: u32,
    pub shadow: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RandomFlagship {
    pub enabled: bool,
    pub mode: u32,
    pub ships: Vec<RandomFlagshipShip>,
}

impl Default for RandomFlagship {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: 1,
            ships: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct RandomFlagshipFacts {
    pub owned_ships: BTreeSet<u32>,
    pub owned_phantoms: BTreeSet<(u32, u32)>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RandomFlagshipError {
    InvalidValue,
    UnownedShip,
    InvalidPhantom,
    DuplicateShip,
    EmptyCustomList,
    PersistenceFailed,
}

impl From<RandomFlagshipError> for u32 {
    fn from(_: RandomFlagshipError) -> Self {
        1
    }
}

pub fn validate(
    setting: &RandomFlagship,
    facts: &RandomFlagshipFacts,
) -> Result<(), RandomFlagshipError> {
    if !(1..=3).contains(&setting.mode) {
        return Err(RandomFlagshipError::InvalidValue);
    }
    let mut seen = BTreeSet::new();
    for ship in &setting.ships {
        if ship.ship_id == 0 || !facts.owned_ships.contains(&ship.ship_id) {
            return Err(RandomFlagshipError::UnownedShip);
        }
        if ship.shadow > MAX_SHADOW || !facts.owned_phantoms.contains(&(ship.ship_id, ship.shadow))
        {
            return Err(RandomFlagshipError::InvalidPhantom);
        }
        if !seen.insert((ship.ship_id, ship.shadow)) {
            return Err(RandomFlagshipError::DuplicateShip);
        }
    }
    if setting.enabled && setting.mode == 3 && setting.ships.is_empty() {
        return Err(RandomFlagshipError::EmptyCustomList);
    }
    Ok(())
}

fn reply(frame: &Frame, packet_id: u16, response: impl Message) -> Option<Frame> {
    crate::protocol::reply(frame, packet_id, &response)
}

pub fn handle_enable(
    frame: &Frame,
    current: &RandomFlagship,
    facts: &RandomFlagshipFacts,
    persist: impl FnOnce(RandomFlagship) -> bool,
) -> Option<Frame> {
    if frame.marker != 0 || frame.packet_id != ENABLE_REQUEST_PACKET_ID {
        return None;
    }
    if !crate::wire::has_fields(&frame.payload, proto::Cs12204::REQUIRED) {
        return None;
    }
    let request = proto::Cs12204::decode(frame.payload.as_slice()).ok()?;
    let mut next = current.clone();
    next.enabled = match request.flag {
        0 => false,
        1 => true,
        _ => {
            return reply(
                frame,
                ENABLE_RESPONSE_PACKET_ID,
                proto::Sc12205 {
                    result: RandomFlagshipError::InvalidValue.into(),
                },
            );
        }
    };
    let result = match validate(&next, facts) {
        Ok(()) => {
            if persist(next) {
                0
            } else {
                RandomFlagshipError::PersistenceFailed.into()
            }
        }
        Err(error) => error.into(),
    };
    reply(frame, ENABLE_RESPONSE_PACKET_ID, proto::Sc12205 { result })
}

pub fn handle_mode(
    frame: &Frame,
    current: &RandomFlagship,
    facts: &RandomFlagshipFacts,
    persist: impl FnOnce(RandomFlagship) -> bool,
) -> Option<Frame> {
    if frame.marker != 0 || frame.packet_id != MODE_REQUEST_PACKET_ID {
        return None;
    }
    if !crate::wire::has_fields(&frame.payload, proto::Cs12206::REQUIRED) {
        return None;
    }
    let request = proto::Cs12206::decode(frame.payload.as_slice()).ok()?;
    let mut next = current.clone();
    next.mode = request.flag;
    let result = match validate(&next, facts) {
        Ok(()) => {
            if persist(next) {
                0
            } else {
                RandomFlagshipError::PersistenceFailed.into()
            }
        }
        Err(error) => error.into(),
    };
    reply(frame, MODE_RESPONSE_PACKET_ID, proto::Sc12207 { result })
}

pub fn handle_ships(
    frame: &Frame,
    current: &RandomFlagship,
    facts: &RandomFlagshipFacts,
    persist: impl FnOnce(RandomFlagship) -> bool,
) -> Option<Frame> {
    if frame.marker != 0 || frame.packet_id != SHIPS_REQUEST_PACKET_ID {
        return None;
    }
    if !crate::wire::has_fields(&frame.payload, proto::Cs12208::REQUIRED) {
        return None;
    }
    let request = proto::Cs12208::decode(frame.payload.as_slice()).ok()?;
    if request.ship_shadow_list.is_empty() || request.ship_shadow_list.len() > 300 {
        return reply(
            frame,
            SHIPS_RESPONSE_PACKET_ID,
            proto::Sc12209 {
                result: RandomFlagshipError::InvalidValue.into(),
            },
        );
    }
    let wire = crate::wire::WireMessage::parse(&frame.payload)?;
    let nested_values: Vec<_> = wire
        .repeated(1)
        .filter_map(crate::wire::WireValue::as_bytes)
        .collect();
    if nested_values.len() != request.ship_shadow_list.len() {
        return None;
    }
    for nested_bytes in nested_values {
        if !crate::wire::has_fields(nested_bytes, proto::Kvdata2::REQUIRED) {
            return None;
        }
    }
    let mut next = current.clone();
    for entry in request.ship_shadow_list {
        if entry.value2 > 1 {
            return reply(
                frame,
                SHIPS_RESPONSE_PACKET_ID,
                proto::Sc12209 {
                    result: RandomFlagshipError::InvalidValue.into(),
                },
            );
        }
        let ship = RandomFlagshipShip {
            ship_id: entry.key,
            shadow: entry.value1,
        };
        if entry.value2 == 1 {
            if !next
                .ships
                .iter()
                .any(|s| s.ship_id == ship.ship_id && s.shadow == ship.shadow)
            {
                next.ships.push(ship);
            }
        } else {
            next.ships
                .retain(|s| s.ship_id != ship.ship_id || s.shadow != ship.shadow);
        }
    }
    let result = match validate(&next, facts) {
        Ok(()) => {
            if persist(next) {
                0
            } else {
                RandomFlagshipError::PersistenceFailed.into()
            }
        }
        Err(error) => error.into(),
    };
    reply(frame, SHIPS_RESPONSE_PACKET_ID, proto::Sc12209 { result })
}

#[cfg(test)]
mod tests {
    use super::*;
    use prost::Message;

    fn facts() -> RandomFlagshipFacts {
        RandomFlagshipFacts {
            owned_ships: BTreeSet::from([7]),
            owned_phantoms: BTreeSet::from([(7, 0), (7, 6)]),
        }
    }

    fn current() -> RandomFlagship {
        RandomFlagship {
            enabled: false,
            mode: 1,
            ships: vec![],
        }
    }

    fn frame(packet: u16, body: Vec<u8>) -> Frame {
        crate::network::testkit::payload_frame(packet, 0x4321, body)
    }

    #[test]
    fn validation_table() {
        let facts = facts();
        let mut setting = current();
        assert_eq!(validate(&setting, &facts), Ok(()));
        setting.mode = 3;
        setting.enabled = true;
        assert_eq!(
            validate(&setting, &facts),
            Err(RandomFlagshipError::EmptyCustomList)
        );
        setting.ships.push(RandomFlagshipShip {
            ship_id: 7,
            shadow: 6,
        });
        assert_eq!(validate(&setting, &facts), Ok(()));
        setting.ships.push(RandomFlagshipShip {
            ship_id: 7,
            shadow: 6,
        });
        assert_eq!(
            validate(&setting, &facts),
            Err(RandomFlagshipError::DuplicateShip)
        );
        setting.ships = vec![RandomFlagshipShip {
            ship_id: 8,
            shadow: 0,
        }];
        assert_eq!(
            validate(&setting, &facts),
            Err(RandomFlagshipError::UnownedShip)
        );
        setting.ships = vec![RandomFlagshipShip {
            ship_id: 7,
            shadow: 7,
        }];
        assert_eq!(
            validate(&setting, &facts),
            Err(RandomFlagshipError::InvalidPhantom)
        );
        setting.ships = vec![];
        setting.enabled = false;
        setting.mode = 4;
        assert_eq!(
            validate(&setting, &facts),
            Err(RandomFlagshipError::InvalidValue)
        );
    }

    #[test]
    fn enable_and_mode_persist_whole_setting_and_keep_packet_index() {
        let facts = facts();
        let enabled = frame(
            ENABLE_REQUEST_PACKET_ID,
            proto::Cs12204 { flag: 1 }.encode_to_vec(),
        );
        let response = handle_enable(&enabled, &current(), &facts, |value| {
            assert!(value.enabled);
            true
        })
        .unwrap();
        assert_eq!(response.packet_index, 0x4321);
        assert_eq!(
            proto::Sc12205::decode(response.payload.as_slice())
                .unwrap()
                .result,
            0
        );

        let mode = frame(
            MODE_REQUEST_PACKET_ID,
            proto::Cs12206 { flag: 3 }.encode_to_vec(),
        );
        let response = handle_mode(&mode, &current(), &facts, |value| {
            assert_eq!(value.mode, 3);
            true
        })
        .unwrap();
        assert_eq!(
            proto::Sc12207::decode(response.payload.as_slice())
                .unwrap()
                .result,
            0
        );
    }

    #[test]
    fn ship_updates_validate_and_persist_new_state() {
        let facts = facts();
        let request = frame(
            SHIPS_REQUEST_PACKET_ID,
            proto::Cs12208 {
                ship_shadow_list: vec![proto::Kvdata2 {
                    key: 7,
                    value1: 6,
                    value2: 1,
                }],
            }
            .encode_to_vec(),
        );
        let response = handle_ships(&request, &current(), &facts, |value| {
            assert_eq!(
                value.ships,
                [RandomFlagshipShip {
                    ship_id: 7,
                    shadow: 6
                }]
            );
            true
        })
        .unwrap();
        assert_eq!(response.packet_index, 0x4321);
        assert_eq!(
            proto::Sc12209::decode(response.payload.as_slice())
                .unwrap()
                .result,
            0
        );
        let malformed = frame(SHIPS_REQUEST_PACKET_ID, vec![0xff]);
        assert!(handle_ships(&malformed, &current(), &facts, |_| true).is_none());
    }

    #[test]
    fn every_error_maps_to_failure_and_invalid_requests_do_not_persist() {
        for error in [
            RandomFlagshipError::InvalidValue,
            RandomFlagshipError::UnownedShip,
            RandomFlagshipError::InvalidPhantom,
            RandomFlagshipError::DuplicateShip,
            RandomFlagshipError::EmptyCustomList,
            RandomFlagshipError::PersistenceFailed,
        ] {
            assert_eq!(u32::from(error), 1);
        }
        let req = frame(
            ENABLE_REQUEST_PACKET_ID,
            proto::Cs12204 { flag: 2 }.encode_to_vec(),
        );
        let called = std::cell::Cell::new(false);
        let response = handle_enable(&req, &current(), &facts(), |_| {
            called.set(true);
            true
        })
        .unwrap();
        assert!(!called.get());
        assert_eq!(
            proto::Sc12205::decode(response.payload.as_slice())
                .unwrap()
                .result,
            1
        );
        assert!(
            handle_enable(
                &frame(ENABLE_REQUEST_PACKET_ID, vec![0xff]),
                &current(),
                &facts(),
                |_| true
            )
            .is_none()
        );
    }
}
