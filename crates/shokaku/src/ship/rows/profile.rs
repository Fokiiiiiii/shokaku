use super::*;

impl PlayerDocument {
    pub fn saved_shadow_unlocks(&self, id: u32) -> std::collections::BTreeSet<u32> {
        self.ship_rows
            .get(&id)
            .into_iter()
            .flat_map(|r| r.changed_shadows.iter())
            .chain(self.ship_shadows.get(&id).into_iter().flatten())
            .copied()
            .collect()
    }
    pub fn saved_shadow_skins(&self, id: u32) -> Option<BTreeMap<u32, u32>> {
        let mut skins = BTreeMap::new();
        if let Some(row) = self.ship_rows.get(&id) {
            for v in WireMessage::parse(&row.body)?.repeated(24) {
                let pair = WireMessage::parse(v.as_bytes()?)?;
                let key = u32::try_from(pair.last_varint(1)?).ok()?;
                if row.shadow_settings.contains(&key) {
                    skins.insert(key, pair.last_varint(2)?.try_into().ok()?);
                }
            }
        }
        if let Some(old) = self.ship_shadow_skins.get(&id) {
            skins.extend(old);
        }
        Some(skins)
    }
    pub(crate) fn store_shadow_skins(&mut self, id: u32) -> Option<()> {
        let Some(row) = self.ship_rows.get_mut(&id) else {
            return Some(());
        };
        let mut values = BTreeMap::new();
        let mut ship = WireMessage::parse(&row.body)?;
        for &key in self.ship_shadows.get(&id).into_iter().flatten() {
            row.changed_shadows.insert(key);
            let has = ship
                .repeated(24)
                .filter_map(|v| v.as_bytes().and_then(WireMessage::parse))
                .any(|m| m.last_varint(1) == Some(key.into()));
            if !has {
                values.insert(key, 0);
            }
        }
        if let Some(skin) = self.ship_skins.get(&id).filter(|s| s.skin_shadow != 0) {
            values.insert(skin.skin_shadow, skin.skin_id);
        }
        if let Some(saved) = self.ship_shadow_skins.get(&id) {
            values.extend(saved);
            row.shadow_settings.extend(saved.keys().copied());
        }
        crate::login::projection::project_shadow_skins(&mut ship, &values)?;
        row.body = ship.encode();
        self.ship_shadows.remove(&id);
        self.ship_shadow_skins.remove(&id);
        Some(())
    }

    pub(crate) fn strip_ship_selections(&mut self) {
        if self.random_flagship.is_none() {
            return;
        }
        for row in self.ship_rows.values_mut() {
            if let Some(mut ship) = WireMessage::parse(&row.body)
                && ship.fields.iter().any(|f| f.tag == 25)
            {
                ship.fields.retain(|f| f.tag != 25);
                row.body = ship.encode();
            }
        }
    }

    pub fn saved_skin(&self, id: u32) -> Option<crate::player::document::ShipSkin> {
        self.ship_skins.get(&id).cloned().or_else(|| {
            let row = self.ship_rows.get(&id).filter(|r| r.skin_changed)?;
            let ship = WireMessage::parse(&row.body)?;
            Some(crate::player::document::ShipSkin {
                skin_id: if row.selected_shadow == 0 {
                    ship.last_varint(15)?
                } else {
                    ship.repeated(24)
                        .filter_map(|v| WireMessage::parse(v.as_bytes()?))
                        .find(|v| v.last_varint(1) == Some(row.selected_shadow.into()))?
                        .last_varint(2)?
                }
                .try_into()
                .ok()?,
                skin_shadow: row.selected_shadow,
            })
        })
    }

    pub fn saved_intimacy(&self, id: u32) -> Option<u32> {
        self.backyard
            .as_ref()
            .and_then(|d| d.ship_intimacy.get(&id).copied())
            .or_else(|| {
                let row = self.ship_rows.get(&id).filter(|r| r.intimacy_changed)?;
                WireMessage::parse(&row.body)?
                    .last_varint(11)?
                    .try_into()
                    .ok()
            })
    }

    pub(crate) fn store_ship_skin(&mut self, id: u32) -> Option<()> {
        if let Some(row) = self.ship_rows.get_mut(&id)
            && let Some(skin) = self.ship_skins.get(&id)
        {
            let mut ship = WireMessage::parse(&row.body)?;
            if skin.skin_shadow == 0 {
                ship.set_varint(15, skin.skin_id.into());
            } else {
                crate::login::projection::project_shadow_skins(
                    &mut ship,
                    &[(skin.skin_shadow, skin.skin_id)].into(),
                )?;
                row.changed_shadows.insert(skin.skin_shadow);
            }
            row.body = ship.encode();
            row.skin_changed = true;
            row.selected_shadow = skin.skin_shadow;
            self.ship_skins.remove(&id);
        }
        Some(())
    }

