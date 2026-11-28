use prost::Message;
use shokaku_core::proto::{Cs12034, Sc12035};
use std::collections::{BTreeMap, BTreeSet};

use crate::packet::Required;
use crate::protocol::Frame;

pub const REQUEST_PACKET_ID: u16 = 12_034;
pub const RESPONSE_PACKET_ID: u16 = 12_035;
pub const RENAME_COOLDOWN: u32 = 2_592_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenameError {
    NotOwned,
    NotProposed,
    Cooldown,
    InvalidName,
    PersistFailed,
}

impl From<RenameError> for u32 {
    fn from(error: RenameError) -> Self {
        match error {
            RenameError::Cooldown => 4,
            RenameError::NotOwned
            | RenameError::NotProposed
            | RenameError::InvalidName
            | RenameError::PersistFailed => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ShipRenameInfo {
    pub proposed: bool,
    pub rename_time: u32,
}

pub struct ShipRename;

impl crate::packet::Packet for ShipRename {
    const REQUEST: u16 = REQUEST_PACKET_ID;
    const RESPONSE: u16 = RESPONSE_PACKET_ID;
    type Request = Cs12034;
    type Response = Sc12035;
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.chars().count() <= 40 && !name.chars().any(char::is_control)
}

pub fn evaluate(
    ship_id: u32,
    name: &str,
    owned_ids: &BTreeSet<u32>,
    snapshot_info: &BTreeMap<u32, ShipRenameInfo>,
    saved_times: &BTreeMap<u32, u32>,
    now: u32,
) -> Result<(), RenameError> {
    if ship_id == 0 || !owned_ids.contains(&ship_id) {
        return Err(RenameError::NotOwned);
    }
    let Some(info) = snapshot_info.get(&ship_id) else {
        return Err(RenameError::NotProposed);
    };
    if !info.proposed {
        return Err(RenameError::NotProposed);
    }
    let last_rename = saved_times
        .get(&ship_id)
        .copied()
        .unwrap_or(0)
        .max(info.rename_time);
    if u64::from(last_rename) + u64::from(RENAME_COOLDOWN) > u64::from(now) {
        Err(RenameError::Cooldown)
    } else if !name.is_empty() && !valid_name(name) {
        Err(RenameError::InvalidName)
    } else {
        Ok(())
    }
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs12034,
) -> Option<Sc12035> {
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let owned = state.read(Some(commander.0), |doc| {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        if let Some(game_data) = ctx.gamedata
            && roster
                .ship(request.ship_id)
                .and_then(|ship| game_data.ship(ship.template_id))
                .is_some_and(|ship| ship.nationality == 107)
        {
            return Err(());
        }
        Ok(roster.owned_ids().clone())
    })?;
    let Ok(owned) = owned else {
        return Some(Sc12035 { result: 1 });
    };
    let now = ctx.clock.unix_seconds();
    let result = state.write(Some(commander.0), |doc| {
        let saved = doc
            .ship_names
            .iter()
            .map(|(id, value)| (*id, value.rename_time))
            .collect();
        let info = crate::login::roster::Roster::new(snapshot, ctx.grant, doc)
            .ship(request.ship_id)
            .map(|ship| {
                (
                    request.ship_id,
                    ShipRenameInfo {
                        proposed: ship.proposed,
                        rename_time: ship.rename_time,
                    },
                )
            })
            .into_iter()
            .collect();
        evaluate(request.ship_id, &request.name, &owned, &info, &saved, now)?;
        doc.ship_names.insert(
            request.ship_id,
            crate::player::document::ShipProgress {
                name: request.name,
                rename_time: now,
            },
        );
        Ok::<_, RenameError>(())
    })?;
    let result = match result {
        Ok(()) => 0,
        Err(crate::player::store::StoreError::Rejected(e)) => u32::from(e),
        Err(crate::player::store::StoreError::Persist(_)) => u32::from(RenameError::PersistFailed),
    };
    Some(Sc12035 { result })
}

pub fn handle(
    frame: &Frame,
    owned_ids: &BTreeSet<u32>,
    snapshot_info: &BTreeMap<u32, ShipRenameInfo>,
    saved_times: &BTreeMap<u32, u32>,
    now: u32,
    persist: impl FnOnce(u32, &str, u32) -> bool,
) -> Option<Frame> {
    if frame.marker != 0 || frame.packet_id != REQUEST_PACKET_ID {
        return None;
    }
    if !crate::wire::has_fields(&frame.payload, Cs12034::REQUIRED) {
        return None;
    }
    let request = Cs12034::decode(frame.payload.as_slice()).ok()?;
    let ship_id = request.ship_id;
    let name = request.name;
    let result = match evaluate(ship_id, &name, owned_ids, snapshot_info, saved_times, now) {
        Ok(()) if persist(ship_id, &name, now) => Ok(()),
        Ok(()) => Err(RenameError::PersistFailed),
        Err(error) => Err(error),
    };
    let result = result.map_or_else(u32::from, |_| 0);
    crate::protocol::reply(frame, RESPONSE_PACKET_ID, &Sc12035 { result })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(name: &str) -> Frame {
        crate::network::testkit::payload_frame(
            REQUEST_PACKET_ID,
            9,
            Cs12034 {
                ship_id: 3,
                name: name.to_owned(),
            }
            .encode_to_vec(),
        )
    }
    fn info(time: u32) -> BTreeMap<u32, ShipRenameInfo> {
        BTreeMap::from([(
            3,
            ShipRenameInfo {
                proposed: true,
                rename_time: time,
            },
        )])
    }
    fn result(response: Frame) -> u32 {
        Sc12035::decode(response.payload.as_slice()).unwrap().result
    }

    #[test]
    fn requires_proposal_and_cooldown_boundary_then_persists_current_time() {
        let owned = BTreeSet::from([3]);
        let now = 3_000_000;
        let mut unproposed = info(0);
        unproposed.get_mut(&3).unwrap().proposed = false;
        let called = std::cell::Cell::new(false);
        assert_eq!(
            result(
                handle(
                    &request("New"),
                    &owned,
                    &unproposed,
                    &BTreeMap::new(),
                    now,
                    |_, _, _| {
                        called.set(true);
                        true
                    }
                )
                .unwrap()
            ),
            1
        );
        assert!(!called.get());
        let timestamp = now - RENAME_COOLDOWN;
        assert_eq!(
            result(
                handle(
                    &request("New"),
                    &owned,
                    &info(timestamp),
                    &BTreeMap::new(),
                    now - 1,
                    |_, _, _| panic!()
                )
                .unwrap()
            ),
            4
        );
        let saved = std::cell::Cell::new(0);
        let response = handle(
            &request("New"),
            &owned,
            &info(timestamp),
            &BTreeMap::new(),
            now,
            |_, _, time| {
                saved.set(time);
                true
            },
        )
        .unwrap();
        assert_eq!(result(response), 0);
        assert_eq!(saved.get(), now);
    }

    #[test]
    fn newest_snapshot_time_and_empty_name_still_check_requirements() {
        let owned = BTreeSet::from([3]);
        let now = 3_000_000;
        let newer_snapshot = info(now - RENAME_COOLDOWN + 1);
        assert_eq!(
            result(
                handle(
                    &request(""),
                    &owned,
                    &newer_snapshot,
                    &BTreeMap::from([(3, 0)]),
                    now,
                    |_, _, _| panic!()
                )
                .unwrap()
            ),
            4
        );
        assert_eq!(
            result(
                handle(
                    &request(""),
                    &owned,
                    &info(0),
                    &BTreeMap::new(),
                    now,
                    |_, name, _| name.is_empty()
                )
                .unwrap()
            ),
            0
        );
    }

    #[test]
    fn malformed_or_missing_fields_are_silent() {
        let owned = BTreeSet::from([3]);
        assert!(
            handle(
                &crate::network::testkit::payload_frame(REQUEST_PACKET_ID, 9, vec![0xff]),
                &owned,
                &info(0),
                &BTreeMap::new(),
                3_000_000,
                |_, _, _| true
            )
            .is_none()
        );
        let mut wrong_marker = request("Name");
        wrong_marker.marker = 1;
        assert!(
            handle(
                &wrong_marker,
                &owned,
                &info(0),
                &BTreeMap::new(),
                3_000_000,
                |_, _, _| true
            )
            .is_none()
        );
    }

    #[test]
    fn unowned_and_invalid_names_are_rejected_without_persisting() {
        let owned = BTreeSet::from([3]);
        for (ships, name) in [(BTreeSet::new(), "Name"), (owned, "x\n")] {
            assert_eq!(
                result(
                    handle(
                        &request(name),
                        &ships,
                        &info(0),
                        &BTreeMap::new(),
                        3_000_000,
                        |_, _, _| panic!()
                    )
                    .unwrap()
                ),
                1
            );
        }
    }
}
