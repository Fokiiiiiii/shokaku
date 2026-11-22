use super::snapshot::Snapshot;
use crate::player::document::PlayerDocument;
use shokaku_core::wire::WireMessage;
use std::collections::BTreeSet;

pub struct ShipView {
    pub id: u32,
    pub template_id: u32,
    pub owned_phantoms: BTreeSet<u32>,
    pub name: Option<String>,
    pub name_override: Option<String>,
    pub rename_time: u32,
    pub proposed: bool,
    pub locked: Option<bool>,
    pub preference: Option<u32>,
    pub skin_id: Option<u32>,
    pub skin_shadow: Option<u32>,
    pub phantoms: Option<Vec<u32>>,
}

pub struct Roster<'a> {
    snapshot: &'a Snapshot,
    doc: &'a PlayerDocument,
}

impl<'a> Roster<'a> {
    pub fn new(snapshot: &'a Snapshot, doc: &'a PlayerDocument) -> Self {
        Self { snapshot, doc }
    }
    pub fn owned_ids(&self) -> &BTreeSet<u32> {
        self.snapshot.owned_ship_ids()
    }
    pub fn ship(&self, id: u32) -> Option<ShipView> {
        for frame in &self.snapshot.frames {
            if !matches!(frame.packet_id, 12001 | 12010) {
                continue;
            }
            let message = WireMessage::parse(&frame.payload)?;
            for bytes in message.repeated(1).filter_map(|v| v.as_bytes()) {
                let ship = WireMessage::parse(bytes)?;
                if ship.last_varint(1) != Some(u64::from(id)) {
                    continue;
                }
                let number = |tag| {
                    ship.last_varint(tag)
                        .and_then(|v| u32::try_from(v).ok())
                        .unwrap_or_default()
                };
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
                return Some(ShipView {
                    id,
                    template_id: number(2),
                    owned_phantoms: std::iter::once(0)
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
                    rename_time: progress.map_or_else(|| number(18), |p| p.rename_time),
                    proposed: number(16) == 1,
                    locked: self.doc.ship_locks.get(&id).copied(),
                    preference: self.doc.ship_preferences.get(&id).copied(),
                    skin_id: skin.map(|s| s.skin_id),
                    skin_shadow: skin.map(|s| s.skin_shadow),
                    phantoms,
                });
            }
        }
        None
    }
}
