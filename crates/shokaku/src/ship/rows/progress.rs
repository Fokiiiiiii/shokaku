use super::*;

impl PlayerDocument {
    pub fn trained_ship(&self, id: u32) -> Option<Vec<u8>> {
        if let Some(bytes) = self.academy.as_ref().and_then(|s| s.ship_updates.get(&id)) {
            return Some(bytes.clone());
        }
        let row = self.ship_rows.get(&id).filter(|r| r.trained)?;
        let bytes = crate::login::snapshot::normalize_snapshot_ship(
            &row.payload(id, self.ship_weapons())?,
        )?;
        if let Some(energy) = row.combat_energy {
            let mut ship = WireMessage::parse(&bytes)?;
            ship.set_varint(6, energy.into());
            Some(ship.encode())
        } else {
            Some(bytes)
        }
    }

    pub(crate) fn store_training(&mut self) {
        let Some(academy) = &mut self.academy else {
            return;
        };
        for id in academy
            .ship_updates
            .keys()
            .filter(|id| {
                self.ship_rows.contains_key(id)
                    && !self.ship_advancement.contains_key(id)
                    && !self.ship_development.contains_key(id)
                    && !self.meta_ship_updates.contains_key(id)
            })
            .copied()
            .collect::<Vec<_>>()
        {
            let row = self.ship_rows.get_mut(&id).unwrap();
            let Some(mut ship) = WireMessage::parse(&row.body) else {
                continue;
            };
            if !crate::fleet::naval_academy::apply_ship_update(&mut ship, academy) {
                continue;
            }
            let energy = WireMessage::parse(&academy.ship_updates[&id])
                .and_then(|s| s.last_varint(6))
                .and_then(|e| e.try_into().ok());
            row.combat_energy = energy.filter(|n| Some(u64::from(*n)) != ship.last_varint(6));
            row.trained = true;
            row.body = ship.encode();
            academy.ship_updates.remove(&id);
            academy.world_intimacy.remove(&id);
        }
    }

    pub(crate) fn store_ship_limits(&mut self, id: u32) -> Option<()> {
        let Some(row) = self.ship_rows.get_mut(&id) else {
            return Some(());
        };
        if !self.ship_max_level_updates.contains_key(&id)
            && !self.meta_ship_repairs.contains_key(&id)
        {
            return Some(());
        }
        let mut ship = WireMessage::parse(&row.body)?;
        if let Some(level) = self.ship_max_level_updates.remove(&id) {
            ship.set_varint(19, level.into());
        }
        if let Some(repairs) = self.meta_ship_repairs.remove(&id) {
            ship.fields.retain(|f| f.tag != 22);
            ship.fields.extend(repairs.into_iter().map(|v| WireField {
                tag: 22,
                value: WireValue::Varint(v.into()),
            }));
        }
        row.body = ship.encode();
        row.canonical = true;
        Some(())
    }

    pub(crate) fn write_meta_ship(&mut self, id: u32, bytes: Vec<u8>) -> Option<()> {
        let separate = self.ship_weapons().is_some();
        if let Some(row) = self.ship_rows.get_mut(&id) {
            row.replace_body(bytes, separate)?;
            row.meta_updated = true;
        } else if self.ship_layout.is_some() {
            self.insert_ship(id, bytes, Origin::Meta);
            self.ship_rows.get_mut(&id)?.meta_updated = true;
        } else {
            self.meta_ship_updates.insert(id, bytes);
        }
        Some(())
    }

    pub(crate) fn meta_ships(&self) -> impl Iterator<Item = (&u32, &Vec<u8>)> {
        self.ship_rows
            .iter()
            .filter(|(_, r)| r.meta_updated)
            .map(|(id, r)| (id, &r.body))
            .chain(&self.meta_ship_updates)
    }

    pub(crate) fn advance_ship(&mut self, id: u32, bytes: Vec<u8>) -> Option<()> {
        let separated = self.ship_weapons().is_some();
        if let Some(row) = self.ship_rows.get_mut(&id) {
            row.replace_body(bytes, separated)?;
            row.advanced = true;
            self.ship_advancement.remove(&id);
        } else {
            self.ship_advancement.insert(id, bytes);
        }
        Some(())
    }

    pub(crate) fn develop_ship(&mut self, id: u32, ship: &crate::proto::Shipinfo) -> Option<()> {
        use prost::Message;
        let Some(row) = self.ship_rows.get_mut(&id) else {
            self.ship_development.insert(id, ship.encode_to_vec());
            return Some(());
        };
        let mut body = WireMessage::parse(&row.body)?;
        body.set_varint(2, ship.template_id.into());
        let prior = crate::login::snapshot::normalize_snapshot_ship(&row.body)?;
        let prior = crate::proto::Shipinfo::decode(prior.as_slice()).ok()?;
        if prior.skin_id != ship.skin_id {
            body.set_varint(15, ship.skin_id.into());
        }
        if prior.skill_id_list != ship.skill_id_list {
            body.fields.retain(|f| f.tag != 10);
            body.fields
                .extend(ship.skill_id_list.iter().map(|v| WireField {
                    tag: 10,
                    value: WireValue::LengthDelimited(v.encode_to_vec()),
                }));
        }
        body.fields.retain(|f| f.tag != 9 && f.tag != 13);
        body.fields
            .extend(ship.transform_list.iter().map(|v| WireField {
                tag: 9,
                value: WireValue::LengthDelimited(v.encode_to_vec()),
            }));
        body.fields
            .extend(ship.strength_list.iter().map(|v| WireField {
                tag: 13,
                value: WireValue::LengthDelimited(v.encode_to_vec()),
            }));
        row.body = body.encode();
        row.developed = true;
        self.ship_development.remove(&id);
        Some(())
    }
}
