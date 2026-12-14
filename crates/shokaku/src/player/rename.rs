use prost::Message;
use shokaku_core::proto::{Cs11007, Sc11008};

use crate::inventory::ledger::{Cost, DropKind, Inventory, InventoryError, Ledger};
use crate::protocol::Frame;

pub const REQUEST_PACKET_ID: u16 = 11_007;
pub const RESPONSE_PACKET_ID: u16 = 11_008;
pub const RENAME_COOLDOWN: u32 = 2_592_000;
pub const MINIMUM_LEVEL: u32 = 25;
pub const NAME_CHANGE_ITEM_ID: u32 = 15_009;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenameRules {
    pub minimum_level: u32,
    pub cooldown: u32,
    pub cost: Cost,
}

impl Default for RenameRules {
    fn default() -> Self {
        Self {
            minimum_level: MINIMUM_LEVEL,
            cooldown: RENAME_COOLDOWN,
            cost: Cost {
                kind: DropKind::Item,
                id: NAME_CHANGE_ITEM_ID,
                count: 1,
            },
        }
    }
}

impl RenameRules {
    pub fn from_gamedata(data: Option<&crate::player::gamedata::GameData>) -> Self {
        let Some(data) = data else {
            return Self::default();
        };
        Self::from_entries(
            data.gameset("player_name_change_lv_limit"),
            data.gameset("player_name_cold_time"),
            data.gameset("player_name_change_cost"),
        )
    }

    fn from_entries(
        level: Option<&crate::player::gamedata::GameSetEntry>,
        cooldown: Option<&crate::player::gamedata::GameSetEntry>,
        cost: Option<&crate::player::gamedata::GameSetEntry>,
    ) -> Self {
        let mut rules = Self::default();
        if let Some(value) = level.and_then(|v| u32::try_from(v.key_value).ok()) {
            rules.minimum_level = value;
        }
        if let Some(value) = cooldown.and_then(|v| u32::try_from(v.key_value).ok()) {
            rules.cooldown = value;
        }
        if let Some(values) = cost
            .and_then(|v| v.description.as_ref())
            .and_then(|v| v.as_array())
            && let [Some(kind), Some(id), Some(count)] =
                std::array::from_fn(|i| values.get(i).and_then(|v| v.as_u64()))
            && let (Ok(kind), Ok(id)) = (u32::try_from(kind), u32::try_from(id))
            && matches!(kind, 1 | 2)
            && count > 0
        {
            rules.cost = Cost {
                kind: DropKind::from_lua(kind),
                id,
                count,
            };
        }
        rules
    }
}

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

pub(crate) fn snapshot_cooldown_active(deadline: u32, now: u32) -> bool {
    deadline > now
}

pub(crate) fn valid_name(name: &str) -> bool {
    let count = name.chars().count();
    (4..=14).contains(&count) && !name.chars().any(|c| c.is_control() || c.is_whitespace())
}

pub(crate) fn clear_illegal_name_flag(payload: &[u8]) -> Option<Vec<u8>> {
    let player = shokaku_core::proto::Sc11003::decode(payload).ok()?;
    let mut message = crate::wire::WireMessage::parse(payload)?;
    message.fields.retain(|field| field.tag != 28);
    message.fields.extend(
        player
            .flag_list
            .into_iter()
            .filter(|flag| *flag != 1_000_010)
            .map(|flag| crate::wire::WireField {
                tag: 28,
                value: crate::wire::WireValue::Varint(u64::from(flag)),
            }),
    );
    Some(message.encode())
}

pub fn evaluate(
    facts: &RenameFacts<'_>,
    request_type: u32,
    name: &str,
    now: u32,
) -> Result<RenamePlan, RenameError> {
    evaluate_with_rules(facts, request_type, name, now, &RenameRules::default())
}

