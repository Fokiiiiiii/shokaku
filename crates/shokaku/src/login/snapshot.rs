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
    pub(super) ship_index: std::sync::OnceLock<BTreeMap<u32, Vec<u8>>>,
    pub(crate) inventory: std::sync::OnceLock<Option<crate::inventory::ledger::Inventory>>,
    pub(super) region: Region,
    pub(super) id: u32,
    pub(super) frames: Vec<Frame>,
    pub(super) owned_ship_ids: BTreeSet<u32>,
    pub(super) ship_rename_info: BTreeMap<u32, crate::ship::rename::ShipRenameInfo>,
}

fn invalid() -> io::Error {
    io::Error::new(ErrorKind::InvalidData, "invalid login snapshot")
}

use crate::network::router::Clock;
use crate::wire::{WireMessage, WireValue};

fn value(payload: &[u8], tag: u32) -> Option<u64> {
    WireMessage::parse(payload)?.last_varint(tag)
}

fn normalize_ship_state(ship: &mut WireMessage) -> Option<bool> {
    let Some(field) = ship
        .fields
        .iter_mut()
        .find(|field| field.tag == 7 && matches!(field.value, WireValue::LengthDelimited(_)))
    else {
        return Some(false);
    };
    let state = WireMessage::parse(field.value.as_bytes()?)?.varint(1)?;
    field.value = WireValue::Varint(u64::from(u32::try_from(state).ok()?));
    Some(true)
}

pub(crate) fn normalize_snapshot_ship(bytes: &[u8]) -> Option<Vec<u8>> {
    use prost::Message;
    if crate::proto::Shipinfo::decode(bytes).is_ok() {
        return Some(bytes.to_vec());
    }
    let mut ship = WireMessage::parse(bytes)?;
    normalize_ship_state(&mut ship)?;
    let bytes = ship.encode();
    crate::proto::Shipinfo::decode(bytes.as_slice()).ok()?;
    Some(bytes)
}

pub(super) fn normalize_snapshot_ship_list(payload: Vec<u8>) -> Option<Vec<u8>> {
    let mut message = WireMessage::parse(&payload)?;
    let mut changed = false;
    for field in &mut message.fields {
        if field.tag == 1
            && let WireValue::LengthDelimited(bytes) = &mut field.value
        {
            let mut ship = WireMessage::parse(bytes)?;
            if normalize_ship_state(&mut ship)? {
                *bytes = ship.encode();
                changed = true;
            }
        }
    }
    Some(if changed { message.encode() } else { payload })
}

impl Snapshot {
    pub(super) fn ship_index(&self) -> &BTreeMap<u32, Vec<u8>> {
        self.ship_index.get_or_init(|| {
            let mut result = BTreeMap::new();
            for frame in self
                .frames()
                .filter(|f| matches!(f.packet_id, 12001 | 12010))
            {
                let Some(packet) = WireMessage::parse(&frame.payload) else {
                    continue;
                };
                for field in packet.fields {
                    if field.tag == 1
                        && let WireValue::LengthDelimited(bytes) = field.value
                        && let Some(id) = WireMessage::parse(&bytes)
                            .and_then(|r| r.last_varint(1))
                            .and_then(|n| n.try_into().ok())
                    {
                        result.entry(id).or_insert(bytes);
                    }
                }
            }
            result
        })
    }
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
        let mut bytes = Vec::new();
        File::open(path)?.take(LIMIT + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > LIMIT {
            return Err(invalid());
        }
        Self::from_bytes(&bytes, region, id)
    }

