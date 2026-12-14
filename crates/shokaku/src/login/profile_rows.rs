use crate::{
    player::document::PlayerDocument,
    wire::{WireField, WireMessage, WireValue},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Serialize, Deserialize)]
pub enum Slot {
    Story(u32),
    Sound(u32),
    Cover(Vec<u8>),
    Display(Vec<u8>),
    Gallery(Vec<super::gallery::Entry>),
    Field(Vec<u8>),
    Value(u32),
    Resource { id: u32, pos: usize, other: Vec<u8> },
}

fn value(doc: &PlayerDocument, tag: u32) -> Option<WireValue> {
    if let Some(n) = doc.commander_stats.as_ref().and_then(|s| s.scalar(tag)) {
        return Some(WireValue::Varint(n));
    }
    let n = match tag {
        2 => {
            return Some(WireValue::LengthDelimited(
                doc.commander.as_ref()?.name.as_ref()?.as_bytes().to_vec(),
            ));
        }
        3 => doc.gm.as_ref()?.commander_level?,
        4 => {
            doc.gm.as_ref()?.commander_level?;
            0
        }
        8 => {
            return Some(WireValue::LengthDelimited(
                doc.main_tutorial
                    .as_ref()?
                    .manifesto
                    .as_ref()?
                    .as_bytes()
                    .to_vec(),
            ));
        }
        10 | 30 => *doc.capacities.get(&tag)?,
        11 => doc.equipment_layout.as_ref()?.capacity?,
        16 => doc.commission_completion_count?,
        17 => doc
            .tutorial
            .as_ref()
            .and_then(|s| s.guide)
            .or_else(|| doc.guide_progress.as_ref()?.old)?,
        19 => doc.chat_room_id?,
        26 => doc.guild_wait_until?,
        41 => doc.random_flagship.as_ref()?.mode,
        43 => doc.oath_ship?,
        46 => doc.educate_character?,
        48 => doc.mail_storage_level?,
        50 => doc.attire.as_ref()?.battle_ui?,
        52 => doc
            .tutorial
            .as_ref()
            .and_then(|s| s.new_guide)
            .or_else(|| doc.guide_progress.as_ref()?.new)?,
        _ => return None,
    };
    Some(WireValue::Varint(n.into()))
}
fn field(tag: u32, value: WireValue) -> Vec<u8> {
    WireMessage {
        fields: vec![WireField { tag, value }],
    }
    .encode()
}

