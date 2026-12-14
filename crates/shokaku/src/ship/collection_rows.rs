use crate::{
    player::document::PlayerDocument,
    wire::{WireField, WireMessage, WireValue},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Serialize, Deserialize)]
pub enum Slot {
    ExtraGroup(u32, Group),
    ExtraAward(u32, Vec<u8>),
    Group(u32),
    Trophy(u32),
    Award(u32),
    Field(Vec<u8>),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Group {
    bytes: Vec<u8>,
    added_heart: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Award {
    bytes: Vec<u8>,
    appended: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Trophy {
    bytes: Vec<u8>,
    tail: u8,
}

impl PlayerDocument {
    pub(crate) fn collection_packet(
        &self,
        context: Option<(
            &crate::login::roster::Roster<'_>,
            &crate::player::gamedata::GameData,
        )>,
    ) -> Option<Vec<u8>> {
        use prost::Message;
        let layout = self.collection_layout.as_ref()?;
        let mut transformed = layout
            .iter()
            .filter_map(|slot| {
                let Slot::Field(bytes) = slot else {
                    return None;
                };
                WireMessage::parse(bytes)?.last_varint(6)?.try_into().ok()
            })
            .collect();
        let (mut owned, transforms) = context
            .map(|(roster, data)| super::collection::owned_groups(roster, data, &mut transformed))
            .unwrap_or_default();
        let mut bytes = Vec::new();
        let group = |body| {
            WireMessage {
                fields: vec![WireField {
                    tag: 3,
                    value: WireValue::LengthDelimited(body),
                }],
            }
            .encode()
        };
        for slot in layout {
            match slot {
                Slot::ExtraGroup(_, row) => bytes.extend(group(row.bytes.clone())),
                Slot::ExtraAward(_, row) => bytes.extend(
                    WireMessage {
                        fields: vec![WireField {
                            tag: 4,
                            value: WireValue::LengthDelimited(row.clone()),
                        }],
                    }
                    .encode(),
                ),
                Slot::Field(field) => bytes.extend(field),
                Slot::Award(id) => {
                    append_award(&mut bytes, self.collection_award_rows.as_ref()?.get(id)?)
                }
                Slot::Trophy(id) => bytes.extend(trophy_field(self.trophies.as_ref()?.get(id)?)),
                Slot::Group(id) => {
                    let row = self.collection_groups.get(id)?;
                    let mut info = WireMessage::parse(&row.bytes)?;
                    if let Some(from_ship) = owned.remove(id)
                        && u64::from(from_ship.star) > info.last_varint(2).unwrap_or(0)
                    {
                        info.set_varint(2, from_ship.star.into());
                    }
                    bytes.extend(group(info.encode()));
                }
            }
        }
        bytes.extend(WireMessage { fields: transforms }.encode());
        for (id, mut row) in owned {
            if self.ship_likes.contains(&id) {
                row.heart_flag = 1;
            }
            if self.oath_groups.contains(&id) {
                row.marry_flag = 1;
            }
            bytes.extend(group(row.encode_to_vec()));
        }
        append_new_awards(&mut bytes, self.collection_award_rows.as_ref());
        self.append_trophies(&mut bytes);
        Some(bytes)
    }

    pub(crate) fn import_trophies(&mut self) -> Option<()> {
        let mut layout = self.collection_layout.clone()?;
        let mut trophies = BTreeMap::new();
        for slot in &mut layout {
            if let Slot::Field(bytes) = slot {
                let f = WireMessage::parse(bytes)?.fields.pop()?;
                if f.tag != 2 {
                    continue;
                }
                let Some(body) = f.value.as_bytes() else {
                    continue;
                };
                let Some(id) = WireMessage::parse(body)
                    .and_then(|m| m.last_varint(1))
                    .and_then(|n| n.try_into().ok())
                else {
                    continue;
                };
                if trophies.contains_key(&id) {
                    continue;
                }
                trophies.insert(
                    id,
                    Trophy {
                        bytes: body.to_vec(),
                        tail: 0,
                    },
                );
                *slot = Slot::Trophy(id);
            }
        }
        self.trophies = Some(trophies);
        self.collection_layout = Some(layout);
        Some(())
    }
    pub(crate) fn store_trophies(&mut self) {
        use prost::Message;
        let Some(rows) = &mut self.trophies else {
            return;
        };
        let mut put = |id: u32, value: u32, tag: u32| {
            let tail = if tag == 2 { 1 } else { 2 };
            let row = rows.entry(id).or_insert_with(|| Trophy {
                bytes: crate::proto::AchievementInfo {
                    id,
                    progress: 0,
                    timestamp: 0,
                }
                .encode_to_vec(),
                tail,
            });
            let Some(mut m) = WireMessage::parse(&row.bytes) else {
                return;
            };
            if tag == 3 || m.last_varint(2).unwrap_or(0) < value.into() {
                m.set_varint(tag, value.into());
                row.bytes = m.encode();
            }
            row.tail = row.tail.min(tail);
        };
        if let Some(s) = &mut self.p17_social {
            for (id, p) in std::mem::take(&mut s.trophy_progress) {
                put(id, p, 2);
            }
            for (id, t) in std::mem::take(&mut s.trophy_claims) {
                put(id, t, 3);
            }
        }
        if let Some(s) = &mut self.social_extra_packets {
            for (id, t) in std::mem::take(&mut s.trophy_claims) {
                put(id, t, 3);
            }
        }
    }
    pub(crate) fn append_trophies(&self, packet: &mut Vec<u8>) {
        if let Some(rows) = &self.trophies {
            for group in [1, 2] {
                for row in rows.values().filter(|r| r.tail == group) {
                    packet.extend(trophy_field(row));
                }
            }
        }
    }
}
fn trophy_field(row: &Trophy) -> Vec<u8> {
    WireMessage {
        fields: vec![WireField {
            tag: 2,
            value: WireValue::LengthDelimited(row.bytes.clone()),
        }],
    }
    .encode()
}

fn grant(rows: &mut BTreeMap<u32, Award>, id: u32, claimed: u32) -> Option<()> {
    let row = rows.entry(id).or_insert_with(|| {
        let mut award = WireMessage::default();
        award.set_varint(1, id.into());
        Award {
            bytes: award.encode(),
            appended: true,
        }
    });
    let mut award = WireMessage::parse(&row.bytes)?;
    let existing: std::collections::BTreeSet<_> =
        award.repeated(2).filter_map(|v| v.as_varint()).collect();
    for index in 1..=claimed {
        if !existing.contains(&u64::from(index)) {
            award.fields.push(WireField {
                tag: 2,
                value: WireValue::Varint(index.into()),
            });
        }
    }
    row.bytes = award.encode();
    Some(())
}

pub(crate) fn import(doc: &mut PlayerDocument, bytes: &[u8]) -> Option<()> {
    let mut rows = BTreeMap::new();
    let mut awards = BTreeMap::new();
    let mut slots = Vec::new();
    for field in WireMessage::parse(bytes)?.fields {
        if field.tag == 3 {
            let mut group = WireMessage::parse(field.value.as_bytes()?)?;
            let id = u32::try_from(group.last_varint(1)?).ok()?;
            let liked = doc.ship_likes.contains(&id);
            let added_heart = liked && group.last_varint(3).unwrap_or(0) == 0;
            if liked {
                group.set_varint(3, 1);
            }
            if doc.oath_groups.contains(&id) {
                group.set_varint(5, 1);
            }
            let group = Group {
                bytes: group.encode(),
                added_heart,
            };
            if rows.contains_key(&id) {
                slots.push(Slot::ExtraGroup(id, group));
                continue;
            }
            rows.insert(id, group);
            slots.push(Slot::Group(id));
        } else if field.tag == 4 {
            let bytes = field.value.as_bytes()?;
            let id = WireMessage::parse(bytes)?.last_varint(1)?.try_into().ok()?;
            if awards.contains_key(&id) {
                slots.push(Slot::ExtraAward(id, bytes.to_vec()));
                continue;
            }
            awards.insert(
                id,
                Award {
                    bytes: bytes.to_vec(),
                    appended: false,
                },
            );
            slots.push(Slot::Award(id));
        } else {
            slots.push(Slot::Field(
                WireMessage {
                    fields: vec![field],
                }
                .encode(),
            ));
        }
    }
    for (&id, &claimed) in &doc.collection_awards {
        grant(&mut awards, id, claimed)?;
    }
    doc.collection_award_rows = Some(awards);
    doc.collection_awards.clear();
    doc.ship_likes.retain(|id| !rows.contains_key(id));
    doc.oath_groups.retain(|id| !rows.contains_key(id));
    doc.collection_groups = rows;
    doc.collection_layout = Some(slots);
    Some(())
}

pub(crate) fn packet(
    slots: &[Slot],
    groups: &BTreeMap<u32, Group>,
    awards: Option<&BTreeMap<u32, Award>>,
    trophies: Option<&BTreeMap<u32, Trophy>>,
) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    for slot in slots {
        match slot {
            Slot::ExtraGroup(_, row) => bytes.extend(
                WireMessage {
                    fields: vec![WireField {
                        tag: 3,
                        value: WireValue::LengthDelimited(row.bytes.clone()),
                    }],
                }
                .encode(),
            ),
            Slot::ExtraAward(_, row) => bytes.extend(
                WireMessage {
                    fields: vec![WireField {
                        tag: 4,
                        value: WireValue::LengthDelimited(row.clone()),
                    }],
                }
                .encode(),
            ),
            Slot::Trophy(id) => bytes.extend(trophy_field(trophies?.get(id)?)),
            Slot::Field(field) => bytes.extend(field),
            Slot::Award(id) => append_award(&mut bytes, awards?.get(id)?),
            Slot::Group(id) => bytes.extend(
                WireMessage {
                    fields: vec![WireField {
                        tag: 3,
                        value: WireValue::LengthDelimited(groups.get(id)?.bytes.clone()),
                    }],
                }
                .encode(),
            ),
        }
    }
    Some(bytes)
}

fn append_award(bytes: &mut Vec<u8>, row: &Award) {
    bytes.extend(
        WireMessage {
            fields: vec![WireField {
                tag: 4,
                value: WireValue::LengthDelimited(row.bytes.clone()),
            }],
        }
        .encode(),
    );
}

pub(crate) fn append_new_awards(bytes: &mut Vec<u8>, awards: Option<&BTreeMap<u32, Award>>) {
    for award in awards
        .into_iter()
        .flat_map(|rows| rows.values())
        .filter(|row| row.appended)
    {
        append_award(bytes, award);
    }
}

impl PlayerDocument {
    pub(crate) fn migrate_collection_awards(&mut self) -> Option<()> {
        use prost::Message;
        let slots = self.collection_layout.as_ref()?;
        let legacy = self
            .ship_collection
            .as_ref()
            .map(|s| &s.awards)
            .filter(|m| !m.is_empty());
        if self.collection_award_rows.is_some()
            && legacy.is_none()
            && self.collection_awards.is_empty()
        {
            return Some(());
        }
        let mut awards = self.collection_award_rows.clone().unwrap_or_default();
        let mut layout = Vec::with_capacity(slots.len());
        for slot in slots {
            let mut slot = slot.clone();
            if let Slot::Field(bytes) = &slot {
                let field = WireMessage::parse(bytes)?.fields.pop()?;
                if field.tag == 4 {
                    let bytes = field.value.as_bytes()?;
                    let id = WireMessage::parse(bytes)?.last_varint(1)?.try_into().ok()?;
                    slot = if let std::collections::btree_map::Entry::Vacant(entry) =
                        awards.entry(id)
                    {
                        entry.insert(Award {
                            bytes: bytes.to_vec(),
                            appended: false,
                        });
                        Slot::Award(id)
                    } else {
                        Slot::ExtraAward(id, bytes.to_vec())
                    };
                }
            }
            if legacy.is_some()
                && let Slot::ExtraAward(id, bytes) = &slot
            {
                let extra = crate::proto::ShipStatisticsAward::decode(bytes.as_slice()).ok()?;
                let current = awards.get_mut(id)?;
                let mut info =
                    crate::proto::ShipStatisticsAward::decode(current.bytes.as_slice()).ok()?;
                info.award_index.extend(extra.award_index);
                current.bytes = info.encode_to_vec();
                continue;
            }
            if legacy.is_none() || !matches!(slot, Slot::Award(_)) {
                layout.push(slot);
            }
        }
        for (&id, &index) in &self.collection_awards {
            grant(&mut awards, id, index)?;
        }
        if let Some(legacy) = legacy {
            for id in legacy.keys() {
                awards.entry(*id).or_insert_with(|| Award {
                    bytes: crate::proto::ShipStatisticsAward {
                        id: *id,
                        award_index: Vec::new(),
                    }
                    .encode_to_vec(),
                    appended: true,
                });
            }
            for (&id, row) in &mut awards {
                let mut award =
                    crate::proto::ShipStatisticsAward::decode(row.bytes.as_slice()).ok()?;
                if let Some(index) = legacy.get(&id) {
                    if !award.award_index.contains(index) {
                        award.award_index.push(*index);
                    }
                    award.award_index.sort_unstable();
                }
                row.bytes = award.encode_to_vec();
                row.appended = true;
            }
        }
        self.collection_awards.clear();
        if let Some(state) = &mut self.ship_collection {
            state.awards.clear();
        }
        self.collection_layout = Some(layout);
        self.collection_award_rows = Some(awards);
        Some(())
    }

    pub(crate) fn claim_collection_award(&mut self, id: u32, index: u32) -> Option<()> {
        if let Some(rows) = &mut self.collection_award_rows {
            grant(rows, id, index)?;
        } else {
            self.collection_awards.insert(id, index);
        }
        Some(())
    }

    pub(crate) fn like_group(&mut self, id: u32, originally_unliked: bool) -> Option<bool> {
        self.set_duplicate_flag(id, 3)?;
        if let Some(group) = self.collection_groups.get_mut(&id) {
            let mut row = WireMessage::parse(&group.bytes)?;
            group.added_heart |= row.last_varint(3).unwrap_or(0) == 0;
            row.set_varint(3, 1);
            group.bytes = row.encode();
            Some(group.added_heart)
        } else {
            self.ship_likes.insert(id);
            Some(originally_unliked)
        }
    }
    fn set_duplicate_flag(&mut self, id: u32, tag: u32) -> Option<()> {
        for slot in self.collection_layout.iter_mut().flatten() {
            if let Slot::ExtraGroup(key, row) = slot
                && *key == id
            {
                let mut m = WireMessage::parse(&row.bytes)?;
                m.set_varint(tag, 1);
                row.bytes = m.encode();
            }
        }
        Some(())
    }
    pub(crate) fn marry_group(&mut self, id: u32) -> Option<()> {
        self.set_duplicate_flag(id, 5)?;
        if let Some(group) = self.collection_groups.get_mut(&id) {
            let mut row = WireMessage::parse(&group.bytes)?;
            row.set_varint(5, 1);
            group.bytes = row.encode();
        } else {
            self.oath_groups.insert(id);
        }
        Some(())
    }
}
