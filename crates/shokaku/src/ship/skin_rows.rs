use crate::{
    player::document::PlayerDocument,
    proto::{Idtimeinfo, Sc12201},
    wire::{WireField, WireMessage, WireValue},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Serialize, Deserialize)]
pub enum Slot {
    Skin(u32),
    Additional(u32, u32),
    Field(Vec<u8>),
}

impl PlayerDocument {
    pub(crate) fn import_skins(&mut self, bytes: &[u8]) -> Option<()> {
        let mut rows = BTreeMap::new();
        let mut slots = Vec::new();
        for f in WireMessage::parse(bytes)?.fields {
            if f.tag == 1 {
                let body = f.value.as_bytes()?;
                let row = Idtimeinfo::decode(body).ok()?;
                if row.encode_to_vec() != body {
                    return None;
                }
                if let std::collections::btree_map::Entry::Vacant(e) = rows.entry(row.id) {
                    e.insert(row.time);
                    slots.push(Slot::Skin(row.id));
                } else {
                    slots.push(Slot::Additional(row.id, row.time));
                }
            } else {
                slots.push(Slot::Field(WireMessage { fields: vec![f] }.encode()));
            }
        }
        self.skin_entitlements = rows;
        self.skin_order = Some(slots);
        Some(())
    }

    pub(crate) fn skin_packet(&self, grant: Option<&[Vec<u8>]>, now: u32) -> Option<Vec<u8>> {
        let mut skins = Vec::new();
        let mut other = Vec::new();
        let rewards = self.mini_game_shop.as_ref().map(|s| &s.skin_rewards);
        let gm = self.gm.as_ref().map(|g| &g.skins);
        let rentals = self.normal_shop.as_ref().map(|s| &s.rental_skins);
        let changed = rewards.is_some_and(|s| !s.is_empty())
            || gm.is_some_and(|s| !s.is_empty())
            || rentals.is_some_and(|s| !s.is_empty());
        let wire_skin = |id, time| {
            WireMessage {
                fields: vec![WireField {
                    tag: 1,
                    value: WireValue::LengthDelimited(Idtimeinfo { id, time }.encode_to_vec()),
                }],
            }
            .encode()
        };
        if let Some(grant) = grant {
            let bytes = grant.first()?;
            if !changed {
                return Some(bytes.clone());
            }
            let mut packet = Sc12201::decode(bytes.as_slice()).ok()?;
            skins.extend(
                std::mem::take(&mut packet.skin_list)
                    .into_iter()
                    .map(|r| (r.id, r.time)),
            );
            other = packet.encode_to_vec();
        } else {
            let order = self.skin_order.as_ref()?;
            for slot in order {
                match slot {
                    Slot::Skin(id) => {
                        let time = *self.skin_entitlements.get(id)?;
                        if changed {
                            skins.push((*id, time))
                        } else {
                            other.extend(wire_skin(*id, time));
                        }
                    }
                    Slot::Field(bytes) => other.extend(bytes),
                    Slot::Additional(id, time) => {
                        if changed {
                            skins.push((*id, *time));
                        } else {
                            other.extend(wire_skin(*id, *time));
                        }
                    }
                }
            }
            if !changed {
                return Some(other);
            }
        }
        let mut known: BTreeSet<_> = skins.iter().map(|&(id, _)| id).collect();
        for &id in rewards.into_iter().flatten() {
            if known.insert(id) {
                skins.push((id, 0));
            }
        }
        if let Some(gm) = gm {
            skins.retain(|(id, _)| !gm.contains(id));
            skins.extend(gm.iter().map(|&id| (id, 0)));
        }
        for (&id, &end) in rentals.into_iter().flatten().filter(|(_, t)| **t > now) {
            if let Some((_, time)) = skins.iter_mut().find(|r| r.0 == id) {
                if *time != 0 {
                    *time = (*time).max(end);
                }
            } else {
                skins.push((id, end));
            }
        }
        let mut packet = Sc12201::decode(other.as_slice()).ok()?;
        packet.skin_list = skins
            .into_iter()
            .map(|(id, time)| Idtimeinfo { id, time })
            .collect();
        Some(packet.encode_to_vec())
    }
}
