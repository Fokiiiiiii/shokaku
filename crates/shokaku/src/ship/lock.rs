use prost::Message;
use std::collections::BTreeSet;

use crate::packet::Required;
use crate::protocol::Frame;
use shokaku_core::proto::{Cs12022, Sc12023};

pub const REQUEST_PACKET_ID: u16 = 12_022;
pub const RESPONSE_PACKET_ID: u16 = 12_023;

pub struct ShipLock;

impl crate::packet::Packet for ShipLock {
    const REQUEST: u16 = REQUEST_PACKET_ID;
    const RESPONSE: u16 = RESPONSE_PACKET_ID;
    type Request = Cs12022;
    type Response = Sc12023;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShipLockError {
    NotOwned,
    PersistFailed,
}

impl From<ShipLockError> for u32 {
    fn from(_: ShipLockError) -> Self {
        1
    }
}

pub fn evaluate(
    ship_ids: &[u32],
    locked: u32,
    owned_ids: &BTreeSet<u32>,
) -> Option<Result<(), ShipLockError>> {
    if locked > 1 || ship_ids.contains(&0) {
        return None;
    }
    Some(if ship_ids.iter().all(|id| owned_ids.contains(id)) {
        Ok(())
    } else {
        Err(ShipLockError::NotOwned)
    })
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs12022,
) -> Option<Sc12023> {
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let owned = state.read(Some(commander.0), |doc| {
        crate::login::roster::Roster::new(snapshot, ctx.grant, doc)
            .owned_ids()
            .clone()
    })?;
    let decision = evaluate(&request.ship_id_list, request.is_locked, &owned)?;
    let result = match decision {
        Err(e) => u32::from(e),
        Ok(()) => {
            if state
                .write(Some(commander.0), |doc| {
                    for id in &request.ship_id_list {
                        doc.set_ship_lock(*id, request.is_locked != 0).ok_or(())?;
                    }
                    Ok::<_, ()>(())
                })?
                .is_ok()
            {
                0
            } else {
                u32::from(ShipLockError::PersistFailed)
            }
        }
    };
    Some(Sc12023 { result })
}

fn response(frame: &Frame, result: u32) -> Option<Frame> {
    crate::protocol::reply(frame, RESPONSE_PACKET_ID, &Sc12023 { result })
}

pub fn handle(
    frame: &Frame,
    owned_ids: &BTreeSet<u32>,
    persist: impl FnOnce(&[u32], bool) -> bool,
) -> Option<Frame> {
    if frame.marker != 0 || frame.packet_id != REQUEST_PACKET_ID {
        return None;
    }
    if !crate::wire::has_fields(&frame.payload, Cs12022::REQUIRED) {
        return None;
    }
    let request = Cs12022::decode(frame.payload.as_slice()).ok()?;
    let locked = request.is_locked;
    let result = evaluate(&request.ship_id_list, locked, owned_ids)?;
    let result = match result {
        Ok(()) if persist(&request.ship_id_list, locked != 0) => Ok(()),
        Ok(()) => Err(ShipLockError::PersistFailed),
        Err(error) => Err(error),
    };
    response(frame, result.map_or_else(u32::from, |_| 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_owned_ids_in_request_order() {
        let request = crate::network::testkit::payload_frame(
            REQUEST_PACKET_ID,
            0x1234,
            Cs12022 {
                ship_id_list: vec![91, 17, 42],
                is_locked: 1,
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
            Sc12023::decode(output.payload.as_slice()).unwrap().result,
            0
        );
    }

    #[test]
    fn empty_ship_list_succeeds_and_persists_empty_list() {
        let request = crate::network::testkit::payload_frame(
            REQUEST_PACKET_ID,
            0x1234,
            Cs12022 {
                ship_id_list: vec![],
                is_locked: 1,
            }
            .encode_to_vec(),
        );
        let mut called = false;
        let output = handle(&request, &BTreeSet::new(), |ids, locked| {
            called = true;
            assert!(ids.is_empty());
            assert!(locked);
            true
        })
        .unwrap();
        assert!(called);
        assert_eq!(
            Sc12023::decode(output.payload.as_slice()).unwrap().result,
            0
        );
    }

    #[test]
    fn rejects_the_whole_request_when_any_ship_is_unowned() {
        let request = crate::network::testkit::payload_frame(
            REQUEST_PACKET_ID,
            0x1234,
            Cs12022 {
                ship_id_list: vec![17, 999, 42],
                is_locked: 0,
            }
            .encode_to_vec(),
        );
        let owned = BTreeSet::from([17, 42]);
        let output = handle(&request, &owned, |_, _| panic!("must not persist")).unwrap();
        assert_eq!(
            Sc12023::decode(output.payload.as_slice()).unwrap().result,
            1
        );
    }

    #[test]
    fn malformed_and_missing_required_fields_are_silent() {
        let owned = BTreeSet::from([17]);
        assert!(
            handle(
                &crate::network::testkit::payload_frame(REQUEST_PACKET_ID, 0x1234, vec![0x08]),
                &owned,
                |_, _| true
            )
            .is_none()
        );
        let missing_lock =
            crate::network::testkit::payload_frame(REQUEST_PACKET_ID, 0x1234, vec![8, 17]);
        assert!(handle(&missing_lock, &owned, |_, _| true).is_none());
    }
}
