use crate::{
    player::document::Dorm3dState,
    wire::{WireField, WireMessage, WireValue},
};
use prost::Message;
use shokaku_core::proto::{ApartmentIns, ApartmentRoom, ApartmentShip};
use std::collections::BTreeMap;

const MAX_RECORDS: usize = 512;
const MAX_RECORD_BYTES: usize = 65_536;
const MAX_TOTAL_BYTES: usize = 262_144;

pub fn valid_state(state: &Dorm3dState) -> bool {
    let mut total = 0usize;
    for (records, kind) in [(&state.rooms, 0), (&state.ships, 1), (&state.ins, 2)] {
        if records.len() > MAX_RECORDS {
            return false;
        }
        for (id, bytes) in records {
            if *id == 0 || bytes.is_empty() || bytes.len() > MAX_RECORD_BYTES {
                return false;
            }
            total = match total.checked_add(bytes.len()) {
                Some(value) if value <= MAX_TOTAL_BYTES => value,
                _ => return false,
            };
            let record_id = match kind {
                0 => ApartmentRoom::decode(bytes.as_slice())
                    .ok()
                    .map(|value| value.id),
                1 => ApartmentShip::decode(bytes.as_slice())
                    .ok()
                    .map(|value| value.ship_group),
                _ => ApartmentIns::decode(bytes.as_slice())
                    .ok()
                    .map(|value| value.ship_group),
            };
            if record_id != Some(*id) {
                return false;
            }
        }
    }
    !(state.gifts.len() > MAX_RECORDS
        || state
            .gifts
            .iter()
            .any(|(id, counts)| *id == 0 || counts[0] > 1_000_000 || counts[1] > 1_000_000)
        || state.furniture.len() > MAX_RECORDS
        || state
            .furniture
            .iter()
            .any(|(id, count)| *id == 0 || *count > 1_000_000)
        || state.livingarea_covers.len() > MAX_RECORDS
        || state.livingarea_covers.contains(&0)
        || state
            .weekly_task
            .as_ref()
            .is_some_and(|task| task.id == 0 || task.progress > 100_000)
        || state.daily_vigor_used > 1_000_000)
}

pub fn project(payload: &[u8], state: &Dorm3dState) -> Option<Vec<u8>> {
    if !valid_state(state) {
        return None;
    }
    let mut message = WireMessage::parse(payload)?;
    replace_records(&mut message, 8, &state.rooms)?;
    replace_records(&mut message, 2, &state.ships)?;
    replace_records(&mut message, 9, &state.ins)?;
    if state.daily_vigor_day != 0 {
        message.set_varint(7, u64::from(state.daily_vigor_used));
    }
    if !state.furniture.is_empty() {
        let mut pending = state.furniture.clone();
        let mut fields = Vec::new();
        for field in message.fields.drain(..) {
            if field.tag != 6 {
                fields.push(field);
                continue;
            }
            let Some(bytes) = field.value.as_bytes() else {
                fields.push(field);
                continue;
            };
            let id = u32::try_from(WireMessage::parse(bytes)?.last_varint(1)?).ok()?;
            if let Some(count) = pending.remove(&id) {
                let mut furniture = WireMessage::parse(bytes)?;
                furniture.set_varint(2, u64::from(count));
                fields.push(WireField {
                    tag: 6,
                    value: WireValue::LengthDelimited(furniture.encode()),
                });
            } else {
                fields.push(field);
            }
        }
        for (id, count) in pending {
            let mut furniture = WireMessage::default();
            furniture.set_varint(1, u64::from(id));
            furniture.set_varint(2, u64::from(count));
            fields.push(WireField {
                tag: 6,
                value: WireValue::LengthDelimited(furniture.encode()),
            });
        }
        message.fields = fields;
    }
    if !state.gifts.is_empty() {
        let mut pending = state.gifts.clone();
        let mut fields = Vec::new();
        for field in message.fields.drain(..) {
            if field.tag != 1 {
                fields.push(field);
                continue;
            }
            let Some(bytes) = field.value.as_bytes() else {
                fields.push(field);
                continue;
            };
            let id = u32::try_from(WireMessage::parse(bytes)?.last_varint(1)?).ok()?;
            if let Some([number, used_number]) = pending.remove(&id) {
                let mut gift = WireMessage::parse(bytes)?;
                gift.set_varint(2, u64::from(number));
                gift.set_varint(3, u64::from(used_number));
                fields.push(WireField {
                    tag: 1,
                    value: WireValue::LengthDelimited(gift.encode()),
                });
            } else {
                fields.push(field);
            }
        }
        for (id, [number, used_number]) in pending {
            let mut gift = WireMessage::default();
            gift.set_varint(1, u64::from(id));
            gift.set_varint(2, u64::from(number));
            gift.set_varint(3, u64::from(used_number));
            fields.push(WireField {
                tag: 1,
                value: WireValue::LengthDelimited(gift.encode()),
            });
        }
        message.fields = fields;
    }
    Some(message.encode())
}

