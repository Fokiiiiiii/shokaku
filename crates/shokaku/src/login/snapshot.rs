use crate::login::Region;
use crate::protocol::{Frame, read_frame};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Cursor, ErrorKind, Read};
use std::path::Path;

const LIMIT: u64 = 4 * 1024 * 1024;
pub(super) const IDS: &[u16] = &[
    11000, 11003, 22300, 11015, 63315, 11752, 22001, 26120, 25001, 17001, 12024, 12001, 12010,
    12101, 12201, 63000, 63100, 64000, 13001, 13002, 13201, 16200, 33114, 13000, 14001, 14101,
    15001, 20001, 20101, 11200, 20201, 20202, 20203, 20204, 19001, 28000, 12031, 30001, 30101,
    50000, 11210, 11300, 11002,
];

pub struct Snapshot {
    pub(super) region: Region,
    pub(super) id: u32,
    pub(super) frames: Vec<Frame>,
    pub(super) owned_ship_ids: BTreeSet<u32>,
    pub(super) ship_rename_info: BTreeMap<u32, crate::ship_rename::ShipRenameInfo>,
}

fn invalid() -> io::Error {
    io::Error::new(ErrorKind::InvalidData, "invalid login snapshot")
}

use crate::router::Clock;
use crate::wire::WireMessage;

fn value(payload: &[u8], tag: u32) -> Option<u64> {
    WireMessage::parse(payload)?.last_varint(tag)
}

impl Snapshot {
    pub(crate) fn region(&self) -> Region {
        self.region
    }

    pub fn frame(&self, packet_id: u16) -> Option<&Frame> {
        self.frames
            .iter()
            .find(|frame| frame.packet_id == packet_id)
    }

    pub fn frames(&self) -> impl Iterator<Item = &Frame> {
        self.frames.iter()
    }

    pub fn load(path: impl AsRef<Path>, region: Region, id: u32) -> io::Result<Self> {
        let expected_monday = u64::from(super::monday_reference(region));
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
        let mut ship_rename_info = BTreeMap::new();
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
                let ship_fields = WireMessage::parse(&frame.payload).ok_or_else(invalid)?;
                let ships_in_frame = ship_fields
                    .fields
                    .iter()
                    .filter(|field| field.tag == 1 && field.value.as_bytes().is_some())
                    .count();
                ships = ships.checked_add(ships_in_frame).ok_or_else(invalid)?;
                for ship_bytes in ship_fields
                    .fields
                    .iter()
                    .filter_map(|field| (field.tag == 1).then(|| field.value.as_bytes()).flatten())
                {
                    let ship_id = value(ship_bytes, 1)
                        .and_then(|value| u32::try_from(value).ok())
                        .filter(|value| *value != 0)
                        .ok_or_else(invalid)?;
                    if !owned_ship_ids.insert(ship_id) {
                        return Err(invalid());
                    }
                    ship_rename_info.insert(
                        ship_id,
                        crate::ship_rename::ShipRenameInfo {
                            proposed: value(ship_bytes, 16) == Some(1),
                            rename_time: value(ship_bytes, 18)
                                .and_then(|time| u32::try_from(time).ok())
                                .unwrap_or_default(),
                        },
                    );
                }
            }
            if frame.packet_id == 11002 {
                let timestamp = value(&frame.payload, 1)
                    .filter(|v| *v != 0 && *v <= u64::from(u32::MAX))
                    .ok_or_else(invalid)?;
                let monday = value(&frame.payload, 2)
                    .filter(|v| *v != 0 && *v <= u64::from(u32::MAX))
                    .ok_or_else(invalid)?;
                if expected_monday != monday || monday > timestamp {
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
            region,
            id,
            frames,
            owned_ship_ids,
            ship_rename_info,
        })
    }

    pub fn respond(&self, id: u32, request: &Frame) -> Option<Vec<u8>> {
        super::projection::project(
            self,
            id,
            request,
            &Default::default(),
            crate::router::SystemClock.unix_seconds(),
        )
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

    pub fn ship_rename_info(&self) -> &BTreeMap<u32, crate::ship_rename::ShipRenameInfo> {
        &self.ship_rename_info
    }

    pub fn payload(&self, packet_id: u16) -> Option<&[u8]> {
        self.frames
            .iter()
            .find(|frame| frame.packet_id == packet_id)
            .map(|frame| frame.payload.as_slice())
    }

    pub fn fleet_groups(&self) -> Option<Vec<Vec<u8>>> {
        let frame = self.frames.iter().find(|frame| frame.packet_id == 12101)?;
        crate::fleet::groups_from_snapshot(&frame.payload)
    }
}
