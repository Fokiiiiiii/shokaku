use crate::{
    player::{appreciation::AppreciationState, document::PlayerDocument},
    wire::{WireField, WireMessage, WireValue},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Serialize, Deserialize)]
pub enum Entry {
    Member(u32, u32),
    Setting(u32),
    Field(Vec<u8>),
}
fn members(state: &AppreciationState, tag: u32) -> &BTreeMap<u32, bool> {
    match tag {
        1 => &state.gallery,
        2 => &state.music,
        3 => &state.gallery_likes,
        _ => &state.music_likes,
    }
}
fn number(bytes: &mut Vec<u8>, tag: u32, n: u32) {
    bytes.extend(
        WireMessage {
            fields: vec![WireField {
                tag,
                value: WireValue::Varint(n.into()),
            }],
        }
        .encode(),
    );
}
impl PlayerDocument {
    pub(crate) fn gallery_rows(&mut self, bytes: &[u8]) -> Option<Vec<Entry>> {
        let before = self.appreciation.clone().unwrap_or_default();
        let mut current = before.clone();
        let mut order = Vec::new();
        let m = WireMessage::parse(bytes)?;
        if before.player_settings.is_none()
            && let (Some(a), Some(b)) = (m.last_varint(5), m.last_varint(6))
        {
            current.player_settings = Some((a.try_into().ok()?, b.try_into().ok()?));
        }
        for f in m.fields {
            match (
                f.tag,
                f.value.as_varint().and_then(|v| u32::try_from(v).ok()),
            ) {
                (tag @ 1..=4, Some(id)) => {
                    if !members(&before, tag).contains_key(&id) {
                        match tag {
                            1 => &mut current.gallery,
                            2 => &mut current.music,
                            3 => &mut current.gallery_likes,
                            _ => &mut current.music_likes,
                        }
                        .insert(id, true);
                        order.push(Entry::Member(tag, id));
                    }
                }
                (tag @ 5..=6, Some(_)) if current.player_settings.is_some() => {
                    order.push(Entry::Setting(tag))
                }
                _ => order.push(Entry::Field(WireMessage { fields: vec![f] }.encode())),
            }
        }
        if !current.valid() {
            return None;
        }
        self.appreciation = Some(current);
        Some(order)
    }
    pub(crate) fn gallery_bytes(&self, order: &[Entry]) -> Option<Vec<u8>> {
        let current = self.appreciation.as_ref()?;
        let mut seen = BTreeSet::new();
        let mut bytes = Vec::new();
        for entry in order {
            match entry {
                Entry::Field(b) => bytes.extend(b),
                Entry::Member(tag, id) => {
                    seen.insert((*tag, *id));
                    if members(current, *tag).get(id) == Some(&true) {
                        number(&mut bytes, *tag, *id);
                    }
                }
                Entry::Setting(tag) => {
                    seen.insert((*tag, 0));
                    let (id, mode) = current.player_settings?;
                    number(&mut bytes, *tag, if *tag == 5 { id } else { mode });
                }
            }
        }
        for tag in 1..=4 {
            for (&id, &enabled) in members(current, tag) {
                if enabled && !seen.contains(&(tag, id)) {
                    number(&mut bytes, tag, id);
                }
            }
        }
        if let Some((id, mode)) = current.player_settings {
            for (tag, n) in [(5, id), (6, mode)] {
                if !seen.contains(&(tag, 0)) {
                    number(&mut bytes, tag, n);
                }
            }
        }
        Some(bytes)
    }
    pub(crate) fn change_gallery_order(&mut self, tag: u32, id: u32) {
        for slot in self.profile_slots.iter_mut().flatten() {
            if let super::profile_rows::Slot::Gallery(order) = slot {
                order.retain(|slot| !matches!(slot,Entry::Member(t,k) if *t==tag && *k==id));
            }
        }
    }
    pub(crate) fn has_gallery_rows(&self) -> bool {
        self.profile_slots
            .iter()
            .flatten()
            .any(|s| matches!(s, super::profile_rows::Slot::Gallery(_)))
    }
}
