use super::snapshot::Snapshot;
use crate::player::document::PlayerDocument;
use crate::ship_grant::GrantPlan;
use prost::Message;
use shokaku_core::proto::Sc12201;
use shokaku_core::wire::WireMessage;
use std::collections::BTreeSet;

pub struct ShipView {
    pub equipment_upgrades: std::collections::BTreeMap<u32, u32>,
    pub equipment: std::collections::BTreeMap<u32, crate::ship_equipment_build_quick::EquippedItem>,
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
        let mut owned = grant.map_or_else(
            || snapshot.owned_ship_ids().clone(),
            |g| g.ships.iter().map(|s| s.id).collect(),
        );
        if let Some(research) = &doc.technology_research {
            owned.extend(
                research
                    .unlocked_blueprint_ships
                    .values()
                    .filter_map(|bytes| {
                        crate::proto::Shipinfo::decode(bytes.as_slice())
                            .ok()
                            .map(|ship| ship.id)
                    }),
            );
        }
        owned.extend(doc.regular_build_exchange_ships.keys().copied());
        if let Some(support_shop) = &doc.support_shop {
            owned.extend(support_shop.ships.keys().copied());
        }
        owned.retain(|id| !doc.retired_ships.contains(id));
        owned.extend(doc.ship_advancement.keys().copied());
        for id in &doc.ship_advancement_removed {
            owned.remove(id);
        }
        Self {
            snapshot,
            grant,
            doc,
            owned,
        }
    }
    pub fn owned_ids(&self) -> &BTreeSet<u32> {
        &self.owned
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
    pub fn advancement_bytes(&self, id: u32) -> Option<&[u8]> {
        self.doc.ship_advancement.get(&id).map(Vec::as_slice)
    }
    pub fn ship_bytes(&self, id: u32) -> Option<Vec<u8>> {
        if !self.owned.contains(&id) {
            return None;
        }
        let mut bytes = if let Some(bytes) = self.doc.ship_advancement.get(&id) {
            bytes.clone()
        } else if let Some(bytes) = self
            .grant
            .and_then(|grant| grant.ships.iter().find(|ship| ship.id == id))
            .map(Message::encode_to_vec)
        {
            bytes
        } else if let Some(bytes) = self.doc.technology_research.as_ref().and_then(|research| {
            research.unlocked_blueprint_ships.values().find(|bytes| {
                crate::proto::Shipinfo::decode(bytes.as_slice()).is_ok_and(|ship| ship.id == id)
            })
        }) {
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
        } else {
            self.snapshot
                .frames
                .iter()
                .filter(|frame| matches!(frame.packet_id, 12001 | 12010))
                .find_map(|frame| {
                    WireMessage::parse(&frame.payload)?
                        .repeated(1)
                        .filter_map(|value| value.as_bytes())
                        .find_map(|bytes| {
                            let ship = WireMessage::parse(bytes)?;
                            (ship.last_varint(1) == Some(u64::from(id))).then(|| bytes.to_vec())
                        })
                })?
        };
        if let Some(progress) = self
            .doc
            .ship_development
            .get(&id)
            .and_then(|bytes| crate::proto::Shipinfo::decode(bytes.as_slice()).ok())
        {
            let mut ship = crate::proto::Shipinfo::decode(bytes.as_slice()).ok()?;
            ship.template_id = progress.template_id;
            ship.transform_list = progress.transform_list;
            ship.strength_list = progress.strength_list;
            ship.skill_id_list = progress.skill_id_list;
            ship.skin_id = progress.skin_id;
            bytes = ship.encode_to_vec();
        }
        Some(bytes)
    }
    pub fn ship(&self, id: u32) -> Option<ShipView> {
        let bytes = self.ship_bytes(id)?;
        let ship = WireMessage::parse(&bytes)?;
        let number = |tag| {
            ship.last_varint(tag)
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or_default()
        };
        let intimacy = self
            .doc
            .backyard
            .as_ref()
            .and_then(|state| state.ship_intimacy.get(&id).copied())
            .unwrap_or_else(|| number(11));
        let progress = self.doc.ship_names.get(&id);
        let skin = self.doc.ship_skins.get(&id);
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
        if let Some(unlocked) = self.doc.ship_shadows.get(&id) {
            for &shadow in unlocked {
                shadows.entry(shadow).or_insert(0);
            }
        }
        let mut current_skin_id = number(15);
        if let Some(skin) = skin {
            if skin.skin_shadow == 0 {
                current_skin_id = skin.skin_id;
            } else {
                shadows.insert(skin.skin_shadow, skin.skin_id);
            }
        }
        if let Some(overrides) = self.doc.ship_shadow_skins.get(&id) {
            shadows.extend(overrides);
        }
        Some(ShipView {
            equipment_upgrades: self
                .doc
                .ship_equipment_upgrades
                .get(&id)
                .cloned()
                .unwrap_or_default(),
            equipment: self
                .doc
                .ship_equipment_build
                .as_ref()
                .and_then(|state| state.ships.get(&id))
                .cloned()
                .unwrap_or_default(),
            id,
            template_id: number(2),
            intimacy,
            owned_phantoms: std::iter::once(0)
                .chain(
                    self.doc
                        .ship_shadows
                        .get(&id)
                        .into_iter()
                        .flatten()
                        .copied(),
                )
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
            proposed: number(16) != 0 || self.doc.ship_oaths.contains_key(&id),
            oath_time: self.doc.ship_oaths.get(&id).copied(),
            locked: self.doc.ship_locks.get(&id).copied(),
            preference: self.doc.ship_preferences.get(&id).copied(),
            skin_id: skin.map(|s| s.skin_id),
            skin_shadow: skin.map(|s| s.skin_shadow),
            phantoms,
            effective_locked: self
                .doc
                .ship_locks
                .get(&id)
                .copied()
                .unwrap_or(number(8) != 0),
            effective_preference: self
                .doc
                .ship_preferences
                .get(&id)
                .copied()
                .unwrap_or(number(20)),
            current_skin_id,
            skin_shadow_list: shadows,
        })
    }
    pub fn ships(&self) -> impl Iterator<Item = ShipView> + '_ {
        self.owned.iter().filter_map(|id| self.ship(*id))
    }
    pub fn owned_skin_ids(&self, now: u32) -> Option<BTreeSet<u32>> {
        if let Some(grant) = self.grant {
            Some(
                grant
                    .skins
                    .iter()
                    .filter(|(_, time)| *time == 0 || *time > now)
                    .map(|(id, _)| *id)
                    .collect(),
            )
        } else {
            let skins = Sc12201::decode(self.snapshot.payload(12201)?).ok()?;
            Some(
                skins
                    .skin_list
                    .iter()
                    .filter(|s| s.time == 0 || s.time > now)
                    .map(|s| s.id)
                    .collect(),
            )
        }
    }
}
