use super::snapshot::Snapshot;
use crate::player::document::PlayerDocument;
use crate::ship::grant::GrantPlan;
use prost::Message;
use shokaku_core::proto::Sc12201;
use shokaku_core::wire::WireMessage;
use std::collections::BTreeSet;

pub struct ShipView {
    pub equipment_upgrades: std::collections::BTreeMap<u32, u32>,
    pub equipment:
        std::collections::BTreeMap<u32, crate::ship::equipment_build_quick::EquippedItem>,
    pub id: u32,
    pub template_id: u32,
    pub intimacy: u32,
    pub owned_phantoms: BTreeSet<u32>,
    pub name: Option<String>,
    pub name_override: Option<String>,
    pub rename_time: u32,
    pub rename_time_override: Option<u32>,
    pub proposed: bool,
    pub oath_time: Option<u32>,
    pub locked: Option<bool>,
    pub preference: Option<u32>,
    pub skin_id: Option<u32>,
    pub skin_shadow: Option<u32>,
    pub phantoms: Option<Vec<u32>>,
    pub effective_locked: bool,
    pub effective_preference: u32,
    pub current_skin_id: u32,
    pub skin_shadow_list: std::collections::BTreeMap<u32, u32>,
}

pub struct Roster<'a> {
    snapshot: &'a Snapshot,
    doc: &'a PlayerDocument,
    grant: Option<&'a GrantPlan>,
    owned: BTreeSet<u32>,
}

impl<'a> Roster<'a> {
    pub fn new(
        snapshot: &'a Snapshot,
        grant: Option<&'a GrantPlan>,
        doc: &'a PlayerDocument,
    ) -> Self {
        let base = grant.map_or_else(
            || {
                if doc.ship_layout.is_some() {
                    doc.ship_rows
                        .iter()
                        .filter(|(_, r)| r.origin != Some(crate::ship::rows::Origin::Grant))
                        .map(|(id, _)| *id)
                        .collect()
                } else {
                    snapshot.owned_ship_ids().clone()
                }
            },
            |g| g.ships.iter().map(|s| s.id).collect(),
        );
        Self {
            snapshot,
            grant,
            doc,
            owned: Self::effective_owned_ids(base, doc),
        }
    }

    pub(crate) fn effective_owned_ids(
        mut owned: BTreeSet<u32>,
        doc: &PlayerDocument,
    ) -> BTreeSet<u32> {
        if let Some(research) = &doc.technology_research {
            owned.extend(research.blueprint_ships().filter_map(|bytes| {
                crate::proto::Shipinfo::decode(bytes.as_slice())
                    .ok()
                    .map(|ship| ship.id)
            }));
        }
        owned.extend(doc.regular_build_exchange_ships.keys().copied());
        owned.extend(
            doc.ship_rows
                .iter()
                .filter(|(_, row)| {
                    row.origin.is_some() && row.origin != Some(crate::ship::rows::Origin::Grant)
                })
                .map(|(id, _)| *id),
        );
        if let Some(gm) = &doc.gm {
            owned.extend(gm.ships.keys().copied());
        }
        if let Some(support_shop) = &doc.support_shop {
            owned.extend(support_shop.ships.keys().copied());
        }
        owned.extend(doc.meta_ship_updates.keys().copied());
        owned.extend(doc.ship_advancement.keys().copied());
        owned.retain(|id| !doc.retired_ships.contains(id));
        for id in &doc.ship_advancement_removed {
            owned.remove(id);
        }
        owned
    }

