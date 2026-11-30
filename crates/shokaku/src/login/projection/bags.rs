use super::Projection;
use crate::{inventory::ledger as inventory, player::document::PlayerDocument};
use prost::Message;

impl Projection<'_> {
    pub(super) fn month_shop(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let now = self.now;
        payload = crate::shop::misc::project_month_shop(
            &payload,
            doc.month_shop.as_ref(),
            now,
            &doc.region,
        )?;
        Some(payload)
    }

    pub(super) fn equipment_bag(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        if doc.equipment.is_some() || !doc.equipment_inventory_deltas.is_empty() {
            payload = equipment(&payload, doc)?;
        }
        if let Some(state) = &doc.spweapons {
            payload = crate::equipment::spweapon::project_bag(&payload, state)?;
        }
        Some(payload)
    }

    pub(super) fn item_bag(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        let snapshot = self.snapshot;
        let now = self.now;
        let data = self.data;
        let inventory = &self.inventory;
        if let Some(data) = data {
            payload = crate::activity::tasks::project_reward_limits(
                &payload,
                snapshot,
                doc.tasks.as_ref(),
                data,
                now,
            )?;
        }
        if let Some(inv) = inventory {
            payload = inventory::project_items(&payload, inv)?;
            if let Some(mailbox) = &doc.mailbox
                && (!mailbox.used_letter_groups.is_empty()
                    || !mailbox.received_letter_groups.is_empty())
            {
                payload = crate::mail::love_letter_repair::project_bag(&payload, mailbox)?;
            }
        }
        Some(payload)
    }

    pub(super) fn equipment_skins(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        if !doc.equipment_skin_deltas.is_empty() {
            payload = inventory::project_equipment_skins(&payload, &doc.equipment_skin_deltas)?;
        }
        Some(payload)
    }
}

pub(super) fn login_inventory(
    snapshot: &super::Snapshot,
    doc: &PlayerDocument,
) -> Option<Option<inventory::Inventory>> {
    Some(if let Some(ledger) = &doc.inventory {
        if ledger.deltas.is_empty() {
            None
        } else {
            let resources = &snapshot
                .frames
                .iter()
                .find(|f| f.packet_id == 11003)?
                .payload;
            let items = &snapshot
                .frames
                .iter()
                .find(|f| f.packet_id == 15001)?
                .payload;
            Some(inventory::Inventory::from_login(resources, items)?.effective(ledger))
        }
    } else {
        None
    })
}

pub(crate) fn equipment(payload: &[u8], doc: &PlayerDocument) -> Option<Vec<u8>> {
    let mut payload = payload.to_vec();
    if !doc.equipment_inventory_deltas.is_empty() {
        let mut equipment = crate::proto::Sc14001::decode(payload.as_slice()).ok()?;
        for (&id, &delta) in &doc.equipment_inventory_deltas {
            let row = equipment.equip_list.iter_mut().find(|row| row.id == id);
            if let Some(row) = row {
                row.count = u32::try_from(i64::from(row.count).checked_add(delta)?).ok()?;
            } else if delta > 0 {
                equipment.equip_list.push(crate::proto::Equipinfo {
                    id,
                    count: u32::try_from(delta).ok()?,
                });
            } else {
                return None;
            }
        }
        equipment.equip_list.retain(|row| row.count > 0);
        payload = equipment.encode_to_vec();
    }
    if let Some(state) = &doc.equipment {
        payload = crate::equipment::upgrade::project(&payload, state)?;
    }
    Some(payload)
}