impl PlayerDocument {
    pub(crate) fn take_stories(&mut self) {
        if self.profile_slots.is_none() {
            return;
        }
        if let Some(main) = &mut self.main_tutorial
            && !main.stories.is_empty()
        {
            self.story_main.append(&mut main.stories);
            let tutorial = self.tutorial.get_or_insert_with(Default::default);
            tutorial.stories.extend(&self.story_main);
        }
    }
    pub(crate) fn append_stories(&self, bytes: &mut Vec<u8>, main: bool) {
        let Some(slots) = &self.profile_slots else {
            return;
        };
        let Some(tutorial) = &self.tutorial else {
            return;
        };
        let initial: BTreeSet<_> = slots
            .iter()
            .filter_map(|s| {
                if let Slot::Story(id) = s {
                    Some(id)
                } else {
                    None
                }
            })
            .collect();
        for &id in &tutorial.stories {
            if !initial.contains(&id) && self.story_main.contains(&id) == main {
                bytes.extend(field(25, WireValue::Varint(id.into())));
            }
        }
    }
    pub(crate) fn append_sounds(&self, bytes: &mut Vec<u8>) {
        let Some(slots) = &self.profile_slots else {
            return;
        };
        let initial: BTreeSet<_> = slots
            .iter()
            .filter_map(|s| {
                if let Slot::Sound(id) = s {
                    Some(*id)
                } else {
                    None
                }
            })
            .collect();
        for &id in self.cryptolalia_unlocked.difference(&initial) {
            bytes.extend(field(45, WireValue::Varint(id.into())));
        }
    }
    pub(crate) fn take_profile_groups(&mut self) {
        use prost::Message;
        let Some(mut slots) = self.profile_slots.take() else {
            return;
        };
        slots.retain_mut(|slot| {
            if let Slot::Cover(bytes) = slot {
                if let Some(mut cover) = WireMessage::parse(bytes) {
                    if self
                        .main_profile
                        .as_ref()
                        .is_some_and(|s| s.livingarea_cover_id.is_some())
                    {
                        cover.fields.retain(|f| f.tag != 1);
                    }
                    if let Some(d) = self
                        .dorm3d
                        .as_mut()
                        .filter(|s| !s.livingarea_covers.is_empty())
                    {
                        d.livingarea_covers.extend(
                            cover
                                .repeated(2)
                                .filter_map(|v| u32::try_from(v.as_varint()?).ok()),
                        );
                        cover.fields.retain(|f| f.tag != 2);
                    }
                    *bytes = cover.encode();
                }
                return true;
            }
            if let Slot::Display(bytes) = slot {
                if let Some(a) = &self.attire
                    && let Some(mut display) = WireMessage::parse(bytes)
                {
                    display.fields.retain(|f| {
                        !((f.tag == 3 && a.icon_frame.is_some())
                            || (f.tag == 4 && a.chat_frame.is_some()))
                    });
                    *bytes = display.encode();
                }
                return true;
            }
            let Slot::Field(raw) = slot else {
                return true;
            };
            let Some(f) = WireMessage::parse(raw).and_then(|mut m| m.fields.pop()) else {
                return true;
            };
            match f.tag {
                9 if self
                    .main_tutorial
                    .as_ref()
                    .is_some_and(|s| !s.secretaries.is_empty()) =>
                {
                    false
                }
                20 if self
                    .charge_state
                    .as_ref()
                    .is_some_and(|s| s.month_left_date != 0) =>
                {
                    !f.value
                        .as_bytes()
                        .and_then(|b| crate::proto::Cardinfo::decode(b).ok())
                        .is_some_and(|card| card.r#type == 1)
                }
                28 if self.main_profile.as_ref().is_some_and(|s| {
                    !s.common_flags.is_empty() || !s.cancelled_common_flags.is_empty()
                }) =>
                {
                    if let Some(id) = f.value.as_varint().and_then(|v| v.try_into().ok()) {
                        let p = self.main_profile.as_mut().unwrap();
                        if !p.cancelled_common_flags.contains(&id) {
                            p.common_flags.insert(id);
                        }
                        false
                    } else {
                        true
                    }
                }
                31 if self.ship_social.is_some() => false,
                34 if self.attire.is_some() => {
                    if let Some(mut d) = f.value.as_bytes().and_then(WireMessage::parse) {
                        let a = self.attire.as_ref().unwrap();
                        d.fields.retain(|f| {
                            !((f.tag == 3 && a.icon_frame.is_some())
                                || (f.tag == 4 && a.chat_frame.is_some()))
                        });
                        *slot = Slot::Display(d.encode());
                    }
                    true
                }
                47 if self
                    .main_profile
                    .as_ref()
                    .is_some_and(|s| s.livingarea_cover_id.is_some())
                    || self
                        .dorm3d
                        .as_ref()
                        .is_some_and(|s| !s.livingarea_covers.is_empty()) =>
                {
                    if let Some(mut cover) = f.value.as_bytes().and_then(WireMessage::parse) {
                        if self
                            .main_profile
                            .as_ref()
                            .is_some_and(|s| s.livingarea_cover_id.is_some())
                        {
                            cover.fields.retain(|f| f.tag != 1);
                        }
                        if let Some(d) = self
                            .dorm3d
                            .as_mut()
                            .filter(|s| !s.livingarea_covers.is_empty())
                        {
                            d.livingarea_covers.extend(
                                cover
                                    .repeated(2)
                                    .filter_map(|v| u32::try_from(v.as_varint()?).ok()),
                            );
                            cover.fields.retain(|f| f.tag != 2);
                        }
                        *slot = Slot::Cover(cover.encode());
                    }
                    true
                }
                53..=55
                    if self
                        .main_profile
                        .as_ref()
                        .is_some_and(|p| p.loading_pics.is_some()) =>
                {
                    false
                }
                _ => true,
            }
        });
        self.profile_slots = Some(slots);
    }
    pub(crate) fn take_manga_words(&mut self) {
        let Some(layout) = &mut self.profile_slots else {
            return;
        };
        let Some(changes) = self.manga.take() else {
            return;
        };
        for (tag, marks) in [(39, changes.read), (40, changes.liked)] {
            if marks.is_empty() {
                continue;
            }
            let words = self.manga_words.entry(tag).or_default();
            layout.retain(|s| {
                if let Slot::Field(raw) = s
                    && let Some(n) = WireMessage::parse(raw)
                        .and_then(|m| m.last_varint(tag))
                        .and_then(|n| n.try_into().ok())
                {
                    words.push(n);
                    return false;
                }
                true
            });
            crate::social::manga::apply_marks(words, &marks);
        }
    }
    pub(crate) fn append_manga(&self, bytes: &mut Vec<u8>) {
        for (&tag, words) in &self.manga_words {
            for &n in words {
                bytes.extend(field(tag, WireValue::Varint(n.into())));
            }
        }
    }
    pub(crate) fn import_capacities(&mut self, snapshot: &crate::login::snapshot::Snapshot) {
        for (id, tag) in [(11003, 10), (11003, 30), (22001, 9)] {
            if let Some(n) = snapshot
                .payload(id)
                .and_then(WireMessage::parse)
                .and_then(|m| m.last_varint(tag))
                .and_then(|n| n.try_into().ok())
            {
                self.capacities.entry(tag).or_insert(n);
            }
        }
    }
    pub(crate) fn take_capacities(&mut self) {
        let Some(shop) = &mut self.normal_shop else {
            return;
        };
        for (tag, extra) in std::mem::take(&mut shop.capacities) {
            if tag == 11
                && let Some(n) = self
                    .equipment_layout
                    .as_mut()
                    .and_then(|l| l.capacity.as_mut())
            {
                *n = n.saturating_add(extra);
            } else if tag == 0
                && let Some(l) = &mut self.equipment_layout
            {
                l.increase_special_capacity(extra);
            } else if let Some(n) = self.capacities.get_mut(&tag) {
                *n = n.saturating_add(extra);
                if tag == 10 {
                    self.grant_dock_increase =
                        Some(self.grant_dock_increase.unwrap_or(0).saturating_add(extra));
                }
            } else {
                shop.capacities.insert(tag, extra);
            }
        }
    }
    pub(crate) fn import_profile_rows(&mut self, bytes: &[u8]) -> Option<()> {
        self.inventory.as_ref()?.current.as_ref()?;
        let mut slots = Vec::new();
        for f in WireMessage::parse(bytes)?.fields {
            if matches!(f.tag, 25 | 45)
                && let Some(id) = f
                    .value
                    .as_varint()
                    .and_then(|v| u32::try_from(v).ok())
                    .filter(|id| *id != 0)
            {
                if f.tag == 25 {
                    self.tutorial
                        .get_or_insert_with(Default::default)
                        .stories
                        .insert(id);
                    slots.push(Slot::Story(id));
                } else {
                    self.cryptolalia_unlocked.insert(id);
                    slots.push(Slot::Sound(id));
                }
            } else if f.tag == 5 {
                let mut row = WireMessage::parse(f.value.as_bytes()?)?;
                let id = row.last_varint(1)?.try_into().ok()?;
                let pos = row
                    .fields
                    .iter()
                    .rposition(|f| f.tag == 2 && f.value.as_varint().is_some())
                    .unwrap_or(row.fields.len());
                if pos < row.fields.len() {
                    row.fields.remove(pos);
                }
                slots.push(Slot::Resource {
                    id,
                    pos,
                    other: row.encode(),
                });
            } else if f.tag == 36
                && let Some(layout) = f.value.as_bytes().and_then(|b| self.gallery_rows(b))
            {
                slots.push(Slot::Gallery(layout));
            } else {
                slots.push(Slot::Field(WireMessage { fields: vec![f] }.encode()));
            }
        }
        self.profile_slots = Some(slots);
        self.take_profile_values();
        self.take_profile_groups();
        self.take_stories();
        Some(())
    }
    pub(crate) fn take_profile_values(&mut self) {
        let Some(mut slots) = self.profile_slots.take() else {
            return;
        };
        let mut used = BTreeSet::new();
        for slot in &mut slots {
            match slot {
                Slot::Value(tag) => {
                    used.insert(*tag);
                }
                Slot::Field(bytes) => {
                    if let Some(f) = WireMessage::parse(bytes).and_then(|mut m| m.fields.pop())
                        && let Some(v) = value(self, f.tag)
                        && std::mem::discriminant(&f.value) == std::mem::discriminant(&v)
                        && used.insert(f.tag)
                    {
                        *slot = Slot::Value(f.tag);
                    }
                }
                _ => {}
            }
        }
        self.profile_slots = Some(slots);
    }
    pub(crate) fn profile_packet(
        &self,
        gm: Option<bool>,
        append_resources: bool,
    ) -> Option<Vec<u8>> {
        let resources = self.inventory.as_ref()?.current.as_ref()?;
        let mut bytes = Vec::new();
        for slot in self.profile_slots.as_ref()? {
            match slot {
                Slot::Field(raw) => bytes.extend(raw),
                Slot::Story(id) => {
                    if self
                        .tutorial
                        .as_ref()
                        .is_some_and(|t| t.stories.contains(id))
                    {
                        bytes.extend(field(25, WireValue::Varint((*id).into())));
                    }
                }
                Slot::Sound(id) => {
                    if self.cryptolalia_unlocked.contains(id) {
                        bytes.extend(field(45, WireValue::Varint((*id).into())));
                    }
                }
                Slot::Cover(raw) => {
                    let mut cover = WireMessage::parse(raw)?;
                    if let Some(id) = self
                        .main_profile
                        .as_ref()
                        .and_then(|s| s.livingarea_cover_id)
                    {
                        cover.set_varint(1, id.into());
                    }
                    if let Some(d) = &self.dorm3d {
                        cover
                            .fields
                            .extend(d.livingarea_covers.iter().map(|&id| WireField {
                                tag: 2,
                                value: WireValue::Varint(id.into()),
                            }));
                    }
                    bytes.extend(field(47, WireValue::LengthDelimited(cover.encode())));
                }
                Slot::Display(raw) => {
                    let mut display = WireMessage::parse(raw)?;
                    if let Some(a) = &self.attire {
                        if let Some(id) = a.icon_frame {
                            display.set_varint(3, id.into());
                        }
                        if let Some(id) = a.chat_frame {
                            display.set_varint(4, id.into());
                        }
                    }
                    bytes.extend(field(34, WireValue::LengthDelimited(display.encode())));
                }
                Slot::Gallery(order) => bytes.extend(field(
                    36,
                    WireValue::LengthDelimited(self.gallery_bytes(order)?),
                )),
                Slot::Value(tag) => bytes.extend(field(*tag, value(self, *tag)?)),
                Slot::Resource { id, pos, other } => {
                    let mut row = WireMessage::parse(other)?;
                    row.fields.insert(
                        *pos,
                        WireField {
                            tag: 2,
                            value: WireValue::Varint(resources.resource_quantity(*id)),
                        },
                    );
                    bytes.extend(field(5, WireValue::LengthDelimited(row.encode())));
                }
            }
        }
        if let Some(gm) = gm {
            let mut packet = WireMessage::parse(&bytes)?;
            if packet.last_varint(12) != Some(u64::from(gm)) {
                packet.set_varint(12, gm.into());
                bytes = packet.encode();
            }
        }
        if append_resources {
            if let Some(s) = &self.main_tutorial {
                bytes = crate::player::profile_routes::project(&bytes, s)?;
            }
            if let Some(p) = &self.main_profile {
                bytes = crate::player::profile::project(&bytes, p)?;
            }
            if let Some(s) = &self.ship_social {
                for &id in &s.display_medals {
                    bytes.extend(field(31, WireValue::Varint(id.into())));
                }
            }
            self.append_manga(&mut bytes);
            self.append_stories(&mut bytes, true);
            self.append_stories(&mut bytes, false);
            self.append_sounds(&mut bytes);
            self.append_resources(&mut bytes)?;
        }
        Some(bytes)
    }
    pub(crate) fn append_resources(&self, bytes: &mut Vec<u8>) -> Option<()> {
        let seen: BTreeSet<_> = self
            .profile_slots
            .as_ref()?
            .iter()
            .filter_map(|slot| {
                if let Slot::Resource { id, .. } = slot {
                    Some(*id)
                } else {
                    None
                }
            })
            .collect();
        for (id, n) in self
            .inventory
            .as_ref()?
            .current
            .as_ref()?
            .resource_rows()
            .filter(|(id, _)| !seen.contains(id))
        {
            let mut row = WireMessage::default();
            row.set_varint(1, id.into());
            row.set_varint(2, n);
            bytes.extend(field(5, WireValue::LengthDelimited(row.encode())));
        }
        Some(())
    }
}
