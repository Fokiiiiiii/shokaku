use prost::Message;
use shokaku_core::proto::{Cs12040, Sc12041};
use std::collections::BTreeSet;

use crate::packet::Required;
use crate::protocol::Frame;

pub const REQUEST_PACKET_ID: u16 = 12_040;
pub const RESPONSE_PACKET_ID: u16 = 12_041;

pub struct ShipPreference;

impl crate::packet::Packet for ShipPreference {
    const REQUEST: u16 = REQUEST_PACKET_ID;
    const RESPONSE: u16 = RESPONSE_PACKET_ID;
    type Request = Cs12040;
    type Response = Sc12041;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreferenceError {
    InvalidShip,
    NotOwned,
    InvalidFlag,
    PersistFailed,
}

impl From<PreferenceError> for u32 {
    fn from(_: PreferenceError) -> Self {
        1
    }
}

pub fn evaluate(ship_id: u32, flag: u32, owned_ids: &BTreeSet<u32>) -> Result<(), PreferenceError> {
    if ship_id == 0 {
        Err(PreferenceError::InvalidShip)
    } else if !owned_ids.contains(&ship_id) {
        Err(PreferenceError::NotOwned)
    } else if flag > 1 {
        Err(PreferenceError::InvalidFlag)
    } else {
        Ok(())
    }
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs12040,
) -> Option<Sc12041> {
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let owned = state.read(Some(commander.0), |doc| {
        crate::login::roster::Roster::new(snapshot, ctx.grant, doc)
            .owned_ids()
            .clone()
    })?;
    let result = match evaluate(request.ship_id, request.flag, &owned) {
        Err(e) => u32::from(e),
        Ok(()) => {
            if state
                .write(Some(commander.0), |doc| {
                    doc.set_ship_preference(request.ship_id, request.flag)
                        .ok_or(())?;
                    Ok::<_, ()>(())
                })?
                .is_ok()
            {
                0
            } else {
                u32::from(PreferenceError::PersistFailed)
            }
        }
    };
    Some(Sc12041 { result })
}

pub fn handle(
    frame: &Frame,
    owned_ids: &BTreeSet<u32>,
    persist: impl FnOnce(u32, u32) -> bool,
) -> Option<Frame> {
    if frame.marker != 0 || frame.packet_id != REQUEST_PACKET_ID {
        return None;
    }
    if !crate::wire::has_fields(&frame.payload, Cs12040::REQUIRED) {
        return None;
    }
    let request = Cs12040::decode(frame.payload.as_slice()).ok()?;
    let ship_id = request.ship_id;
    let flag = request.flag;
    let result = match evaluate(ship_id, flag, owned_ids) {
        Ok(()) if persist(ship_id, flag) => Ok(()),
        Ok(()) => Err(PreferenceError::PersistFailed),
        Err(error) => Err(error),
    };
    crate::protocol::reply(
        frame,
        RESPONSE_PACKET_ID,
        &Sc12041 {
            result: result.map_or_else(u32::from, |_| 0),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_valid_tag_and_packet_index() {
        let request = crate::network::testkit::payload_frame(
            REQUEST_PACKET_ID,
            0xabcd,
            Cs12040 {
                ship_id: 7,
                flag: 1,
            }
            .encode_to_vec(),
        );
        let mut called = false;
        let response = handle(&request, &BTreeSet::from([7]), |id, flag| {
            called = true;
            assert_eq!((id, flag), (7, 1));
            true
        })
        .unwrap();
        assert!(called);
        assert_eq!(response.packet_index, 0xabcd);
        assert_eq!(
            Sc12041::decode(response.payload.as_slice()).unwrap().result,
            0
        );
    }

    #[test]
    fn rejects_unowned_and_invalid_values() {
        for request in [
            Cs12040 {
                ship_id: 8,
                flag: 0,
            },
            Cs12040 {
                ship_id: 7,
                flag: 2,
            },
        ] {
            let response = handle(
                &crate::network::testkit::payload_frame(
                    REQUEST_PACKET_ID,
                    0xabcd,
                    request.encode_to_vec(),
                ),
                &BTreeSet::from([7]),
                |_, _| panic!(),
            )
            .unwrap();
            assert_eq!(
                Sc12041::decode(response.payload.as_slice()).unwrap().result,
                1
            );
        }
    }

    #[test]
    fn malformed_or_missing_fields_are_silent() {
        let owned = BTreeSet::from([7]);
        assert!(
            handle(
                &crate::network::testkit::payload_frame(REQUEST_PACKET_ID, 0xabcd, vec![0xff]),
                &owned,
                |_, _| true
            )
            .is_none()
        );
        assert!(
            handle(
                &crate::network::testkit::payload_frame(REQUEST_PACKET_ID, 0xabcd, vec![8, 7]),
                &owned,
                |_, _| true
            )
            .is_none()
        );
    }
}
