use prost::Message;
use shokaku_core::proto::{Cs11007, Sc11008};

use crate::inventory::{Cost, DropKind, Inventory, InventoryError, Ledger};
use crate::protocol::Frame;

pub const REQUEST_PACKET_ID: u16 = 11_007;
pub const RESPONSE_PACKET_ID: u16 = 11_008;
pub const RENAME_COOLDOWN: u32 = 2_592_000;
pub const MINIMUM_LEVEL: u32 = 25;
pub const NAME_CHANGE_ITEM_ID: u32 = 15_009;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenameError {
    UnsupportedType,
    LevelTooLow,
    Cooldown,
    InvalidName,
    SameName,
    InsufficientItem,
    Inventory,
    PersistFailed,
}

impl From<RenameError> for u32 {
    fn from(error: RenameError) -> Self {
        match error {
            RenameError::UnsupportedType
            | RenameError::LevelTooLow
            | RenameError::Cooldown
            | RenameError::InvalidName
            | RenameError::SameName
            | RenameError::InsufficientItem
            | RenameError::Inventory
            | RenameError::PersistFailed => 1,
        }
    }
}

pub struct RenameFacts<'a> {
    pub current_name: &'a str,
    pub last_renamed_at: u32,
    pub level: u32,
    pub inventory: &'a Inventory,
    pub ledger: &'a Ledger,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenamePlan {
    pub new_name: String,
    pub new_ledger: Ledger,
    pub renamed_at: u32,
}

fn valid_name(name: &str) -> bool {
    let count = name.chars().count();
    (4..=14).contains(&count) && !name.chars().any(char::is_control) && name.trim() == name
}

pub fn evaluate(
    facts: &RenameFacts<'_>,
    request_type: u32,
    name: &str,
    now: u32,
) -> Result<RenamePlan, RenameError> {
    if request_type != 1 {
        return Err(RenameError::UnsupportedType);
    }
    if facts.level < MINIMUM_LEVEL {
        return Err(RenameError::LevelTooLow);
    }
    if facts.last_renamed_at.saturating_add(RENAME_COOLDOWN) > now {
        return Err(RenameError::Cooldown);
    }
    if name == facts.current_name {
        return Err(RenameError::SameName);
    }
    if !valid_name(name) {
        return Err(RenameError::InvalidName);
    }
    let costs = [Cost {
        kind: DropKind::Item,
        id: NAME_CHANGE_ITEM_ID,
        count: 1,
    }];
    let new_ledger = facts
        .inventory
        .spend(facts.ledger, &costs)
        .map_err(|error| match error {
            InventoryError::Insufficient { .. } => RenameError::InsufficientItem,
            _ => RenameError::Inventory,
        })?;
    Ok(RenamePlan {
        new_name: name.to_owned(),
        new_ledger,
        renamed_at: now,
    })
}

