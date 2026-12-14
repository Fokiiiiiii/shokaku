use super::*;

impl PlayerDocument {
    pub fn saved_ship_slots(
        &self,
        id: u32,
    ) -> Option<BTreeMap<u32, crate::ship::equipment_build_quick::EquippedItem>> {
        let mut slots = if let Some(row) = self.ship_rows.get(&id) {
            let mut all = crate::ship::equipment_build_quick::equipment_slots(&row.body)?;
            all.retain(|pos, _| row.changed_slots.contains(pos));
            all
        } else {
            BTreeMap::new()
        };
        for source in [&self.ship_equipment_upgrades, &self.ship_equipment] {
            if let Some(ids) = source.get(&id) {
                for (&pos, &value) in ids {
                    slots.entry(pos).or_default().id = value;
                }
            }
        }
        if let Some(items) = self
            .ship_equipment_build
            .as_ref()
            .and_then(|s| s.ships.get(&id))
        {
            slots.extend(items);
        }
        Some(slots)
    }

    pub fn set_ship_slot(
        &mut self,
        id: u32,
        pos: u32,
        item: crate::ship::equipment_build_quick::EquippedItem,
    ) -> Option<()> {
        if !(1..=5).contains(&pos) {
            return None;
        }
        self.ship_equipment_build
            .get_or_insert_with(Default::default)
            .ships
            .entry(id)
            .or_default()
            .insert(pos, item);
        if let Some(upgrades) = self.ship_equipment_upgrades.get_mut(&id) {
            upgrades.remove(&pos);
            if upgrades.is_empty() {
                self.ship_equipment_upgrades.remove(&id);
            }
        }
        self.store_ship_slots(id)
    }

    pub(crate) fn quota_equipment_on_ships(
        &self,
        ids: &std::collections::BTreeSet<u32>,
    ) -> Option<u64> {
        let mut count = self
            .ship_equipment
            .values()
            .flat_map(|s| s.values())
            .filter(|id| ids.contains(id))
            .count() as u64;
        for row in self
            .ship_rows
            .values()
            .filter(|r| !r.quota_slots.is_empty())
        {
            let slots = crate::ship::equipment_build_quick::equipment_slots(&row.body)?;
            count += row
                .quota_slots
                .iter()
                .filter_map(|n| slots.get(n))
                .filter(|v| ids.contains(&v.id))
                .count() as u64;
        }
        Some(count)
    }

    pub(crate) fn store_ship_slots(&mut self, id: u32) -> Option<()> {
        let Some(row) = self.ship_rows.get_mut(&id) else {
            return Some(());
        };
        let mut ship = WireMessage::parse(&row.body)?;
        if let Some(slots) = self.ship_equipment.get(&id) {
            row.quota_slots.extend(slots.keys().copied());
        }
        for source in [&self.ship_equipment_upgrades, &self.ship_equipment] {
            if let Some(ids) = source.get(&id) {
                crate::ship::equipment_upgrade::project(&mut ship, ids)?;
            }
        }
        if let Some(items) = self
            .ship_equipment_build
            .as_ref()
            .and_then(|s| s.ships.get(&id))
        {
            crate::ship::equipment_build_quick::project_ship(&mut ship, items)?;
        }
        for source in [&mut self.ship_equipment_upgrades, &mut self.ship_equipment] {
            if let Some(ids) = source.remove(&id) {
                row.changed_slots.extend(ids.into_keys());
            }
        }
        if let Some(state) = &mut self.ship_equipment_build {
            if let Some(items) = state.ships.remove(&id) {
                row.changed_slots.extend(items.into_keys());
            }
            if state.ships.is_empty() {
                self.ship_equipment_build = None;
            }
        }
        row.body = ship.encode();
        Some(())
    }
}
