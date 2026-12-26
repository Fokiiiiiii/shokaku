use crate::{
    login::snapshot::Snapshot,
    player::document::PlayerDocument,
    wire::{WireField, WireMessage, WireValue},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Serialize, Deserialize)]
pub struct Row {
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    changed_shadows: std::collections::BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    shadow_settings: std::collections::BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    grant_seed: Option<u64>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    trained: bool,
    /// Older saves kept the energy left after a joint battle here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    combat_energy: Option<u32>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) skin_changed: bool,
    #[serde(default)]
    selected_shadow: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    intimacy_changed: bool,
    /// Quarters of an affection point that battles gave and that do not make
    /// up a whole one yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    intimacy_quarters: Option<u32>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) canonical: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) meta_updated: bool,
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    changed_slots: std::collections::BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    quota_slots: std::collections::BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) advanced: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) developed: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    renamed: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    married: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) origin: Option<Origin>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) weapon_slot: Option<usize>,
    pub body: Vec<u8>,
    locked_by_player: bool,
    preference_by_player: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Origin {
    Detached,
    Grant,
    Build,
    Reward,
    Research,
    Gm,
    Meta,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum Slot {
    Ship(u32),
    Field(Vec<u8>),
}

pub(crate) fn import(doc: &mut PlayerDocument, snapshot: &Snapshot) -> Option<()> {
    let mut rows = BTreeMap::new();
    let mut layout = Vec::new();
    for frame in snapshot
        .frames()
        .filter(|f| matches!(f.packet_id, 12001 | 12010))
    {
        let mut slots = Vec::new();
        for field in WireMessage::parse(&frame.payload)?.fields {
            if field.tag == 1 {
                let mut ship = WireMessage::parse(field.value.as_bytes()?)?;
                let id = u32::try_from(ship.last_varint(1)?).ok()?;
                let locked = doc.ship_locks.get(&id);
                let preference = doc.ship_preferences.get(&id).filter(|p| **p <= 1);
                if let Some(&value) = locked {
                    ship.set_varint(8, u64::from(value));
                }
                if let Some(&value) = preference {
                    ship.set_varint(20, u64::from(value));
                }
                rows.insert(
                    id,
                    Row {
                        changed_shadows: Default::default(),
                        shadow_settings: Default::default(),
                        grant_seed: None,
                        trained: false,
                        combat_energy: None,
                        canonical: false,
                        meta_updated: false,
                        skin_changed: false,
                        selected_shadow: 0,
                        intimacy_changed: false,
                        intimacy_quarters: None,
                        changed_slots: Default::default(),
                        quota_slots: Default::default(),
                        advanced: false,
                        developed: false,
                        renamed: false,
                        married: false,
                        origin: None,
                        weapon_slot: None,
                        body: ship.encode(),
                        locked_by_player: locked.is_some(),
                        preference_by_player: preference.is_some(),
                    },
                );
                slots.push(Slot::Ship(id));
            } else {
                slots.push(Slot::Field(
                    WireMessage {
                        fields: vec![field],
                    }
                    .encode(),
                ));
            }
        }
        layout.push(slots);
    }
    doc.ship_locks.retain(|id, _| !rows.contains_key(id));
    doc.ship_preferences.retain(|id, _| !rows.contains_key(id));
    doc.ship_rows = rows;
    doc.ship_layout = Some(layout);
    Some(())
}

/// Completes the ships of saves from older versions.
pub fn repair_for_login(ctx: &crate::network::router::Ctx<'_>, id: u32) -> Option<()> {
    ctx.player_state?
        .write(Some(id), |doc| {
            doc.add_missing_intimacy();
            if let (Some(data), Some(snapshot)) = (ctx.gamedata, ctx.snapshot) {
                doc.link_owned_blueprints(data, snapshot);
            }
            Ok::<_, ()>(())
        })?
        .ok()
}

impl Row {
    pub(super) fn select_body(&mut self, bytes: Vec<u8>, separate: bool) -> Option<()> {
        if self.advanced || self.meta_updated {
            return Some(());
        }
        let old = WireMessage::parse(&self.body)?;
        self.replace_body(bytes, separate)?;
        let mut new = WireMessage::parse(&self.body)?;
        for (keep, tag) in [
            (self.developed, 2),
            (self.developed, 15),
            (self.intimacy_changed, 11),
            (self.trained, 3),
            (self.trained, 4),
            (self.canonical, 19),
        ] {
            if keep && let Some(n) = old.last_varint(tag) {
                new.set_varint(tag, n);
            }
        }
        for (keep, tag) in [
            (self.developed, 9),
            (self.trained || self.developed, 10),
            (self.developed, 13),
            (self.canonical, 22),
        ] {
            if keep {
                new.fields.retain(|f| f.tag != tag);
                new.fields
                    .extend(old.fields.iter().filter(|f| f.tag == tag).cloned());
            }
        }
        self.body = new.encode();
        Some(())
    }
    fn replace_body(&mut self, bytes: Vec<u8>, separate_weapons: bool) -> Option<()> {
        let old = WireMessage::parse(&self.body)?;
        let mut new = WireMessage::parse(&bytes)?;
        for (present, tag) in [
            (self.locked_by_player, 8),
            (self.preference_by_player, 20),
            (self.married, 16),
            (self.renamed, 18),
            (self.skin_changed && self.selected_shadow == 0, 15),
        ] {
            if present {
                new.set_varint(tag, old.last_varint(tag)?);
            }
        }
        if self.renamed {
            new.set_length_delimited(17, old.length_delimited(17)?.to_vec());
        }
        if !self.changed_slots.is_empty() {
            let mut slots = super::equipment_build_quick::equipment_slots(&self.body)?;
            slots.retain(|pos, _| self.changed_slots.contains(pos));
            super::equipment_build_quick::project_ship(&mut new, &slots)?;
        }
        if separate_weapons {
            new.fields.retain(|f| f.tag != 23);
        }
        if !self.changed_shadows.is_empty() || !self.shadow_settings.is_empty() {
            let shadows = old
                .repeated(24)
                .filter_map(|v| WireMessage::parse(v.as_bytes()?))
                .filter_map(|m| {
                    let key = u32::try_from(m.last_varint(1)?).ok()?;
                    if !self.changed_shadows.contains(&key) && !self.shadow_settings.contains(&key)
                    {
                        return None;
                    }
                    Some((key, u32::try_from(m.last_varint(2)?).ok()?))
                })
                .collect();
            crate::login::projection::project_shadow_skins(&mut new, &shadows)?;
        }
        self.body = new.encode();
        Some(())
    }
    pub(crate) fn energy(&self) -> Option<u32> {
        WireMessage::parse(&self.body)?
            .last_varint(6)?
            .try_into()
            .ok()
    }

    /// Adds affection up to the limit that the client also keeps to, and
    /// returns how many whole points were added.
    pub(crate) fn add_intimacy(&mut self, quarters: u32, max: u32) -> Option<u32> {
        let mut ship = WireMessage::parse(&self.body)?;
        let current = u32::try_from(ship.last_varint(11).unwrap_or_default()).ok()?;
        let limit = if ship.last_varint(16).is_some_and(|oath| oath != 0) {
            max
        } else {
            max.min(crate::ship::oath::REQUIRED_INTIMACY)
        };
        let room = limit.saturating_sub(current);
        let total = self.intimacy_quarters.unwrap_or_default() + quarters;
        let gained = (total / 4).min(room);
        self.intimacy_quarters = Some(total % 4).filter(|rest| *rest != 0 && gained < room);
        if gained != 0 {
            ship.set_varint(11, u64::from(current + gained));
            self.body = ship.encode();
            self.intimacy_changed = true;
        }
        Some(gained)
    }

    pub(crate) fn drop_combat_energy(&mut self) {
        self.combat_energy = None;
    }

    /// `change` gets the energy and whether the ship has taken the oath.
    pub(crate) fn update_energy(&mut self, change: impl FnOnce(u32, bool) -> u32) -> Option<()> {
        let mut ship = WireMessage::parse(&self.body)?;
        let energy = u32::try_from(ship.last_varint(6)?).ok()?;
        let changed = change(energy, ship.last_varint(16).is_some_and(|oath| oath != 0));
        if changed != energy {
            ship.set_varint(6, u64::from(changed));
            self.body = ship.encode();
        }
        Some(())
    }

    pub(crate) fn payload(
        &self,
        id: u32,
        weapons: Option<&crate::equipment::spweapon::SpWeaponState>,
    ) -> Option<Vec<u8>> {
        let Some((state, (&key, _))) = weapons
            .and_then(|state| Some((state, state.owners.iter().find(|(_, owner)| **owner == id)?)))
        else {
            return Some(self.body.clone());
        };
        let mut ship = WireMessage::parse(&self.body)?;
        ship.fields.insert(
            self.weapon_slot
                .unwrap_or(ship.fields.len())
                .min(ship.fields.len()),
            WireField {
                tag: 23,
                value: WireValue::LengthDelimited(state.weapons.get(&key)?.clone()),
            },
        );
        Some(ship.encode())
    }
}

pub type NormalTemplates = BTreeMap<u32, (Option<Origin>, Vec<u8>)>;

pub(crate) fn packet(
    slots: &[Slot],
    rows: &BTreeMap<u32, Row>,
    weapons: Option<&crate::equipment::spweapon::SpWeaponState>,
    normal: Option<&NormalTemplates>,
) -> Option<Vec<u8>> {
    let mut payload = Vec::new();
    for slot in slots {
        match slot {
            Slot::Field(bytes) => payload.extend(bytes),
            Slot::Ship(id) => payload.extend(
                WireMessage {
                    fields: vec![WireField {
                        tag: 1,
                        value: WireValue::LengthDelimited(
                            if let Some((_, bytes)) = normal.and_then(|s| s.get(id)) {
                                let mut row = rows.get(id)?.clone();
                                row.select_body(bytes.clone(), weapons.is_some())?;
                                row.payload(*id, weapons)?
                            } else {
                                rows.get(id)?.payload(*id, weapons)?
                            },
                        ),
                    }],
                }
                .encode(),
            ),
        }
    }
    Some(payload)
}

mod equipment;
mod ownership;
mod profile;
mod progress;
