use crate::login::Region;
use crate::protocol::{Frame, encode_frame, read_frame};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Cursor, ErrorKind, Read};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const LIMIT: u64 = 4 * 1024 * 1024;
const IDS: &[u16] = &[
    11000, 11003, 22300, 11015, 63315, 11752, 22001, 26120, 25001, 17001, 12024, 12001, 12010,
    12101, 12201, 63000, 63100, 64000, 13001, 13002, 13201, 16200, 33114, 13000, 14001, 14101,
    15001, 20001, 20101, 11200, 20201, 20202, 20203, 20204, 19001, 28000, 12031, 30001, 30101,
    50000, 11210, 11300, 11002,
];

pub struct Snapshot {
    id: u32,
    frames: Vec<Frame>,
    owned_ship_ids: BTreeSet<u32>,
}

fn invalid() -> io::Error {
    io::Error::new(ErrorKind::InvalidData, "invalid login snapshot")
}

fn varint(data: &[u8], pos: &mut usize) -> Option<u64> {
    let mut value = 0u64;
    for shift in (0..=63).step_by(7) {
        let byte = *data.get(*pos)?;
        *pos += 1;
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

type Field = (u32, u8, u64, usize, usize);

fn fields(data: &[u8]) -> Option<Vec<Field>> {
    let mut result = Vec::new();
    let mut pos = 0;
    while pos < data.len() {
        let start = pos;
        let key = varint(data, &mut pos)?;
        let tag = u32::try_from(key >> 3).ok()?;
        if tag == 0 || tag > 0x1fff_ffff {
            return None;
        }
        let wire = (key & 7) as u8;
        let value = match wire {
            0 => varint(data, &mut pos)?,
            1 => {
                pos = pos.checked_add(8)?;
                0
            }
            2 => {
                let len = usize::try_from(varint(data, &mut pos)?).ok()?;
                pos = pos.checked_add(len)?;
                0
            }
            5 => {
                pos = pos.checked_add(4)?;
                0
            }
            _ => return None,
        };
        if pos > data.len() {
            return None;
        }
        result.push((tag, wire, value, start, pos));
    }
    Some(result)
}

fn value(data: &[u8], tag: u32) -> Option<u64> {
    fields(data)?
        .into_iter()
        .filter(|f| f.0 == tag && f.1 == 0)
        .map(|f| f.2)
        .next_back()
}

fn put_varint(mut value: u64, out: &mut Vec<u8>) {
    while value >= 128 {
        out.push((value as u8) | 128);
        value >>= 7;
    }
    out.push(value as u8);
}

fn update_ship_locks(payload: &[u8], locks: &BTreeMap<u32, bool>) -> Option<Vec<u8>> {
    let mut output = Vec::with_capacity(payload.len());
    for (tag, wire, _, start, end) in fields(payload)? {
        if tag != 1 || wire != 2 {
            output.extend_from_slice(&payload[start..end]);
            continue;
        }
        let mut pos = start;
        let key = varint(payload, &mut pos)?;
        let len = usize::try_from(varint(payload, &mut pos)?).ok()?;
        let ship_end = pos.checked_add(len)?;
        if key >> 3 != 1 || key & 7 != 2 || ship_end != end {
            return None;
        }
        let ship = &payload[pos..ship_end];
        let ship_fields = fields(ship)?;
        let ship_id = ship_fields
            .iter()
            .rev()
            .find(|field| field.0 == 1 && field.1 == 0)
            .and_then(|field| u32::try_from(field.2).ok());
        let Some(locked) = ship_id.and_then(|ship_id| locks.get(&ship_id)) else {
            output.extend_from_slice(&payload[start..end]);
            continue;
        };
        let mut updated_ship = Vec::with_capacity(ship.len());
        let mut found = false;
        for (inner_tag, inner_wire, _, inner_start, inner_end) in ship_fields {
            if inner_tag == 8 && inner_wire == 0 {
                updated_ship.push(64);
                put_varint(u64::from(*locked), &mut updated_ship);
                found = true;
            } else {
                updated_ship.extend_from_slice(&ship[inner_start..inner_end]);
            }
        }
        if !found {
            updated_ship.push(64);
            put_varint(u64::from(*locked), &mut updated_ship);
        }
        output.push(10);
        put_varint(updated_ship.len() as u64, &mut output);
        output.extend_from_slice(&updated_ship);
    }
    Some(output)
}

impl Snapshot {
    pub fn load(path: impl AsRef<Path>, region: Region, id: u32) -> io::Result<Self> {
        let expected_monday = match region {
            Region::Jp => Some(1606057200u64),
            Region::En => Some(1606114800u64),
            Region::Cn => Some(1606060800u64),
            Region::Kr | Region::Tw => None,
        };
        let mut bytes = Vec::new();
        File::open(path)?.take(LIMIT + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > LIMIT {
            return Err(invalid());
        }
        let mut reader = Cursor::new(bytes);
        let mut frames = Vec::new();
        let mut next = 0;
        let mut ships = 0usize;
        let mut ship_count = None;
        let mut owned_ship_ids = BTreeSet::new();
        while let Some(frame) = read_frame(&mut reader)? {
            if frame.marker != 0 {
                return Err(invalid());
            }
            if next > 0 && IDS[next - 1] == 12010 && frame.packet_id == 12010 {
            } else {
                if IDS.get(next) != Some(&frame.packet_id) {
                    return Err(invalid());
                }
                next += 1;
            }
            if frame.packet_id == 11003
                && (value(&frame.payload, 1) != Some(u64::from(id))
                    || value(&frame.payload, 3)
                        .and_then(|level| u32::try_from(level).ok())
                        .is_none())
            {
                return Err(invalid());
            }
            if frame.packet_id == 12001 || frame.packet_id == 12010 {
                let ship_fields = fields(&frame.payload).ok_or_else(invalid)?;
                ships = ships
                    .checked_add(ship_fields.iter().filter(|f| f.0 == 1 && f.1 == 2).count())
                    .ok_or_else(invalid)?;
                for (_, wire, _, start, end) in
                    ship_fields.into_iter().filter(|f| f.0 == 1 && f.1 == 2)
                {
                    let mut pos = start;
                    let key = varint(&frame.payload, &mut pos).ok_or_else(invalid)?;
                    let len =
                        usize::try_from(varint(&frame.payload, &mut pos).ok_or_else(invalid)?)
                            .map_err(|_| invalid())?;
                    if key >> 3 != 1 || wire != 2 || pos.checked_add(len) != Some(end) {
                        return Err(invalid());
                    }
                    let ship_id = value(&frame.payload[pos..end], 1)
                        .and_then(|value| u32::try_from(value).ok())
                        .filter(|value| *value != 0)
                        .ok_or_else(invalid)?;
                    owned_ship_ids.insert(ship_id);
                }
            }
            if frame.packet_id == 11002 {
                let timestamp = value(&frame.payload, 1)
                    .filter(|v| *v != 0 && *v <= u64::from(u32::MAX))
                    .ok_or_else(invalid)?;
                let monday = value(&frame.payload, 2)
                    .filter(|v| *v != 0 && *v <= u64::from(u32::MAX))
                    .ok_or_else(invalid)?;
                if expected_monday.is_some_and(|expected| expected != monday) || monday > timestamp
                {
                    return Err(invalid());
                }
                ship_count = value(&frame.payload, 3);
            }
            if frame.packet_id == 11000 && value(&frame.payload, 1).is_none() {
                return Err(invalid());
            }
            frames.push(frame);
        }
        if next != IDS.len() || ship_count != Some(ships as u64) {
            return Err(invalid());
        }
        Ok(Self {
            id,
            frames,
            owned_ship_ids,
        })
    }

    pub fn respond(&self, id: u32, request: &Frame) -> Option<Vec<u8>> {
        self.respond_with_ship_locks(id, request, &BTreeMap::new())
    }

    pub fn respond_with_ship_locks(
        &self,
        id: u32,
        request: &Frame,
        locks: &BTreeMap<u32, bool>,
    ) -> Option<Vec<u8>> {
        self.respond_with_fleet_state(id, request, locks, None)
    }

    pub fn respond_with_fleet_state(
        &self,
        id: u32,
        request: &Frame,
        locks: &BTreeMap<u32, bool>,
        fleet_groups: Option<&[Vec<u8>]>,
    ) -> Option<Vec<u8>> {
        if self.id != id
            || request.packet_id != 11001
            || request.marker != 0
            || value(&request.payload, 1).is_none()
        {
            return None;
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
        let mut output = Vec::new();
        for frame in &self.frames {
            let mut payload = frame.payload.clone();
            if frame.packet_id == 11000 || frame.packet_id == 11002 {
                let mut updated = Vec::new();
                for (tag, wire, _, start, end) in fields(&payload)? {
                    if tag == 1 && wire == 0 {
                        updated.push(8);
                        put_varint(now, &mut updated);
                    } else {
                        updated.extend_from_slice(&payload[start..end]);
                    }
                }
                payload = updated;
            }
            if matches!(frame.packet_id, 12001 | 12010) && !locks.is_empty() {
                payload = update_ship_locks(&payload, locks)?;
            }
            if frame.packet_id == 12101
                && let Some(groups) = fleet_groups
            {
                payload = crate::fleet::snapshot_payload(&payload, groups)?;
            }
            output.extend(encode_frame(
                frame.packet_id,
                request.packet_index,
                &payload,
            )?);
        }
        Some(output)
    }

    pub fn authenticated_profile(
        &self,
        account_id: u32,
    ) -> Option<crate::player::commander_lookup::AuthenticatedProfile> {
        if self.id != account_id {
            return None;
        }
        let commander = self.frames.iter().find(|frame| frame.packet_id == 11003)?;
        Some(crate::player::commander_lookup::AuthenticatedProfile {
            account_id,
            commander_id: u32::try_from(value(&commander.payload, 1)?).ok()?,
            level: u32::try_from(value(&commander.payload, 3)?).ok()?,
        })
    }

    pub fn owned_ship_ids(&self) -> &BTreeSet<u32> {
        &self.owned_ship_ids
    }

    pub fn fleet_groups(&self) -> Option<Vec<Vec<u8>>> {
        let frame = self.frames.iter().find(|frame| frame.packet_id == 12101)?;
        crate::fleet::groups_from_snapshot(&frame.payload)
    }
}

#[cfg(test)]
mod ship_lock_tests {
    use super::*;

    fn ship(id: u32, locked: u32, extra: u32) -> Vec<u8> {
        let mut out = Vec::new();
        put_varint(8, &mut out);
        put_varint(u64::from(id), &mut out);
        put_varint(16, &mut out);
        put_varint(u64::from(extra), &mut out);
        put_varint(64, &mut out);
        put_varint(u64::from(locked), &mut out);
        out
    }

    fn repeated_ships(ships: &[Vec<u8>]) -> Vec<u8> {
        let mut out = Vec::new();
        for ship in ships {
            out.push(10);
            put_varint(ship.len() as u64, &mut out);
            out.extend_from_slice(ship);
        }
        out
    }

    #[test]
    fn updates_only_target_ship_and_keeps_repeated_order() {
        let original_ships = vec![ship(101, 0, 7), ship(202, 1, 8), ship(303, 0, 9)];
        let source = repeated_ships(&original_ships);
        let source_before = source.clone();
        let updated =
            update_ship_locks(&source, &BTreeMap::from([(202, false), (303, true)])).unwrap();

        assert_eq!(source, source_before);
        let parsed = fields(&updated).unwrap();
        let ids: Vec<u32> = parsed
            .iter()
            .filter(|field| field.0 == 1 && field.1 == 2)
            .map(|field| {
                let mut pos = field.3;
                let _ = varint(&updated, &mut pos).unwrap();
                let len = varint(&updated, &mut pos).unwrap() as usize;
                value(&updated[pos..pos + len], 1).unwrap() as u32
            })
            .collect();
        assert_eq!(ids, [101, 202, 303]);

        let mut inner = Vec::new();
        for field in parsed.iter().filter(|field| field.0 == 1 && field.1 == 2) {
            let mut pos = field.3;
            let _ = varint(&updated, &mut pos).unwrap();
            let len = varint(&updated, &mut pos).unwrap() as usize;
            inner.push(updated[pos..pos + len].to_vec());
        }
        assert_eq!(inner[0], original_ships[0]);
        assert_eq!(value(&inner[1], 8), Some(0));
        assert_eq!(value(&inner[2], 8), Some(1));
        assert_eq!(value(&inner[1], 2), Some(8));
        assert_eq!(value(&inner[2], 2), Some(9));
    }
}
