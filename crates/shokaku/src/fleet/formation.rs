use crate::protocol::{Frame, encode_frame};
use prost::Message;
use std::collections::BTreeSet;

const MAX_SHIPS: usize = 6;
const EXERCISE_FLEET_ID: u32 = 101;
const MIN_NAME_CHARS: usize = 2;
const MAX_NAME_CHARS: usize = 24;

#[derive(Clone, PartialEq, Message)]
struct UpdateRequest {
    #[prost(uint32, optional, tag = "1")]
    fleet_id: Option<u32>,
    #[prost(uint32, repeated, tag = "2")]
    ship_list: Vec<u32>,
}

#[derive(Clone, PartialEq, Message)]
struct RenameRequest {
    #[prost(uint32, optional, tag = "1")]
    fleet_id: Option<u32>,
    #[prost(string, optional, tag = "2")]
    name: Option<String>,
}

#[derive(Clone, Copy)]
struct Field {
    tag: u32,
    wire: u8,
    value: u64,
    start: usize,
    end: usize,
    data_start: usize,
    data_end: usize,
}

fn varint(input: &[u8], position: &mut usize) -> Option<u64> {
    let mut value = 0u64;
    for shift in (0..=63).step_by(7) {
        let byte = *input.get(*position)?;
        *position += 1;
        if shift == 63 && byte > 1 {
            return None;
        }
        value |= u64::from(byte & 127) << shift;
        if byte & 128 == 0 {
            return Some(value);
        }
    }
    None
}

fn fields(input: &[u8]) -> Option<Vec<Field>> {
    let mut result = Vec::new();
    let mut position = 0;
    while position < input.len() {
        let start = position;
        let key = varint(input, &mut position)?;
        let tag = u32::try_from(key >> 3).ok()?;
        let wire = (key & 7) as u8;
        if tag == 0 || tag > 0x1fff_ffff {
            return None;
        }
        let (value, data_start, data_end) = match wire {
            0 => (varint(input, &mut position)?, position, position),
            1 => {
                let end = position.checked_add(8)?;
                if end > input.len() {
                    return None;
                }
                position = end;
                (0, start, end)
            }
            2 => {
                let len = usize::try_from(varint(input, &mut position)?).ok()?;
                let data_start = position;
                let end = position.checked_add(len)?;
                if end > input.len() {
                    return None;
                }
                position = end;
                (0, data_start, end)
            }
            5 => {
                let end = position.checked_add(4)?;
                if end > input.len() {
                    return None;
                }
                position = end;
                (0, start, end)
            }
            _ => return None,
        };
        result.push(Field {
            tag,
            wire,
            value,
            start,
            end: position,
            data_start,
            data_end,
        });
    }
    Some(result)
}

fn put_varint(mut value: u64, output: &mut Vec<u8>) {
    while value >= 128 {
        output.push(value as u8 | 128);
        value >>= 7;
    }
    output.push(value as u8);
}

fn put_bytes(tag: u32, value: &[u8], output: &mut Vec<u8>) {
    put_varint(u64::from(tag) << 3 | 2, output);
    put_varint(value.len() as u64, output);
    output.extend_from_slice(value);
}

fn put_u32(tag: u32, value: u32, output: &mut Vec<u8>) {
    put_varint(u64::from(tag) << 3, output);
    put_varint(u64::from(value), output);
}

fn group_id(group: &[u8]) -> Option<u32> {
    fields(group)?
        .into_iter()
        .filter(|field| field.tag == 1 && field.wire == 0)
        .map(|field| u32::try_from(field.value).ok())
        .next_back()
        .flatten()
}

fn group_ships(group: &[u8]) -> Option<Vec<u32>> {
    let mut ships = Vec::new();
    for field in fields(group)?.into_iter().filter(|field| field.tag == 3) {
        match field.wire {
            0 => ships.push(u32::try_from(field.value).ok()?),
            2 => {
                let packed = &group[field.data_start..field.data_end];
                let mut position = 0;
                while position < packed.len() {
                    ships.push(u32::try_from(varint(packed, &mut position)?).ok()?);
                }
            }
            _ => {}
        }
    }
    Some(ships)
}