pub fn handle(
    frame: &Frame,
    facts: &RenameFacts<'_>,
    now: u32,
    persist: impl FnOnce(&str, &Ledger, u32) -> bool,
) -> Option<Frame> {
    if frame.marker != 0 || frame.packet_id != REQUEST_PACKET_ID {
        return None;
    }
    let wire = crate::wire::WireMessage::parse(&frame.payload)?;
    if !wire.fields.iter().any(|field| field.tag == 1)
        || !wire.fields.iter().any(|field| field.tag == 2)
    {
        return None;
    }
    let request = Cs11007::decode(frame.payload.as_slice()).ok()?;
    let result = match evaluate(facts, request.r#type, &request.name, now) {
        Ok(plan) if persist(&plan.new_name, &plan.new_ledger, plan.renamed_at) => 0,
        Ok(_) => u32::from(RenameError::PersistFailed),
        Err(error) => u32::from(error),
    };
    crate::protocol::reply(frame, RESPONSE_PACKET_ID, &Sc11008 { result })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn inventory(count: u64) -> Inventory {
        let count = u32::try_from(count).unwrap();
        let resources = shokaku_core::proto::Sc11003::default().encode_to_vec();
        let items = shokaku_core::proto::Sc15001 {
            item_list: if count == 0 {
                Vec::new()
            } else {
                vec![shokaku_core::proto::Iteminfo {
                    id: NAME_CHANGE_ITEM_ID,
                    count,
                }]
            },
            ..Default::default()
        }
        .encode_to_vec();
        Inventory::from_login(&resources, &items).unwrap()
    }

    fn facts<'a>(
        inventory: &'a Inventory,
        ledger: &'a Ledger,
        name: &'a str,
        last: u32,
        level: u32,
    ) -> RenameFacts<'a> {
        RenameFacts {
            current_name: name,
            last_renamed_at: last,
            level,
            inventory,
            ledger,
        }
    }

    fn request(request_type: u32, name: &str) -> Frame {
        crate::testkit::frame(
            REQUEST_PACKET_ID,
            0x1234,
            &Cs11007 {
                r#type: request_type,
                name: name.to_owned(),
            },
        )
    }

    fn result(frame: Frame) -> u32 {
        crate::testkit::decode_reply::<Sc11008>(&frame).result
    }

    #[test]
    fn evaluates_cost_boundaries_and_rename_rules() {
        let rich = inventory(1);
        let empty = inventory(0);
        let ledger = Ledger::default();
        let eligible = facts(&rich, &ledger, "OldName", 100, 25);
        let cases = [
            (
                "exactly one item",
                evaluate(&eligible, 1, "NewName", 100 + RENAME_COOLDOWN),
                true,
            ),
            (
                "item missing",
                evaluate(
                    &facts(&empty, &ledger, "OldName", 0, 25),
                    1,
                    "NewName",
                    RENAME_COOLDOWN,
                ),
                false,
            ),
            (
                "before cooldown",
                evaluate(&eligible, 1, "NewName", 100 + RENAME_COOLDOWN - 1),
                false,
            ),
            (
                "cooldown boundary",
                evaluate(&eligible, 1, "NewName", 100 + RENAME_COOLDOWN),
                true,
            ),
            (
                "three chars",
                evaluate(&eligible, 1, "Abc", 100 + RENAME_COOLDOWN),
                false,
            ),
            (
                "four chars",
                evaluate(&eligible, 1, "Abcd", 100 + RENAME_COOLDOWN),
                true,
            ),
            (
                "fourteen chars",
                evaluate(&eligible, 1, "Abcdefghijklmn", 100 + RENAME_COOLDOWN),
                true,
            ),
            (
                "fifteen chars",
                evaluate(&eligible, 1, "Abcdefghijklmno", 100 + RENAME_COOLDOWN),
                false,
            ),
            (
                "same name",
                evaluate(&eligible, 1, "OldName", 100 + RENAME_COOLDOWN),
                false,
            ),
            (
                "type two",
                evaluate(&eligible, 2, "NewName", 100 + RENAME_COOLDOWN),
                false,
            ),
            (
                "low level",
                evaluate(
                    &facts(&rich, &ledger, "OldName", 0, 24),
                    1,
                    "NewName",
                    RENAME_COOLDOWN,
                ),
                false,
            ),
            (
                "surrounding whitespace",
                evaluate(&eligible, 1, " NewName", 100 + RENAME_COOLDOWN),
                false,
            ),
            (
                "control character",
                evaluate(&eligible, 1, "New\nName", 100 + RENAME_COOLDOWN),
                false,
            ),
        ];
        for (label, outcome, expected_ok) in cases {
            assert_eq!(outcome.is_ok(), expected_ok, "{label}");
        }
    }

    #[test]
    fn maps_every_error_variant() {
        let cases = [
            RenameError::UnsupportedType,
            RenameError::LevelTooLow,
            RenameError::Cooldown,
            RenameError::InvalidName,
            RenameError::SameName,
            RenameError::InsufficientItem,
            RenameError::Inventory,
            RenameError::PersistFailed,
        ];
        for error in cases {
            assert_eq!(u32::from(error), 1);
        }
    }

    #[test]
    fn adapter_persists_name_ledger_and_cooldown_atomically() {
        let inv = inventory(1);
        let ledger = Ledger::default();
        let context = facts(&inv, &ledger, "OldName", 0, 25);
        let called = Cell::new(false);
        let response = handle(
            &request(1, "NewName"),
            &context,
            RENAME_COOLDOWN,
            |name, updated, at| {
                called.set(true);
                assert_eq!(name, "NewName");
                assert_eq!(updated.deltas.len(), 1);
                assert_eq!(updated.deltas[0].amount, -1);
                assert_eq!(at, RENAME_COOLDOWN);
                true
            },
        )
        .unwrap();
        assert!(called.get());
        assert_eq!(result(response), 0);
    }

    #[test]
    fn adapter_reports_rejections_and_persist_failure_without_mutating_input() {
        let inv = inventory(1);
        let ledger = Ledger::default();
        let context = facts(&inv, &ledger, "OldName", 0, 25);
        let called = Cell::new(false);
        let denied = handle(&request(2, "NewName"), &context, 50, |_, _, _| {
            called.set(true);
            true
        })
        .unwrap();
        assert_eq!(result(denied), u32::from(RenameError::UnsupportedType));
        assert!(!called.get());
        let failure = handle(
            &request(1, "NewName"),
            &context,
            RENAME_COOLDOWN,
            |_, _, _| false,
        )
        .unwrap();
        assert_eq!(result(failure), u32::from(RenameError::PersistFailed));
        assert!(ledger.deltas.is_empty());
        let before = handle(
            &request(1, "NewName"),
            &facts(&inventory(0), &ledger, "OldName", 0, 25),
            RENAME_COOLDOWN,
            |_, _, _| panic!(),
        )
        .unwrap();
        assert_eq!(result(before), u32::from(RenameError::InsufficientItem));
        assert!(ledger.deltas.is_empty());
    }

    #[test]
    fn malformed_missing_fields_and_wrong_headers_are_silent() {
        let inv = inventory(1);
        let ledger = Ledger::default();
        let context = facts(&inv, &ledger, "OldName", 0, 25);
        assert!(
            handle(
                &crate::testkit::payload_frame(REQUEST_PACKET_ID, 4, vec![0xff]),
                &context,
                10,
                |_, _, _| true
            )
            .is_none()
        );
        assert!(
            handle(
                &crate::testkit::payload_frame(REQUEST_PACKET_ID, 4, vec![]),
                &context,
                10,
                |_, _, _| true
            )
            .is_none()
        );
        let mut wrong = request(1, "NewName");
        wrong.marker = 1;
        assert!(handle(&wrong, &context, 10, |_, _, _| true).is_none());
        let response = handle(
            &request(1, "NewName"),
            &context,
            RENAME_COOLDOWN,
            |_, _, _| true,
        )
        .unwrap();
        assert_eq!(response.packet_index, 0x1234);
        assert_eq!(response.packet_id, RESPONSE_PACKET_ID);
    }
}