    pub fn owned_ids(&self) -> &BTreeSet<u32> {
        &self.owned
    }
    pub(crate) fn current_row(&self, id: u32) -> bool {
        let d = self.doc;
        (self.grant.is_none()
            || d.ship_rows
                .get(&id)
                .is_some_and(|r| r.origin == Some(crate::ship::rows::Origin::Grant))
            || self
                .grant
                .is_some_and(|g| !g.ships.iter().any(|s| s.id == id)))
            && d.ship_rows.contains_key(&id)
            && !d.ship_advancement.contains_key(&id)
            && !d.ship_development.contains_key(&id)
            && !d.meta_ship_updates.contains_key(&id)
            && !d.ship_skins.contains_key(&id)
            && !d.ship_names.contains_key(&id)
            && !d.ship_oaths.contains_key(&id)
            && !d.ship_locks.contains_key(&id)
            && !d.ship_preferences.contains_key(&id)
            && !d.ship_shadows.contains_key(&id)
            && !d.ship_shadow_skins.contains_key(&id)
            && !d.ship_equipment_upgrades.contains_key(&id)
            && !d.ship_equipment.contains_key(&id)
            && !d
                .ship_equipment_build
                .as_ref()
                .is_some_and(|s| s.ships.contains_key(&id))
            && !d
                .backyard
                .as_ref()
                .is_some_and(|s| s.ship_intimacy.contains_key(&id))
    }
    pub(crate) fn current_selections(&self, id: u32) -> Option<impl Iterator<Item = u32> + '_> {
        Some(
            self.doc
                .random_flagship
                .as_ref()?
                .ships
                .iter()
                .filter(move |s| s.ship_id == id)
                .map(|s| s.shadow),
        )
    }
    pub fn document_ship_equipment(
        &self,
        id: u32,
    ) -> Option<&std::collections::BTreeMap<u32, u32>> {
        self.doc.ship_equipment.get(&id)
    }
    pub fn development_ship(&self, id: u32) -> Option<&[u8]> {
        self.doc.ship_development.get(&id).map(Vec::as_slice)
    }
    pub fn is_retired(&self, id: u32) -> bool {
        self.doc.retired_ships.contains(&id)
    }
    pub fn is_removed(&self, id: u32) -> bool {
        self.doc.ship_advancement_removed.contains(&id)
    }
    pub(crate) fn is_base_ship(&self, id: u32) -> bool {
        self.grant.map_or_else(
            || {
                if self.doc.ship_layout.is_some() {
                    self.doc
                        .ship_rows
                        .get(&id)
                        .is_some_and(|row| row.origin.is_none())
                } else {
                    self.snapshot.owned_ship_ids().contains(&id)
                }
            },
            |plan| plan.ships.iter().any(|ship| ship.id == id),
        )
    }
    pub fn advancement_bytes(&self, id: u32) -> Option<&[u8]> {
        self.doc
            .ship_advancement
            .get(&id)
            .map(Vec::as_slice)
            .or_else(|| {
                self.grant.and_then(|_| {
                    self.doc
                        .ship_rows
                        .get(&id)
                        .filter(|r| r.advanced || r.developed || r.meta_updated)
                        .map(|r| r.body.as_slice())
                })
            })
    }
    pub(crate) fn ship_update(&self, id: u32) -> Option<&[u8]> {
        self.doc
            .meta_ship_updates
            .get(&id)
            .map(Vec::as_slice)
            .or_else(|| self.advancement_bytes(id))
    }
    pub fn ship_bytes(&self, id: u32) -> Option<Vec<u8>> {
        let bytes = self.stored_ship_bytes(id)?;
        if let Some(mut ship) = WireMessage::parse(&bytes)
            && crate::ship::equipment_build_quick::fill_empty_wire_slots(&mut ship)
        {
            return Some(ship.encode());
        }
        Some(bytes)
    }

    /// The ship as saved. Saves can hold fewer equipment entries than slots.
    fn stored_ship_bytes(&self, id: u32) -> Option<Vec<u8>> {
        if !self.owned.contains(&id) {
            return None;
        }
        if self.current_row(id) {
            return self
                .doc
                .ship_rows
                .get(&id)?
                .payload(id, self.doc.ship_weapons());
        }
        let mut bytes = if let Some(bytes) = self.ship_update(id) {
            bytes.to_vec()
        } else if let Some(row) = self
            .doc
            .ship_rows
            .get(&id)
            .filter(|r| r.origin == Some(crate::ship::rows::Origin::Grant))
        {
            row.payload(id, self.doc.ship_weapons())?
        } else if let Some(bytes) = self
            .grant
            .and_then(|grant| grant.ships.iter().find(|ship| ship.id == id))
            .map(Message::encode_to_vec)
        {
            bytes
        } else if let Some(bytes) = self.doc.technology_research.as_ref().and_then(|research| {
            research.blueprint_ships().find(|bytes| {
                crate::proto::Shipinfo::decode(bytes.as_slice()).is_ok_and(|ship| ship.id == id)
            })
        }) {
            bytes.clone()
        } else if let Some(bytes) = self.doc.gm.as_ref().and_then(|gm| gm.ships.get(&id)) {
            bytes.clone()
        } else if let Some(bytes) = self.doc.regular_build_exchange_ships.get(&id) {
            bytes.clone()
        } else if let Some(bytes) = self
            .doc
            .support_shop
            .as_ref()
            .and_then(|state| state.ships.get(&id))
        {
            bytes.clone()
        } else if self.doc.ship_layout.is_some() {
            self.doc
                .ship_rows
                .get(&id)?
                .payload(id, self.doc.ship_weapons())?
        } else {
            self.snapshot.ship_index().get(&id)?.clone()
        };
        if let Some(progress) = self
            .doc
            .ship_development
            .get(&id)
            .and_then(|bytes| crate::proto::Shipinfo::decode(bytes.as_slice()).ok())
        {
            let base = super::snapshot::normalize_snapshot_ship(&bytes)?;
            let mut ship = crate::proto::Shipinfo::decode(base.as_slice()).ok()?;
            ship.template_id = progress.template_id;
            ship.transform_list = progress.transform_list;
            ship.strength_list = progress.strength_list;
            ship.skill_id_list = progress.skill_id_list;
            ship.skin_id = progress.skin_id;
            bytes = ship.encode_to_vec();
        }
        Some(bytes)
    }
    pub(crate) fn effective_ship(&self, id: u32) -> Option<crate::proto::Shipinfo> {
        let raw = crate::login::snapshot::normalize_snapshot_ship(&self.ship_bytes(id)?)?;
        let mut ship = crate::proto::Shipinfo::decode(raw.as_slice()).ok()?;
        if let Some(progress) = self
            .doc
            .academy
            .as_ref()
            .and_then(|state| state.ship_updates.get(&id))
            .and_then(|bytes| crate::proto::Shipinfo::decode(bytes.as_slice()).ok())
        {
            ship.skill_id_list = progress.skill_id_list;
        }
        if let Some(slots) = crate::ship::equipment_build_quick::effective_slots(self, self.doc, id)
        {
            ship.equip_info_list = (1..=slots.keys().copied().max().unwrap_or(0))
                .map(|slot| {
                    slots
                        .get(&slot)
                        .map_or_else(crate::proto::EquipskinInfo::default, |item| {
                            crate::proto::EquipskinInfo {
                                id: item.id,
                                skin_id: item.skin_id,
                            }
                        })
                })
                .collect();
        }
        Some(ship)
    }

    pub fn ship(&self, id: u32) -> Option<ShipView> {
        let bytes = self.ship_bytes(id)?;
        let ship = WireMessage::parse(&bytes)?;
        let number = |tag| {
            ship.last_varint(tag)
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or_default()
        };
        let intimacy = self.doc.saved_intimacy(id).unwrap_or_else(|| number(11));
        let saved_name = self.doc.saved_name(id);
        let progress = saved_name.as_ref();
        let saved_skin = self.doc.saved_skin(id);
        let skin = saved_skin.as_ref();
        let phantoms = self.doc.random_flagship.as_ref().map(|setting| {
            setting
                .ships
                .iter()
                .filter(|selected| selected.ship_id == id)
                .map(|selected| selected.shadow)
                .collect()
        });
        let mut shadows: std::collections::BTreeMap<u32, u32> = ship
            .repeated(24)
            .filter_map(|v| v.as_bytes())
            .filter_map(WireMessage::parse)
            .filter_map(|v| {
                Some((
                    u32::try_from(v.last_varint(1)?).ok()?,
                    u32::try_from(v.last_varint(2)?).ok()?,
                ))
            })
            .collect();
        let unlocked = self.doc.saved_shadow_unlocks(id);
        for &shadow in &unlocked {
            shadows.entry(shadow).or_insert(0);
        }
        let mut current_skin_id = number(15);
        if let Some(skin) = skin {
            if skin.skin_shadow == 0 {
                current_skin_id = skin.skin_id;
            } else {
                shadows.insert(skin.skin_shadow, skin.skin_id);
            }
        }
        shadows.extend(self.doc.saved_shadow_skins(id)?);
        Some(ShipView {
            equipment_upgrades: self
                .doc
                .ship_equipment_upgrades
                .get(&id)
                .cloned()
                .unwrap_or_default(),
            equipment: if self.grant.is_some() && !self.current_row(id) {
                self.doc.saved_ship_slots(id)?
            } else {
                self.doc
                    .ship_equipment_build
                    .as_ref()
                    .and_then(|s| s.ships.get(&id))
                    .cloned()
                    .unwrap_or_default()
            },
            id,
            template_id: number(2),
            intimacy,
            owned_phantoms: std::iter::once(0)
                .chain(unlocked)
                .chain(
                    ship.repeated(24)
                        .filter_map(|v| v.as_bytes())
                        .filter_map(WireMessage::parse)
                        .filter_map(|v| v.last_varint(1))
                        .filter_map(|v| u32::try_from(v).ok()),
                )
                .collect(),
            name: progress.map(|p| p.name.clone()).or_else(|| {
                ship.length_delimited(17)
                    .and_then(|v| String::from_utf8(v.to_vec()).ok())
            }),
            name_override: progress.map(|p| p.name.clone()),
            rename_time_override: progress.map(|p| p.rename_time),
            rename_time: progress.map_or_else(|| number(18), |p| p.rename_time.max(number(18))),
            proposed: number(16) != 0 || self.doc.saved_oath(id).is_some(),
            oath_time: self.doc.saved_oath(id),
            locked: self.doc.saved_lock(id),
            preference: self.doc.saved_preference(id),
            skin_id: skin.map(|s| s.skin_id),
            skin_shadow: skin.map(|s| s.skin_shadow),
            phantoms,
            effective_locked: self.doc.saved_lock(id).unwrap_or(number(8) != 0),
            effective_preference: self.doc.saved_preference(id).unwrap_or(number(20)),
            current_skin_id,
            skin_shadow_list: shadows,
        })
    }
    pub(crate) fn owned_ship_templates(&self) -> BTreeSet<u32> {
        let unchanged = |id: u32| {
            self.owned.contains(&id)
                && !self.doc.ship_advancement.contains_key(&id)
                && !self.doc.ship_development.contains_key(&id)
        };
        let (base_ids, mut templates): (BTreeSet<_>, BTreeSet<_>) = if let Some(grant) = self.grant
        {
            (
                grant.ships.iter().map(|ship| ship.id).collect(),
                grant
                    .ships
                    .iter()
                    .filter(|ship| unchanged(ship.id))
                    .map(|ship| ship.template_id)
                    .collect(),
            )
        } else if self.doc.ship_layout.is_some() {
            let templates = self
                .doc
                .ship_rows
                .iter()
                .filter_map(|(id, row)| {
                    unchanged(*id).then_some(())?;
                    WireMessage::parse(&row.body)?
                        .last_varint(2)?
                        .try_into()
                        .ok()
                })
                .collect();
            (self.doc.ship_rows.keys().copied().collect(), templates)
        } else {
            let templates = self
                .snapshot
                .ship_index()
                .iter()
                .filter(|(id, _)| unchanged(**id))
                .filter_map(|(_, b)| WireMessage::parse(b)?.last_varint(2)?.try_into().ok())
                .collect();
            (self.snapshot.owned_ship_ids().clone(), templates)
        };
        templates.extend(
            self.owned
                .iter()
                .copied()
                .filter(|id| !base_ids.contains(id) || !unchanged(*id))
                .filter_map(|id| self.ship(id).map(|ship| ship.template_id)),
        );
        templates
    }

    pub fn ships(&self) -> impl Iterator<Item = ShipView> + '_ {
        self.owned.iter().filter_map(|id| self.ship(*id))
    }
    pub fn owned_skin_ids(&self, now: u32) -> Option<BTreeSet<u32>> {
        let mut owned: BTreeSet<u32> = if let Some(grant) = self.grant {
            grant
                .skins
                .iter()
                .filter(|(_, time)| *time == 0 || *time > now)
                .map(|(id, _)| *id)
                .collect()
        } else {
            if self.doc.skin_order.is_some() {
                self.doc
                    .skin_entitlements
                    .iter()
                    .filter_map(|(&id, &time)| (time == 0 || time > now).then_some(id))
                    .chain(
                        self.doc
                            .skin_order
                            .iter()
                            .flatten()
                            .filter_map(|s| match s {
                                crate::ship::skin_rows::Slot::Additional(id, time)
                                    if *time == 0 || *time > now =>
                                {
                                    Some(*id)
                                }
                                _ => None,
                            }),
                    )
                    .collect()
            } else {
                Sc12201::decode(self.snapshot.payload(12201)?)
                    .ok()?
                    .skin_list
                    .iter()
                    .filter(|s| s.time == 0 || s.time > now)
                    .map(|s| s.id)
                    .collect()
            }
        };
        if let Some(shop) = &self.doc.mini_game_shop {
            owned.extend(shop.skin_rewards.iter().copied());
        }
        if let Some(gm) = &self.doc.gm {
            owned.extend(gm.skins.iter().copied());
        }
        if let Some(shop) = &self.doc.normal_shop {
            owned.extend(
                shop.rental_skins
                    .iter()
                    .filter_map(|(&id, &time)| (time > now).then_some(id)),
            );
        }
        Some(owned)
    }
}