pub fn contains_ship(groups: &[Vec<u8>], ship_id: u32) -> Option<bool> {
    for group in groups {
        if group_ships(group)?.contains(&ship_id) {
            return Some(true);
        }
    }
    Some(false)
}

pub(crate) fn ships_in_group(groups: &[Vec<u8>], id: u32) -> Option<Vec<u32>> {
    group_ships(groups.iter().find(|group| group_id(group) == Some(id))?)
}

fn rewrite_group(group: &[u8], ships: Option<&[u32]>, name: Option<&str>) -> Option<Vec<u8>> {
    let original = fields(group)?;
    let mut output = Vec::with_capacity(group.len() + ships.map_or(0, |ships| ships.len() * 3));
    let mut list_written = false;
    let mut name_written = false;
    for field in original {
        if field.tag == 3 && matches!(field.wire, 0 | 2) {
            if let Some(ships) = ships {
                if !list_written {
                    if field.wire == 2 && !ships.is_empty() {
                        let mut packed = Vec::new();
                        for ship in ships {
                            put_varint(u64::from(*ship), &mut packed);
                        }
                        put_bytes(3, &packed, &mut output);
                    } else if field.wire == 0 {
                        for ship in ships {
                            put_u32(3, *ship, &mut output);
                        }
                    }
                    list_written = true;
                }
            } else {
                output.extend_from_slice(&group[field.start..field.end]);
            }
        } else if field.tag == 2 && field.wire == 2 && name.is_some() {
            if !name_written {
                put_bytes(2, name.unwrap().as_bytes(), &mut output);
                name_written = true;
            }
        } else {
            output.extend_from_slice(&group[field.start..field.end]);
        }
    }
    if !list_written && let Some(ships) = ships {
        for ship in ships {
            put_u32(3, *ship, &mut output);
        }
    }
    if let Some(name) = name.filter(|_| !name_written) {
        put_bytes(2, name.as_bytes(), &mut output);
    }
    Some(output)
}

fn response(packet_id: u16, packet_index: u16, result: u32) -> Frame {
    let mut payload = Vec::new();
    put_u32(1, result, &mut payload);
    Frame {
        marker: 0,
        packet_id,
        packet_index,
        payload,
    }
}

fn valid_name(name: &str) -> bool {
    let count = name.chars().count();
    (MIN_NAME_CHARS..=MAX_NAME_CHARS).contains(&count)
        && !name.trim().is_empty()
        && !name.chars().any(char::is_control)
}

pub fn update(
    frame: &Frame,
    groups: &[Vec<u8>],
    owned: &BTreeSet<u32>,
    persist: impl FnOnce(Vec<Vec<u8>>) -> bool,
) -> Option<Vec<u8>> {
    if frame.packet_id != 12102 || frame.marker != 0 {
        return None;
    }
    let request = UpdateRequest::decode(frame.payload.as_slice()).ok()?;
    let fleet_id = request.fleet_id?;
    let group_index = groups
        .iter()
        .position(|group| group_id(group) == Some(fleet_id));
    if group_index.is_none() && fleet_id != EXERCISE_FLEET_ID {
        return encode_frame(
            12103,
            frame.packet_index,
            &response(12103, frame.packet_index, 1).payload,
        );
    }
    let unique: BTreeSet<_> = request.ship_list.iter().copied().collect();
    if request.ship_list.len() > MAX_SHIPS
        || unique.len() != request.ship_list.len()
        || request
            .ship_list
            .iter()
            .any(|id| *id == 0 || !owned.contains(id))
    {
        return encode_frame(
            12103,
            frame.packet_index,
            &response(12103, frame.packet_index, 1).payload,
        );
    }
    let mut updated = groups.to_vec();
    let updated_group = if let Some(index) = group_index {
        let group = rewrite_group(&groups[index], Some(&request.ship_list), None)?;
        updated[index] = group.clone();
        group
    } else {
        let mut group = Vec::new();
        put_u32(1, fleet_id, &mut group);
        put_bytes(2, b"", &mut group);
        for ship in request.ship_list {
            put_u32(3, ship, &mut group);
        }
        updated.push(group.clone());
        group
    };
    let ack = response(12103, frame.packet_index, 0);
    let push = push(frame.packet_index, &updated_group);
    let mut encoded = encode_frame(12103, frame.packet_index, &ack.payload)?;
    let Some(encoded_push) = encode_frame(12106, frame.packet_index, &push.payload) else {
        return encode_frame(
            12103,
            frame.packet_index,
            &response(12103, frame.packet_index, 1).payload,
        );
    };
    if persist(updated) {
        encoded.extend(encoded_push);
        Some(encoded)
    } else {
        encode_frame(
            12103,
            frame.packet_index,
            &response(12103, frame.packet_index, 1).payload,
        )
    }
}