pub fn project_livingarea_cover(payload: &[u8], state: &Dorm3dState) -> Option<Vec<u8>> {
    if !valid_state(state) {
        return None;
    }
    if state.livingarea_covers.is_empty() {
        return Some(payload.to_vec());
    }
    let mut message = WireMessage::parse(payload)?;
    let mut cover_bytes = None;
    for field in &message.fields {
        if field.tag == 47 {
            cover_bytes = field.value.as_bytes().map(ToOwned::to_owned);
        }
    }
    let mut cover = WireMessage::parse(cover_bytes.as_deref()?)?;
    let mut ids = cover
        .repeated(2)
        .filter_map(|v| v.as_varint().and_then(|n| u32::try_from(n).ok()))
        .collect::<std::collections::BTreeSet<_>>();
    ids.extend(state.livingarea_covers.iter().copied());
    cover.fields.retain(|field| field.tag != 2);
    cover.fields.extend(ids.into_iter().map(|id| WireField {
        tag: 2,
        value: WireValue::Varint(u64::from(id)),
    }));
    for field in &mut message.fields {
        if field.tag == 47 {
            field.value = WireValue::LengthDelimited(cover.encode());
        }
    }
    Some(message.encode())
}

pub fn project_tasks(payload: &[u8], state: &Dorm3dState) -> Option<Vec<u8>> {
    if !valid_state(state) {
        return None;
    }
    let Some(task) = &state.weekly_task else {
        return Some(payload.to_vec());
    };
    let mut message = WireMessage::parse(payload)?;
    for field in &mut message.fields {
        if field.tag != 1 {
            continue;
        }
        let Some(bytes) = field.value.as_bytes() else {
            continue;
        };
        let mut info = WireMessage::parse(bytes)?;
        if info.varint(1) == Some(u64::from(task.id)) {
            info.set_varint(2, u64::from(task.progress));
            field.value = WireValue::LengthDelimited(info.encode());
        }
    }
    Some(message.encode())
}