    /// The snapshot in `SHOKAKU_TEST_SNAPSHOT_FILE`, or one of a new account.
    #[cfg(test)]
    pub(crate) fn for_tests() -> Self {
        use super::new_account::{NewAccount, generate_created_without_data, starter_ships};
        if let Some(path) = std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE") {
            return Self::load(path, Region::Jp, 190_001).unwrap();
        }
        let account = NewAccount {
            name: "Tester".into(),
            ship_id: starter_ships(Region::Jp)[0],
            account_id: 190_001,
            now: 1_700_000_000,
        };
        generate_created_without_data(account, Region::Jp).unwrap()
    }

    pub(crate) fn from_bytes(bytes: &[u8], region: Region, id: u32) -> io::Result<Self> {
        let expected_monday = u64::from(super::monday_reference(region));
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
                for field in &ship_fields.fields {
                    let WireValue::LengthDelimited(ship_bytes) = &field.value else {
                        continue;
                    };
                    if field.tag != 1 {
                        continue;
                    }
                    ships += 1;
                    let ship = WireMessage::parse(ship_bytes).ok_or_else(invalid)?;
                    let ship_id = ship
                        .last_varint(1)
                        .and_then(|value| u32::try_from(value).ok())
                        .filter(|value| *value != 0)
                        .ok_or_else(invalid)?;
                    if !owned_ship_ids.insert(ship_id) {
                        return Err(invalid());
                    }
                    ship_rename_info.insert(
                        ship_id,
                        crate::ship::rename::ShipRenameInfo {
                            proposed: ship.last_varint(16) == Some(1),
                            rename_time: ship
                                .last_varint(18)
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
            ship_index: Default::default(),
            inventory: Default::default(),
            region,
            id,
            frames,
            owned_ship_ids,
            ship_rename_info,
        })
    }

    pub(crate) fn gm_enabled(&self) -> bool {
        self.payload(11003).and_then(|payload| value(payload, 12)) == Some(1)
    }

    pub fn set_gm(&mut self, enabled: bool) {
        if self.gm_enabled() == enabled {
            return;
        }
        if let Some(player) = self
            .frames
            .iter_mut()
            .find(|frame| frame.packet_id == 11003)
            && let Some(mut wire) = WireMessage::parse(&player.payload)
        {
            wire.set_varint(12, u64::from(enabled));
            player.payload = wire.encode();
        }
    }

    pub fn with_commander_level(&self, level: u32) -> Option<Self> {
        let player = crate::gm::command::project_level(self.payload(11003)?, level, 0)?;
        let frames = self
            .frames
            .iter()
            .map(|frame| Frame {
                marker: frame.marker,
                packet_id: frame.packet_id,
                packet_index: frame.packet_index,
                payload: if frame.packet_id == 11003 {
                    player.clone()
                } else {
                    frame.payload.clone()
                },
            })
            .collect();
        Some(Self {
            ship_index: Default::default(),
            inventory: self.inventory.clone(),
            region: self.region,
            id: self.id,
            frames,
            owned_ship_ids: self.owned_ship_ids.clone(),
            ship_rename_info: self.ship_rename_info.clone(),
        })
    }

    pub fn respond(&self, id: u32, request: &Frame) -> Option<Vec<u8>> {
        super::projection::project(
            self,
            id,
            request,
            &Default::default(),
            crate::network::router::SystemClock.unix_seconds(),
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

    pub fn ship_rename_info(&self) -> &BTreeMap<u32, crate::ship::rename::ShipRenameInfo> {
        &self.ship_rename_info
    }

    pub fn payload(&self, packet_id: u16) -> Option<&[u8]> {
        self.frames
            .iter()
            .find(|frame| frame.packet_id == packet_id)
            .map(|frame| frame.payload.as_slice())
    }

    pub(crate) fn equipment_capacity(&self) -> Option<u32> {
        use prost::Message;
        let capacity = value(self.payload(11003)?, 11)?.try_into().ok()?;
        let bag = crate::proto::Sc14001::decode(self.payload(14001)?).ok()?;
        let occupied = bag.equip_list.iter().map(|row| row.count).sum::<u32>();
        Some(if capacity == 300 && occupied > capacity {
            occupied + capacity
        } else {
            capacity
        })
    }

    pub fn fleet_groups(&self) -> Option<Vec<Vec<u8>>> {
        let frame = self.frames.iter().find(|frame| frame.packet_id == 12101)?;
        crate::fleet::formation::groups_from_snapshot(&frame.payload)
    }
}