pub fn rename(
    frame: &Frame,
    groups: &[Vec<u8>],
    persist: impl FnOnce(Vec<Vec<u8>>) -> bool,
) -> Option<Vec<u8>> {
    if frame.packet_id != 12104 || frame.marker != 0 {
        return None;
    }
    let request = RenameRequest::decode(frame.payload.as_slice()).ok()?;
    let fleet_id = request.fleet_id?;
    let name = request.name.as_deref()?;
    if !valid_name(name) {
        return encode_frame(
            12105,
            frame.packet_index,
            &response(12105, frame.packet_index, 1).payload,
        );
    }
    let group_index = groups
        .iter()
        .position(|group| group_id(group) == Some(fleet_id));
    let Some(group_index) = group_index else {
        return encode_frame(
            12105,
            frame.packet_index,
            &response(12105, frame.packet_index, 1).payload,
        );
    };
    let updated_group = rewrite_group(&groups[group_index], None, Some(name))?;
    let mut updated = groups.to_vec();
    updated[group_index] = updated_group.clone();
    let ack = response(12105, frame.packet_index, 0);
    let push = push(frame.packet_index, &updated_group);
    let mut encoded = encode_frame(12105, frame.packet_index, &ack.payload)?;
    let Some(encoded_push) = encode_frame(12106, frame.packet_index, &push.payload) else {
        return encode_frame(
            12105,
            frame.packet_index,
            &response(12105, frame.packet_index, 1).payload,
        );
    };
    if persist(updated) {
        encoded.extend(encoded_push);
        Some(encoded)
    } else {
        encode_frame(
            12105,
            frame.packet_index,
            &response(12105, frame.packet_index, 2).payload,
        )
    }
}

pub fn push(packet_index: u16, group: &[u8]) -> Frame {
    let mut payload = Vec::new();
    put_bytes(1, group, &mut payload);
    Frame {
        marker: 0,
        packet_id: 12106,
        packet_index,
        payload,
    }
}

pub fn successful(frame: &Frame) -> bool {
    if !matches!(frame.packet_id, 12103 | 12105) {
        return false;
    }
    fields(&frame.payload).is_some_and(|fields| {
        fields
            .into_iter()
            .filter(|field| field.tag == 1 && field.wire == 0)
            .map(|field| field.value)
            .next_back()
            == Some(0)
    })
}

pub fn groups_from_snapshot(payload: &[u8]) -> Option<Vec<Vec<u8>>> {
    fields(payload)?
        .into_iter()
        .filter(|field| field.tag == 1 && field.wire == 2)
        .map(|field| {
            let group = &payload[field.data_start..field.data_end];
            group_id(group)?;
            group_ships(group)?;
            Some(group.to_vec())
        })
        .collect()
}

