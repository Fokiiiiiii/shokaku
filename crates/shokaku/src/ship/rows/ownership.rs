use super::*;
use prost::Message as _;

impl PlayerDocument {
    pub(crate) fn take_ship_writes(&mut self) -> std::io::Result<()> {
        if self.ship_layout.is_none() {
            return Ok(());
        }
        if self
            .retired_ships
            .iter()
            .chain(&self.ship_advancement_removed)
            .any(|id| self.ship_rows.contains_key(id))
        {
            self.prune_consumed_ship_rows();
        }
        let invalid = || std::io::Error::other("invalid updated ship");
        let acquisition = !self.regular_build_exchange_ships.is_empty()
            || self.gm.as_ref().is_some_and(|s| !s.ships.is_empty())
            || self
                .support_shop
                .as_ref()
                .is_some_and(|s| !s.ships.is_empty())
            || self.technology_research.as_ref().is_some_and(|s| {
                s.blueprint_ship.is_some() || !s.unlocked_blueprint_ships.is_empty()
            });
        if acquisition {
            self.migrate_built_ships().ok_or_else(invalid)?;
        }
        if acquisition
            || !self.ship_locks.is_empty()
            || !self.ship_preferences.is_empty()
            || !self.ship_names.is_empty()
            || !self.ship_skins.is_empty()
            || !self.ship_shadow_skins.is_empty()
            || !self.ship_shadows.is_empty()
            || !self.ship_oaths.is_empty()
            || !self.ship_development.is_empty()
            || !self.ship_advancement.is_empty()
            || !self.meta_ship_updates.is_empty()
            || !self.meta_ship_repairs.is_empty()
            || !self.ship_max_level_updates.is_empty()
            || !self.ship_equipment.is_empty()
            || !self.ship_equipment_upgrades.is_empty()
            || self
                .ship_equipment_build
                .as_ref()
                .is_some_and(|s| !s.ships.is_empty())
            || self
                .backyard
                .as_ref()
                .is_some_and(|s| !s.ship_intimacy.is_empty())
        {
            self.migrate_ship_profile().ok_or_else(invalid)?;
        }
        Ok(())
    }
    pub(crate) fn base_ship_count(&self) -> u64 {
        self.ship_layout
            .iter()
            .flatten()
            .flatten()
            .filter(|s| matches!(s, Slot::Ship(_)))
            .count() as u64
    }
    pub fn configure_account(
        &mut self,
        grant: Option<&crate::ship::grant::GrantPlan>,
        data: Option<&crate::player::gamedata::GameData>,
    ) -> std::io::Result<()> {
        use prost::Message;
        let invalid =
            || std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid current ship");
        if self.item_limits.is_some()
            && let Some((id, _)) = data.and_then(crate::activity::tasks::core_reward_config)
            && let Some((month, amount)) = self.tasks.as_mut().and_then(|t| t.take_legacy_limit())
        {
            let initial = self
                .item_limits
                .as_ref()
                .and_then(|rows| rows.get(&id))
                .filter(|r| r.month == month)
                .map_or(0, |r| r.count);
            self.store_limit(id, month, initial.saturating_add(amount));
        }
        if self.ship_layout.is_none() {
            return Ok(());
        }
        let configured: std::collections::BTreeSet<_> = grant
            .into_iter()
            .flat_map(|g| g.ships.iter().map(|s| s.id))
            .collect();
        let separate = self.ship_weapons().is_some();
        for id in self
            .normal_ship_templates
            .keys()
            .filter(|id| !configured.contains(id))
            .copied()
            .collect::<Vec<_>>()
        {
            let (origin, body) = self.normal_ship_templates.remove(&id).unwrap();
            let row = self.ship_rows.get_mut(&id).ok_or_else(invalid)?;
            row.select_body(body, separate).ok_or_else(invalid)?;
            row.origin = origin;
            row.grant_seed = None;
        }
        if let Some(plan) = grant {
            for ship in &plan.ships {
                if self.retired_ships.contains(&ship.id)
                    || self.ship_advancement_removed.contains(&ship.id)
                {
                    continue;
                }
                let bytes = ship.encode_to_vec();
                let seed = bytes.iter().fold(0xcbf29ce484222325u64, |h, b| {
                    (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
                });
                if let Some(row) = self.ship_rows.get_mut(&ship.id) {
                    if row.origin != Some(Origin::Grant) {
                        self.normal_ship_templates
                            .insert(ship.id, (row.origin, row.body.clone()));
                        row.origin = Some(Origin::Grant);
                    }
                    if row.grant_seed != Some(seed) {
                        row.select_body(bytes, separate).ok_or_else(invalid)?;
                        row.grant_seed = Some(seed);
                    }
                } else {
                    self.insert_ship(ship.id, bytes, Origin::Grant);
                    self.ship_rows.get_mut(&ship.id).unwrap().grant_seed = Some(seed);
                }
            }
            self.migrate_ship_profile().ok_or_else(invalid)?;
            self.store_training();
        }
        self.take_ship_writes()?;
        Ok(())
    }

    pub(crate) fn gm_ships(&self) -> impl Iterator<Item = (&u32, &Vec<u8>)> {
        self.ship_rows
            .iter()
            .filter(|(_, r)| r.origin == Some(Origin::Gm))
            .map(|(id, r)| (id, &r.body))
            .chain(self.gm.iter().flat_map(|gm| &gm.ships))
    }

    pub(crate) fn insert_gm_ship(&mut self, id: u32, bytes: Vec<u8>) {
        if self.ship_layout.is_none() {
            self.gm
                .get_or_insert_with(Default::default)
                .ships
                .insert(id, bytes);
        } else {
            self.insert_ship(id, bytes, Origin::Gm);
        }
    }

    pub(crate) fn store_blueprint(&mut self, group: u32, id: u32, bytes: Vec<u8>) -> Option<()> {
        let separated = self.ship_weapons().is_some();
        if self.ship_layout.is_some() {
            if let Some(row) = self.ship_rows.get_mut(&id) {
                row.replace_body(bytes, separated)?;
            } else {
                self.insert_ship(id, bytes, Origin::Research);
            }
            let research = self
                .technology_research
                .get_or_insert_with(Default::default);
            research.blueprint_ids.insert(group, id);
            research.unlocked_blueprint_ships.remove(&group);
        } else {
            self.technology_research
                .get_or_insert_with(Default::default)
                .unlocked_blueprint_ships
                .insert(group, bytes);
        }
        Some(())
    }

    /// Records a research ship that did not come from the shipyard as
    /// finished there, so that it can be strengthened and not built again.
    pub(crate) fn link_blueprint(
        &mut self,
        data: &crate::player::gamedata::GameData,
        ship: &crate::proto::Shipinfo,
    ) {
        let Some(group) = data
            .ship_template(ship.template_id)
            .map(|template| template.group_type)
            .filter(|group| data.is_blueprint(*group))
        else {
            return;
        };
        let separate = self.ship_layout.is_some();
        let research = self
            .technology_research
            .get_or_insert_with(Default::default);
        if research.unlocked(group) {
            return;
        }
        if separate {
            research.blueprint_ids.insert(group, ship.id);
        } else {
            research
                .unlocked_blueprint_ships
                .insert(group, ship.encode_to_vec());
        }
        research.blueprint_paused.remove(&group);
        if research.blueprint_id == group && !research.has_active_ship() {
            research.blueprint_id = 0;
            research.blueprint_started_at = 0;
        }
    }

    /// Links the research ships of older saves. Groups that the login
    /// snapshot or a research record already covers stay as they are.
    pub(crate) fn link_owned_blueprints(
        &mut self,
        data: &crate::player::gamedata::GameData,
        snapshot: &crate::login::snapshot::Snapshot,
    ) {
        let known: std::collections::BTreeSet<_> = snapshot
            .payload(63100)
            .and_then(|payload| crate::proto::Sc63100::decode(payload).ok())
            .map(|packet| {
                packet
                    .blueprint_list
                    .into_iter()
                    .filter(|row| row.ship_id != 0)
                    .map(|row| row.id)
                    .collect()
            })
            .unwrap_or_default();
        let mut ships = self
            .ship_rows
            .values()
            .filter_map(|row| crate::proto::Shipinfo::decode(row.body.as_slice()).ok())
            .filter(|ship| {
                data.ship_template(ship.template_id)
                    .is_some_and(|template| {
                        data.is_blueprint(template.group_type)
                            && !known.contains(&template.group_type)
                    })
            })
            .collect::<Vec<_>>();
        ships.sort_by_key(|ship| {
            let strength = ship.strength_list.first();
            std::cmp::Reverse((
                strength.map_or(0, |row| row.id),
                strength.map_or(0, |row| row.exp),
                ship.level,
                std::cmp::Reverse(ship.id),
            ))
        });
        for ship in &ships {
            self.link_blueprint(data, ship);
        }
    }

    pub(crate) fn built_ships(&self) -> impl Iterator<Item = (&u32, &Vec<u8>)> {
        self.ship_rows
            .iter()
            .filter(|(_, row)| row.origin == Some(Origin::Build))
            .map(|(id, row)| (id, &row.body))
            .chain(&self.regular_build_exchange_ships)
    }

    pub(crate) fn insert_built_ship(&mut self, id: u32, body: Vec<u8>) {
        self.insert_ship(id, body, Origin::Build);
    }

    pub fn reward_ships(&self) -> impl Iterator<Item = (&u32, &Vec<u8>)> {
        self.ship_rows
            .iter()
            .filter(|(_, r)| r.origin == Some(Origin::Reward))
            .map(|(id, r)| (id, &r.body))
            .chain(self.support_shop.iter().flat_map(|shop| &shop.ships))
    }

    pub(crate) fn insert_reward_ship(&mut self, id: u32, body: Vec<u8>) {
        self.insert_ship(id, body, Origin::Reward);
    }

    pub(super) fn insert_ship(&mut self, id: u32, body: Vec<u8>, origin: Origin) {
        if self.ship_layout.is_some() {
            self.ship_rows.insert(
                id,
                Row {
                    body,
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
                    origin: Some(origin),
                    weapon_slot: None,
                    locked_by_player: false,
                    preference_by_player: false,
                },
            );
        } else if origin == Origin::Build {
            self.regular_build_exchange_ships.insert(id, body);
        } else {
            self.support_shop
                .get_or_insert_with(Default::default)
                .ships
                .insert(id, body);
        }
    }

    pub(crate) fn migrate_built_ships(&mut self) -> Option<()> {
        if self.ship_layout.is_some() {
            if let Some(state) = &mut self.technology_research
                && let Some(bytes) = state.blueprint_ship.take()
            {
                if let Some(id) = WireMessage::parse(&bytes)
                    .and_then(|s| s.last_varint(1))
                    .and_then(|n| u32::try_from(n).ok())
                    && !self.retired_ships.contains(&id)
                    && !self.ship_advancement_removed.contains(&id)
                {
                    state.active_ship_id = Some(id);
                    let separate = self.ship_weapons().is_some();
                    if let Some(row) = self.ship_rows.get_mut(&id) {
                        row.replace_body(bytes, separate)?;
                    } else {
                        self.insert_ship(id, bytes, Origin::Research);
                    }
                } else {
                    state.blueprint_ship = Some(bytes);
                }
            }
            if let Some(gm) = &mut self.gm {
                for (id, bytes) in std::mem::take(&mut gm.ships) {
                    if !self.ship_rows.contains_key(&id)
                        && !self.retired_ships.contains(&id)
                        && !self.ship_advancement_removed.contains(&id)
                    {
                        self.insert_gm_ship(id, bytes);
                    }
                }
            }
            if let Some(state) = &mut self.technology_research {
                for (group, bytes) in std::mem::take(&mut state.unlocked_blueprint_ships) {
                    let id = WireMessage::parse(&bytes)
                        .and_then(|m| m.last_varint(1))
                        .and_then(|n| n.try_into().ok());
                    if let Some(id) = id
                        && !self.retired_ships.contains(&id)
                        && !self.ship_advancement_removed.contains(&id)
                    {
                        self.store_blueprint(group, id, bytes)?;
                    } else {
                        self.technology_research
                            .as_mut()
                            .unwrap()
                            .unlocked_blueprint_ships
                            .insert(group, bytes);
                    }
                }
            }
            if let Some(shop) = &mut self.support_shop {
                for (id, bytes) in std::mem::take(&mut shop.ships) {
                    if !self.ship_rows.contains_key(&id)
                        && !self.regular_build_exchange_ships.contains_key(&id)
                        && !self.retired_ships.contains(&id)
                        && !self.ship_advancement_removed.contains(&id)
                    {
                        self.insert_reward_ship(id, bytes);
                    }
                }
            }
            for (id, bytes) in std::mem::take(&mut self.regular_build_exchange_ships) {
                if !self.ship_rows.contains_key(&id) {
                    self.insert_built_ship(id, bytes);
                }
            }
        }
        Some(())
    }

    pub(crate) fn migrate_ship_profile(&mut self) -> Option<()> {
        if self.ship_layout.is_some() {
            for (id, bytes) in std::mem::take(&mut self.meta_ship_updates) {
                if !self.retired_ships.contains(&id) && !self.ship_advancement_removed.contains(&id)
                {
                    self.write_meta_ship(id, bytes)?;
                }
            }
        }
        self.store_intimacy()?;
        if self.ship_layout.is_some() {
            let absent = self
                .ship_advancement
                .keys()
                .filter(|id| {
                    !self.ship_rows.contains_key(id)
                        && !self.retired_ships.contains(id)
                        && !self.ship_advancement_removed.contains(id)
                })
                .copied()
                .collect::<Vec<_>>();
            for id in absent {
                let bytes = self.ship_advancement.remove(&id)?;
                self.insert_ship(id, bytes, Origin::Detached);
                self.ship_rows.get_mut(&id)?.advanced = true;
            }
        }
        self.strip_ship_selections();
        for id in self.ship_rows.keys().copied().collect::<Vec<_>>() {
            if let Some(n) = self.ship_locks.remove(&id) {
                self.set_ship_lock(id, n)?;
            }
            if let Some(n) = self.ship_preferences.remove(&id).filter(|v| *v <= 1) {
                self.set_ship_preference(id, n)?;
            }
            self.store_ship_skin(id)?;
            if self.ship_shadows.contains_key(&id) || self.ship_shadow_skins.contains_key(&id) {
                self.store_shadow_skins(id)?;
            }
            if let Some(bytes) = self.ship_advancement.remove(&id)
                && !self.ship_rows[&id].meta_updated
            {
                self.advance_ship(id, bytes)?;
            }
            if let Some(ship) = self.ship_development.get(&id).and_then(|bytes| {
                <crate::proto::Shipinfo as prost::Message>::decode(bytes.as_slice()).ok()
            }) {
                self.develop_ship(id, &ship)?;
            }
            if let Some(name) = self.ship_names.remove(&id) {
                self.rename_ship(id, name);
            }
            if let Some(time) = self.ship_oaths.remove(&id) {
                self.marry_ship(id, time);
            }
            self.store_ship_limits(id)?;
            if self.ship_equipment_upgrades.contains_key(&id)
                || self.ship_equipment.contains_key(&id)
                || self
                    .ship_equipment_build
                    .as_ref()
                    .is_some_and(|state| state.ships.contains_key(&id))
            {
                self.store_ship_slots(id)?;
            }
        }
        Some(())
    }

    pub(crate) fn prune_consumed_ship_rows(&mut self) {
        let Some(layout) = &mut self.ship_layout else {
            return;
        };
        let consumed = |id: &u32| {
            self.retired_ships.contains(id) || self.ship_advancement_removed.contains(id)
        };
        if let Some(research) = &mut self.technology_research {
            research.blueprint_ids.retain(|group, id| {
                if consumed(id)
                    && let Some(row) = self.ship_rows.get(id)
                {
                    research
                        .unlocked_blueprint_ships
                        .insert(*group, row.body.clone());
                    return false;
                }
                true
            });
        }
        self.ship_rows.retain(|id, _| !consumed(id));
        self.normal_ship_templates.retain(|id, _| !consumed(id));
        for slots in layout {
            slots.retain(|slot| !matches!(slot, Slot::Ship(id) if consumed(id)));
        }
    }
}