    pub(crate) fn store_intimacy(&mut self) -> Option<()> {
        if let Some(dorm) = &mut self.backyard {
            for (id, n) in std::mem::take(&mut dorm.ship_intimacy) {
                if let Some(row) = self.ship_rows.get_mut(&id) {
                    let mut ship = WireMessage::parse(&row.body)?;
                    ship.set_varint(11, n.into());
                    row.body = ship.encode();
                    row.intimacy_changed = true;
                } else {
                    dorm.ship_intimacy.insert(id, n);
                }
            }
        }
        Some(())
    }

    /// Raises the ships that older versions created with no affection. Their
    /// rows hold only what they gained since, so the starting value is added
    /// to it. Ships from the login snapshot or a grant file keep their value.
    pub(crate) fn add_missing_intimacy(&mut self) -> Option<()> {
        let start = crate::ship::grant::NEW_SHIP_INTIMACY;
        for (id, row) in &mut self.ship_rows {
            if !matches!(
                row.origin,
                Some(Origin::Build | Origin::Reward | Origin::Research | Origin::Meta)
            ) {
                continue;
            }
            let mut ship = WireMessage::parse(&row.body)?;
            let saved = u32::try_from(ship.last_varint(11).unwrap_or_default()).ok()?;
            if saved < start {
                ship.set_varint(11, (saved + start).into());
                row.body = ship.encode();
                row.intimacy_changed = true;
            }
            if let Some(academy) = &mut self.academy
                && let Some(value) = academy.world_intimacy.get_mut(id)
                && *value < start
            {
                *value += start;
            }
        }
        Some(())
    }

    pub fn saved_name(&self, id: u32) -> Option<crate::player::document::ShipProgress> {
        self.ship_names.get(&id).cloned().or_else(|| {
            let row = self.ship_rows.get(&id).filter(|row| row.renamed)?;
            let ship = WireMessage::parse(&row.body)?;
            Some(crate::player::document::ShipProgress {
                name: String::from_utf8(ship.length_delimited(17)?.to_vec()).ok()?,
                rename_time: ship.last_varint(18)?.try_into().ok()?,
            })
        })
    }

    pub(crate) fn rename_ship(&mut self, id: u32, progress: crate::player::document::ShipProgress) {
        if let Some(row) = self.ship_rows.get_mut(&id)
            && let Some(mut ship) = WireMessage::parse(&row.body)
        {
            ship.set_length_delimited(17, progress.name.into_bytes());
            ship.set_varint(18, progress.rename_time.into());
            row.body = ship.encode();
            row.renamed = true;
        } else {
            self.ship_names.insert(id, progress);
        }
    }

    pub fn saved_oath(&self, id: u32) -> Option<u32> {
        self.ship_oaths.get(&id).copied().or_else(|| {
            let row = self.ship_rows.get(&id).filter(|row| row.married)?;
            WireMessage::parse(&row.body)?
                .last_varint(16)?
                .try_into()
                .ok()
        })
    }

    pub(crate) fn marry_ship(&mut self, id: u32, time: u32) {
        if let Some(row) = self.ship_rows.get_mut(&id)
            && let Some(mut ship) = WireMessage::parse(&row.body)
        {
            ship.set_varint(16, time.into());
            row.body = ship.encode();
            row.married = true;
        } else {
            self.ship_oaths.insert(id, time);
        }
    }

    pub(crate) fn saved_lock(&self, id: u32) -> Option<bool> {
        self.ship_locks.get(&id).copied().or_else(|| {
            let row = self.ship_rows.get(&id)?;
            row.locked_by_player.then_some(())?;
            Some(WireMessage::parse(&row.body)?.varint(8)? != 0)
        })
    }

    pub(crate) fn saved_preference(&self, id: u32) -> Option<u32> {
        self.ship_preferences.get(&id).copied().or_else(|| {
            let row = self.ship_rows.get(&id)?;
            row.preference_by_player.then_some(())?;
            WireMessage::parse(&row.body)?.varint(20)?.try_into().ok()
        })
    }

    pub(crate) fn set_ship_lock(&mut self, id: u32, locked: bool) -> Option<()> {
        if let Some(row) = self.ship_rows.get_mut(&id) {
            let mut ship = WireMessage::parse(&row.body)?;
            ship.set_varint(8, locked.into());
            row.body = ship.encode();
            row.locked_by_player = true;
            self.ship_locks.remove(&id);
        } else {
            self.ship_locks.insert(id, locked);
        }
        Some(())
    }

    pub(crate) fn set_ship_preference(&mut self, id: u32, preference: u32) -> Option<()> {
        if let Some(row) = self.ship_rows.get_mut(&id) {
            let mut ship = WireMessage::parse(&row.body)?;
            ship.set_varint(20, preference.into());
            row.body = ship.encode();
            row.preference_by_player = true;
            self.ship_preferences.remove(&id);
        } else {
            self.ship_preferences.insert(id, preference);
        }
        Some(())
    }
}