pub fn snapshot_payload(payload: &[u8], groups: &[Vec<u8>]) -> Option<Vec<u8>> {
    let mut output = Vec::with_capacity(payload.len());
    for field in fields(payload)? {
        if field.tag != 1 || field.wire != 2 {
            output.extend_from_slice(&payload[field.start..field.end]);
        }
    }
    for group in groups {
        put_bytes(1, group, &mut output);
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::read_frame;

    fn frames(mut bytes: &[u8]) -> Vec<Frame> {
        let mut result = Vec::new();
        while let Some(frame) = read_frame(&mut bytes).unwrap() {
            result.push(frame);
        }
        result
    }

    fn result_code(frame: &Frame) -> u64 {
        fields(&frame.payload)
            .unwrap()
            .into_iter()
            .find(|field| field.tag == 1 && field.wire == 0)
            .unwrap()
            .value
    }

    fn group(id: u32, ships: &[u32], packed: bool) -> Vec<u8> {
        let mut result = Vec::new();
        put_u32(1, id, &mut result);
        put_bytes(2, b"Fleet 1", &mut result);
        if packed {
            let mut values = Vec::new();
            for ship in ships {
                put_varint(u64::from(*ship), &mut values);
            }
            put_bytes(3, &values, &mut result);
        } else {
            for ship in ships {
                put_u32(3, *ship, &mut result);
            }
        }
        put_u32(4, id + 100, &mut result);
        put_u32(90, 1234, &mut result);
        result
    }

    fn update_frame(ship_list: &[u32], packed: bool) -> Frame {
        let mut payload = Vec::new();
        put_u32(1, 1, &mut payload);
        if packed {
            let mut values = Vec::new();
            for ship in ship_list {
                put_varint(u64::from(*ship), &mut values);
            }
            put_bytes(2, &values, &mut payload);
        } else {
            for ship in ship_list {
                put_u32(2, *ship, &mut payload);
            }
        }
        Frame {
            marker: 0,
            packet_id: 12102,
            packet_index: 1,
            payload,
        }
    }

    fn raw_fields(group: &[u8], tag: u32) -> Vec<Vec<u8>> {
        fields(group)
            .unwrap()
            .into_iter()
            .filter(|field| field.tag == tag)
            .map(|field| group[field.start..field.end].to_vec())
            .collect()
    }

    #[test]
    fn exercise_fleet_save_creates_missing_imported_group() {
        let request = Frame {
            marker: 0,
            packet_id: 12102,
            packet_index: 1,
            payload: UpdateRequest {
                fleet_id: Some(EXERCISE_FLEET_ID),
                ship_list: vec![172, 460],
            }
            .encode_to_vec(),
        };
        let groups = vec![group(1, &[172], false)];
        let mut saved = Vec::new();
        let bytes = update(&request, &groups, &BTreeSet::from([172, 460]), |value| {
            saved = value;
            true
        })
        .unwrap();
        let output = frames(&bytes);
        assert_eq!(output[0].packet_id, 12103);
        assert_eq!(result_code(&output[0]), 0);
        assert_eq!(output[1].packet_id, 12106);
        assert_eq!(saved[0], groups[0]);
        let pushed = groups_from_snapshot(&output[1].payload).unwrap();
        assert_eq!(pushed, saved[1..]);
        assert_eq!(group_id(&saved[1]), Some(EXERCISE_FLEET_ID));
        assert_eq!(raw_fields(&saved[1], 2), [vec![0x12, 0]]);
        assert_eq!(group_ships(&saved[1]), Some(vec![172, 460]));
    }

    #[test]
    fn packed_update_and_name_push_change_only_target_and_preserve_fields() {
        let original = vec![group(1, &[101], true), group(2, &[202], false)];
        let owned = BTreeSet::from([101, 202, 303]);
        let mut saved = None;
        let bytes = update(
            &update_frame(&[303, 101], true),
            &original,
            &owned,
            |value| {
                saved = Some(value);
                true
            },
        )
        .unwrap();
        let output = frames(&bytes);
        assert_eq!(output.len(), 2);
        assert_eq!(output[0].packet_id, 12103);
        assert_eq!(result_code(&output[0]), 0);
        assert_eq!(output[1].packet_id, 12106);
        let pushed = groups_from_snapshot(&output[1].payload).unwrap();
        assert_eq!(pushed.len(), 1);
        assert_eq!(group_id(&pushed[0]), Some(1));
        assert_eq!(group_ships(&pushed[0]), Some(vec![303, 101]));
        let saved = saved.unwrap();
        assert_eq!(saved[1], original[1]);

        let ships_before = raw_fields(&saved[0], 3);
        let commanders_before = raw_fields(&saved[0], 4);
        let mut payload = Vec::new();
        put_u32(1, 1, &mut payload);
        put_bytes(2, b"New Fleet", &mut payload);
        let request = Frame {
            marker: 0,
            packet_id: 12104,
            packet_index: 2,
            payload,
        };
        let mut renamed = None;
        let bytes = rename(&request, &saved, |value| {
            renamed = Some(value);
            true
        })
        .unwrap();
        let output = frames(&bytes);
        assert_eq!(output.len(), 2);
        assert_eq!(output[0].packet_id, 12105);
        assert_eq!(result_code(&output[0]), 0);
        assert_eq!(output[1].packet_id, 12106);
        let pushed = groups_from_snapshot(&output[1].payload).unwrap();
        assert_eq!(pushed.len(), 1);
        assert_eq!(group_id(&pushed[0]), Some(1));
        assert_eq!(raw_fields(&pushed[0], 3), ships_before);
        assert_eq!(raw_fields(&pushed[0], 4), commanders_before);
        assert_eq!(renamed.as_ref().unwrap()[1], saved[1]);
        assert_eq!(raw_fields(&renamed.unwrap()[0], 3), ships_before);
    }

    #[test]
    fn unpacked_empty_update_clears_only_target_fleet() {
        let original = vec![group(1, &[101], false), group(2, &[202], true)];
        let owned = BTreeSet::from([101, 202]);
        let mut saved = None;
        let bytes = update(&update_frame(&[], false), &original, &owned, |value| {
            saved = Some(value);
            true
        })
        .unwrap();
        let output = frames(&bytes);
        assert_eq!(output.len(), 2);
        let pushed = groups_from_snapshot(&output[1].payload).unwrap();
        assert_eq!(pushed.len(), 1);
        assert_eq!(group_ships(&pushed[0]), Some(vec![]));
        assert_eq!(saved.as_ref().unwrap()[1], original[1]);
    }

    #[test]
    fn invalid_and_malformed_updates_do_not_persist() {
        let groups = vec![group(1, &[101], false)];
        let owned = BTreeSet::from([101]);
        for ships in [&[999][..], &[101, 101][..]] {
            let mut called = false;
            let bytes = update(&update_frame(ships, false), &groups, &owned, |_| {
                called = true;
                true
            })
            .unwrap();
            assert_eq!(result_code(&frames(&bytes)[0]), 1);
            assert!(!called);
        }
        let mut malformed = update_frame(&[101], false);
        malformed.payload = vec![0x12, 0x80];
        assert!(update(&malformed, &groups, &owned, |_| true).is_none());
    }

    #[test]
    fn rename_validation_and_persistence_errors_use_expected_codes() {
        let groups = vec![group(1, &[101], true)];
        let mut payload = Vec::new();
        put_u32(1, 1, &mut payload);
        put_bytes(2, b"", &mut payload);
        let request = Frame {
            marker: 0,
            packet_id: 12104,
            packet_index: 2,
            payload,
        };
        let mut called = false;
        let bytes = rename(&request, &groups, |_| {
            called = true;
            true
        })
        .unwrap();
        assert_eq!(result_code(&frames(&bytes)[0]), 1);
        assert!(!called);

        let owned = BTreeSet::from([101]);
        let bytes = update(&update_frame(&[101], false), &groups, &owned, |_| false).unwrap();
        assert_eq!(result_code(&frames(&bytes)[0]), 1);

        let mut payload = Vec::new();
        put_u32(1, 1, &mut payload);
        put_bytes(2, b"Fleet 2", &mut payload);
        let request = Frame {
            marker: 0,
            packet_id: 12104,
            packet_index: 3,
            payload,
        };
        let bytes = rename(&request, &groups, |_| false).unwrap();
        assert_eq!(result_code(&frames(&bytes)[0]), 2);
    }

    #[test]
    fn oversized_push_is_rejected_before_persistence() {
        let mut large = group(1, &[101], false);
        put_bytes(91, &vec![0; 65_530], &mut large);
        let owned = BTreeSet::from([101]);
        let mut called = false;
        let bytes = update(&update_frame(&[101], false), &[large], &owned, |_| {
            called = true;
            true
        })
        .unwrap();
        assert_eq!(result_code(&frames(&bytes)[0]), 1);
        assert!(!called);
    }
}