pub fn evaluate_with_rules(
    facts: &RenameFacts<'_>,
    request_type: u32,
    name: &str,
    now: u32,
    rules: &RenameRules,
) -> Result<RenamePlan, RenameError> {
    if request_type != 1 {
        return Err(RenameError::UnsupportedType);
    }
    if facts.level < rules.minimum_level {
        return Err(RenameError::LevelTooLow);
    }
    if facts.last_renamed_at != 0 && facts.last_renamed_at.saturating_add(rules.cooldown) > now {
        return Err(RenameError::Cooldown);
    }
    if name == facts.current_name {
        return Err(RenameError::SameName);
    }
    if !valid_name(name) {
        return Err(RenameError::InvalidName);
    }
    let new_ledger = facts
        .inventory
        .spend(facts.ledger, std::slice::from_ref(&rules.cost))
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

    #[test]
    fn snapshot_cooldown_uses_the_stored_deadline_directly() {
        assert!(super::snapshot_cooldown_active(100, 99));
        assert!(!super::snapshot_cooldown_active(100, 100));
        assert!(!super::snapshot_cooldown_active(0, 100));
    }

    #[test]
    fn configured_rename_rules_control_level_cooldown_and_cost() {
        use crate::player::gamedata::GameSetEntry;
        let level = GameSetEntry {
            key_value: 10,
            description: None,
        };
        let cooldown = GameSetEntry {
            key_value: 60,
            description: None,
        };
        let cost = GameSetEntry {
            key_value: 0,
            description: Some(serde_json::json!([2, 15009, 2])),
        };
        let rules = RenameRules::from_entries(Some(&level), Some(&cooldown), Some(&cost));
        let inventory = inventory(2);
        let ledger = Ledger::default();
        let eligible = facts(&inventory, &ledger, "OldName", 100, 10);
        assert_eq!(
            evaluate_with_rules(&eligible, 1, "NewName", 159, &rules),
            Err(RenameError::Cooldown)
        );
        let plan = evaluate_with_rules(&eligible, 1, "NewName", 160, &rules).unwrap();
        assert_eq!(plan.new_ledger.deltas[0].amount, -2);
        assert_eq!(
            evaluate_with_rules(
                &facts(&inventory, &ledger, "OldName", 0, 9),
                1,
                "NewName",
                160,
                &rules
            ),
            Err(RenameError::LevelTooLow)
        );
    }

    #[test]
    fn clears_illegal_name_from_packed_and_unpacked_flags() {
        let player = shokaku_core::proto::Sc11003 {
            flag_list: vec![42, 1_000_010],
            ..Default::default()
        };
        let mut wire = crate::wire::WireMessage::parse(&player.encode_to_vec()).unwrap();
        wire.fields.push(crate::wire::WireField {
            tag: 28,
            value: crate::wire::WireValue::LengthDelimited(vec![0xca, 0x84, 0x3d, 43]),
        });
        let result = clear_illegal_name_flag(&wire.encode()).unwrap();
        assert_eq!(
            shokaku_core::proto::Sc11003::decode(result.as_slice())
                .unwrap()
                .flag_list,
            vec![42, 43]
        );
    }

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
        Inventory::import_packets(&resources, &items).unwrap()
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
        crate::network::testkit::frame(
            REQUEST_PACKET_ID,
            0x1234,
            &Cs11007 {
                r#type: request_type,
                name: name.to_owned(),
            },
        )
    }

    fn result(frame: Frame) -> u32 {
        crate::network::testkit::decode_reply::<Sc11008>(&frame).result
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
                "internal whitespace",
                evaluate(&eligible, 1, "New Name", 100 + RENAME_COOLDOWN),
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
    fn first_rename_has_no_cooldown() {
        let inv = inventory(1);
        let ledger = Ledger::default();
        let context = facts(&inv, &ledger, "OldName", 0, 25);
        let plan = evaluate(&context, 1, "NewName", 1_000).unwrap();
        assert_eq!(plan.new_name, "NewName");
        assert_eq!(plan.renamed_at, 1_000);
        let next = facts(&inv, &plan.new_ledger, "NewName", plan.renamed_at, 25);
        assert_eq!(
            evaluate(&next, 1, "NextName", 1_001),
            Err(RenameError::Cooldown)
        );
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
                &crate::network::testkit::payload_frame(REQUEST_PACKET_ID, 4, vec![0xff]),
                &context,
                10,
                |_, _, _| true
            )
            .is_none()
        );
        assert!(
            handle(
                &crate::network::testkit::payload_frame(REQUEST_PACKET_ID, 4, vec![]),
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