fn replace_records(
    message: &mut WireMessage,
    tag: u32,
    replacements: &BTreeMap<u32, Vec<u8>>,
) -> Option<()> {
    if replacements.is_empty() {
        return Some(());
    }
    let mut pending = replacements.clone();
    let mut fields = Vec::with_capacity(message.fields.len() + replacements.len());
    for field in message.fields.drain(..) {
        if field.tag != tag {
            fields.push(field);
            continue;
        }
        let Some(bytes) = field.value.as_bytes() else {
            fields.push(field);
            continue;
        };
        let id = WireMessage::parse(bytes)?.last_varint(1)?;
        let id = u32::try_from(id).ok()?;
        if let Some(replacement) = pending.remove(&id) {
            fields.push(WireField {
                tag,
                value: WireValue::LengthDelimited(replacement),
            });
        } else {
            fields.push(field);
        }
    }
    fields.extend(pending.into_values().map(|bytes| WireField {
        tag,
        value: WireValue::LengthDelimited(bytes),
    }));
    message.fields = fields;
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_projects_room_ship_and_ins_overrides() {
        let room = ApartmentRoom {
            id: 3,
            ..Default::default()
        }
        .encode_to_vec();
        let ship = ApartmentShip {
            ship_group: 9,
            favor_lv: 1,
            favor_exp: 0,
            regular_trigger: vec![],
            daily_favor: 0,
            dialogues: vec![11],
            skins: vec![],
            cur_skin: 0,
            name: String::new(),
            name_cd: 0,
            visit_time: 0,
            hidden_info: vec![],
        }
        .encode_to_vec();
        let ins = ApartmentIns {
            ship_group: 9,
            care_flag: 0,
            cur_back: 0,
            cur_comm_id: 0,
            comm_list: vec![],
            phone_list: vec![],
            friend_list: vec![],
        }
        .encode_to_vec();
        let state = Dorm3dState {
            rooms: BTreeMap::from([(3, room)]),
            ships: BTreeMap::from([(9, ship)]),
            ins: BTreeMap::from([(9, ins)]),
            ..Default::default()
        };
        assert!(valid_state(&state));
        let payload = project(&[56, 1], &state).unwrap();
        let snapshot = shokaku_core::proto::Sc28000::decode(payload.as_slice()).unwrap();
        assert_eq!(
            snapshot
                .rooms
                .iter()
                .map(|room| room.id)
                .collect::<Vec<_>>(),
            [3]
        );
        assert_eq!(
            snapshot
                .ships
                .iter()
                .map(|ship| ship.ship_group)
                .collect::<Vec<_>>(),
            [9]
        );
        assert_eq!(
            snapshot
                .ins
                .iter()
                .map(|ins| ins.ship_group)
                .collect::<Vec<_>>(),
            [9]
        );
    }

    #[test]
    fn rejects_mismatched_and_oversized_overrides() {
        let state = Dorm3dState {
            rooms: BTreeMap::from([(
                4,
                ApartmentRoom {
                    id: 3,
                    ..Default::default()
                }
                .encode_to_vec(),
            )]),
            ..Default::default()
        };
        assert!(!valid_state(&state));
        let state = Dorm3dState {
            rooms: BTreeMap::from([(1, vec![0; MAX_RECORD_BYTES + 1])]),
            ..Default::default()
        };
        assert!(!valid_state(&state));
    }

    #[test]
    fn projects_weekly_task_progress_override() {
        let payload = shokaku_core::proto::Sc20001 {
            info: vec![shokaku_core::proto::Taskinfo {
                id: 7311,
                progress: 1,
                accept_time: 10,
                submit_time: 0,
            }],
        }
        .encode_to_vec();
        let state = Dorm3dState {
            weekly_task: Some(crate::player::document::Dorm3dWeeklyTask {
                id: 7311,
                progress: 2,
                last_day: 4,
                week: 1,
            }),
            ..Default::default()
        };
        let projected = project_tasks(&payload, &state).unwrap();
        let snapshot = shokaku_core::proto::Sc20001::decode(projected.as_slice()).unwrap();
        assert_eq!(snapshot.info[0].progress, 2);
    }

    #[test]
    fn saved_overrides_round_trip_in_player_document() {
        let state = Dorm3dState {
            rooms: BTreeMap::from([(
                3,
                ApartmentRoom {
                    id: 3,
                    ..Default::default()
                }
                .encode_to_vec(),
            )]),
            ..Default::default()
        };
        let document = crate::player::document::PlayerDocument {
            dorm3d: Some(state),
            ..Default::default()
        };
        let encoded = serde_json::to_vec(&document).unwrap();
        let decoded: crate::player::document::PlayerDocument =
            serde_json::from_slice(&encoded).unwrap();
        assert!(valid_state(decoded.dorm3d.as_ref().unwrap()));
        assert_eq!(decoded.dorm3d.unwrap().rooms.len(), 1);
    }
}
