use super::{GameData, GrantPlan, PlayerDocument, Roster, encode_frame, encode_login_frame};
use crate::{login::roster::ShipView, proto::Shipinfo, ship::grant::GrantFrames};
use prost::Message;
use shokaku_core::wire::{WireField, WireMessage, WireValue};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct ShipLists {
    saved: Option<Vec<Shipinfo>>,
    grant: Option<GrantFrames>,
    changed: bool,
    projected_ids: BTreeSet<u32>,
}

impl ShipLists {
    pub(super) fn new(
        doc: &PlayerDocument,
        roster: &Roster<'_>,
        grant: Option<&GrantPlan>,
        has_gm_ship_frames: bool,
    ) -> Option<Self> {
        let saved_ships = saved_ship_records(doc, roster)?;
        let grant_frames = if let Some(plan) = grant {
            let mut records: Vec<_> = plan
                .ships
                .iter()
                .filter(|ship| roster.owned_ids().contains(&ship.id))
                .cloned()
                .collect();
            records.extend(saved_ships.iter().cloned());
            Some(plan.ship_frames_for(&records).ok()?)
        } else {
            None
        };
        let ship_list_changed = !doc.retired_ships.is_empty()
            || !doc.ship_advancement_removed.is_empty()
            || !doc.meta_ship_updates.is_empty()
            || !doc.regular_build_exchange_ships.is_empty()
            || has_gm_ship_frames
            || doc
                .support_shop
                .as_ref()
                .is_some_and(|shop| !shop.ships.is_empty())
            || doc.technology_research.as_ref().is_some_and(|research| {
                research.blueprint_ship.is_some() || !research.unlocked_blueprint_ships.is_empty()
            });
        Some(Self {
            saved: Some(saved_ships),
            grant: grant_frames,
            changed: ship_list_changed,
            projected_ids: BTreeSet::new(),
        })
    }

    pub(super) fn has_grant(&self) -> bool {
        self.grant.is_some()
    }

    pub(super) fn grant_skins(&self) -> Option<&[Vec<u8>]> {
        self.grant.as_ref().map(|frames| frames.skins.as_slice())
    }

    pub(super) fn project_snapshot(
        &mut self,
        mut payload: Vec<u8>,
        packet_id: u16,
        doc: &PlayerDocument,
        roster: &Roster<'_>,
        data: Option<&GameData>,
    ) -> Option<Vec<u8>> {
        if self.changed
            || !doc.ship_max_level_updates.is_empty()
            || !doc.meta_ship_repairs.is_empty()
        {
            payload = crate::login::snapshot::normalize_snapshot_ship_list(payload)?;
        }
        if packet_id == 12001
            && let Some(saved) = self.saved.take()
            && !saved.is_empty()
        {
            let mut message = WireMessage::parse(&payload)?;
            message
                .fields
                .extend(saved.into_iter().map(|ship| WireField {
                    tag: 1,
                    value: WireValue::LengthDelimited(ship.encode_to_vec()),
                }));
            payload = message.encode();
        }
        let payload = project_list(&payload, packet_id, doc, roster, data)?;
        if self.changed {
            unique_ship_records(payload, &mut self.projected_ids)
        } else {
            Some(payload)
        }
    }

    pub(super) fn encode_grant(
        &mut self,
        output: &mut Vec<u8>,
        index: u16,
        doc: &PlayerDocument,
        roster: &Roster<'_>,
        data: Option<&GameData>,
    ) -> Option<()> {
        let frames = self.grant.as_ref()?;
        for (packet_id, payload) in std::iter::once((12001, &frames.first))
            .chain(frames.rest.iter().map(|payload| (12010, payload)))
        {
            let mut payload = project_list(payload, packet_id, doc, roster, data)?;
            if self.changed {
                payload = unique_ship_records(payload, &mut self.projected_ids)?;
            }
            encode_login_frame(output, packet_id, index, &payload)?;
        }
        Some(())
    }

    pub(super) fn project_count(
        &self,
        payload: Vec<u8>,
        packet_id: u16,
        roster: &Roster<'_>,
    ) -> Option<Vec<u8>> {
        if !self.changed
            && (self.grant.is_some() || !roster.owned_ids().is_empty())
            && let Some(tag) = ship_count_tag(packet_id)
        {
            set_ship_count(payload, tag, roster.owned_ids().len())
        } else {
            Some(payload)
        }
    }

    pub(super) fn finish_counts(&self, output: &mut Vec<u8>) -> Option<()> {
        if self.changed {
            update_ship_counts(output, self.projected_ids.len())?;
        }
        Some(())
    }
}

impl super::Projection<'_> {
    pub(super) fn skins(
        &self,
        mut payload: Vec<u8>,
        grant_skins: Option<&[Vec<u8>]>,
    ) -> Option<Vec<u8>> {
        let doc = self.doc;
        if let Some(skins) = grant_skins {
            payload = skins.first()?.clone();
        }
        if let Some(rewards) = doc.mini_game_shop.as_ref().map(|shop| &shop.skin_rewards)
            && !rewards.is_empty()
        {
            payload = crate::minigame::shop::project_skin_rewards(&payload, rewards)?;
        }
        if let Some(gm) = &doc.gm
            && !gm.skins.is_empty()
        {
            payload = crate::gm::command::project_skins(&payload, &gm.skins)?;
        }
        Some(payload)
    }

    pub(super) fn builds(&self, mut payload: Vec<u8>) -> Option<Vec<u8>> {
        let doc = self.doc;
        if let Some(slots) = &doc.collected_build_slots {
            let mut state = crate::proto::Sc12024::decode(payload.as_slice()).ok()?;
            state.worklist_list = slots
                .iter()
                .map(|bytes| crate::proto::Buildinfo::decode(bytes.as_slice()).ok())
                .collect::<Option<Vec<_>>>()?;
            payload = state.encode_to_vec();
        }
        if doc.regular_build_exchange_count.is_some() || doc.ship_build_queue.is_some() {
            let mut state = crate::proto::Sc12024::decode(payload.as_slice()).ok()?;
            if let Some(exchange_count) = doc.regular_build_exchange_count {
                state.exchange_count = exchange_count;
            }
            if let Some(queue) = &doc.ship_build_queue {
                state.worklist_count = 2;
                state.worklist_list = queue
                    .entries
                    .iter()
                    .map(|entry| crate::proto::Buildinfo {
                        time: entry.duration,
                        finish_time: entry.finish_time,
                        build_id: entry.pool_id,
                    })
                    .collect();
            }
            payload = state.encode_to_vec();
        }
        if !doc.ship_builds.is_empty() {
            let mut state = crate::proto::Sc12024::decode(payload.as_slice()).ok()?;
            state.worklist_count = 2;
            state.worklist_list = crate::ship::packets::build_projection(
                &doc.ship_builds,
                &state.worklist_list,
                &doc.ship_build_updates,
            );
            if let Some(exchange_count) = doc.regular_build_exchange_count {
                state.exchange_count = exchange_count;
            }
            payload = state.encode_to_vec();
        }
        Some(payload)
    }
}

fn project_list(
    payload: &[u8],
    packet_id: u16,
    doc: &PlayerDocument,
    roster: &Roster<'_>,
    data: Option<&GameData>,
) -> Option<Vec<u8>> {
    project_ship_details(ships(payload, roster, data)?, packet_id, doc)
}

fn saved_ship_records(
    doc: &PlayerDocument,
    roster: &Roster<'_>,
) -> Option<Vec<crate::proto::Shipinfo>> {
    let research = doc.technology_research.as_ref();
    research
        .into_iter()
        .flat_map(|state| state.blueprint_ships())
        .chain(doc.regular_build_exchange_ships.values())
        .chain(doc.support_shop.iter().flat_map(|shop| shop.ships.values()))
        .chain(doc.meta_ship_updates.values())
        .map(|bytes| crate::proto::Shipinfo::decode(bytes.as_slice()).ok())
        .filter(|ship| {
            ship.as_ref().is_none_or(|ship| {
                roster.owned_ids().contains(&ship.id) && !roster.is_base_ship(ship.id)
            })
        })
        .collect()
}

fn unique_ship_records(payload: Vec<u8>, ids: &mut BTreeSet<u32>) -> Option<Vec<u8>> {
    let mut message = WireMessage::parse(&payload)?;
    let count = message.fields.len();
    message.fields.retain(|field| {
        field.tag != 1
            || field
                .value
                .as_bytes()
                .and_then(WireMessage::parse)
                .and_then(|ship| u32::try_from(ship.last_varint(1)?).ok())
                .is_some_and(|id| ids.insert(id))
    });
    Some(if message.fields.len() == count {
        payload
    } else {
        message.encode()
    })
}

fn project_ship_details(
    mut payload: Vec<u8>,
    packet_id: u16,
    doc: &PlayerDocument,
) -> Option<Vec<u8>> {
    if let Some(academy) = &doc.academy {
        payload = crate::fleet::naval_academy::project_ship_updates(&payload, academy)?;
    }
    if let Some(state) = &doc.spweapons {
        payload = crate::equipment::spweapon::project_ships(&payload, packet_id, state)?;
    }
    if !doc.ship_max_level_updates.is_empty() || !doc.meta_ship_repairs.is_empty() {
        let mut message = crate::proto::Sc12001::decode(payload.as_slice()).ok()?;
        for ship in &mut message.shiplist {
            if let Some(level) = doc.ship_max_level_updates.get(&ship.id) {
                ship.max_level = *level;
            }
            if let Some(repairs) = doc.meta_ship_repairs.get(&ship.id) {
                ship.meta_repair_list = repairs.clone();
            }
        }
        payload = message.encode_to_vec();
    }
    Some(payload)
}

fn ship_count_tag(packet_id: u16) -> Option<u32> {
    match packet_id {
        11002 => Some(3),
        11003 => Some(23),
        _ => None,
    }
}

fn set_ship_count(payload: Vec<u8>, tag: u32, count: usize) -> Option<Vec<u8>> {
    let mut message = WireMessage::parse(&payload)?;
    if message.last_varint(tag) == Some(count as u64) {
        return Some(payload);
    }
    message.set_varint(tag, count as u64);
    Some(message.encode())
}

fn update_ship_counts(output: &mut Vec<u8>, count: usize) -> Option<()> {
    let mut count_frames = Vec::new();
    let mut input = output.as_slice();
    while !input.is_empty() {
        let start = output.len() - input.len();
        let packet = crate::protocol::read_frame(&mut input).ok()??;
        if let Some(tag) = ship_count_tag(packet.packet_id) {
            count_frames.push((start..output.len() - input.len(), packet, tag));
        }
    }
    for (range, packet, tag) in count_frames.into_iter().rev() {
        let payload = set_ship_count(packet.payload, tag, count)?;
        output.splice(
            range,
            encode_frame(packet.packet_id, packet.packet_index, &payload)?,
        );
    }
    Some(())
}

pub(super) fn ships(
    payload: &[u8],
    roster: &Roster<'_>,
    data: Option<&crate::player::gamedata::GameData>,
) -> Option<Vec<u8>> {
    let mut message = WireMessage::parse(payload)?;
    message.fields.retain(|field| {
        if field.tag != 1 {
            return true;
        }
        field
            .value
            .as_bytes()
            .and_then(WireMessage::parse)
            .and_then(|ship| ship.last_varint(1))
            .and_then(|id| u32::try_from(id).ok())
            .is_some_and(|id| roster.owned_ids().contains(&id))
    });
    for field in &mut message.fields {
        if field.tag != 1 {
            continue;
        }
        let Some(bytes) = field.value.as_bytes() else {
            continue;
        };
        let mut ship = WireMessage::parse(bytes)?;
        let Some(id) = ship.last_varint(1).and_then(|v| u32::try_from(v).ok()) else {
            continue;
        };
        if let Some(bytes) = roster.ship_update(id) {
            ship = WireMessage::parse(bytes)?;
        }
        if let Some(progress) = roster
            .development_ship(id)
            .and_then(|bytes| crate::proto::Shipinfo::decode(bytes).ok())
        {
            ship.set_varint(2, u64::from(progress.template_id));
            ship.fields
                .retain(|field| field.tag != 9 && field.tag != 13);
            ship.fields
                .extend(progress.transform_list.into_iter().map(|value| WireField {
                    tag: 9,
                    value: WireValue::LengthDelimited(value.encode_to_vec()),
                }));
            ship.fields
                .extend(progress.strength_list.into_iter().map(|value| WireField {
                    tag: 13,
                    value: WireValue::LengthDelimited(value.encode_to_vec()),
                }));
        }
        if let Some(view) = roster.ship(id) {
            project_ship_view(&mut ship, &view, roster.document_ship_equipment(id))?;
        }
        let bytes = ship.encode();
        field.value = WireValue::LengthDelimited(match data {
            Some(data) => crate::fleet::skill_academy::project_missing_skills(&bytes, data)?,
            None => bytes,
        });
    }
    Some(message.encode())
}

fn project_ship_view(
    ship: &mut WireMessage,
    view: &ShipView,
    slots: Option<&BTreeMap<u32, u32>>,
) -> Option<()> {
    crate::ship::equipment_upgrade::project(ship, &view.equipment_upgrades)?;
    if let Some(slots) = slots {
        let mut pos = 0;
        for field in &mut ship.fields {
            if field.tag == 5 {
                pos += 1;
                let Some(bytes) = field.value.as_bytes() else {
                    continue;
                };
                let mut equip = WireMessage::parse(bytes)?;
                if let Some(id) = slots.get(&pos) {
                    equip.set_varint(1, u64::from(*id));
                    field.value = WireValue::LengthDelimited(equip.encode());
                }
            }
        }
    }
    if !view.equipment.is_empty() {
        crate::ship::equipment_build_quick::project_ship(ship, &view.equipment)?;
    }
    if view.intimacy != 0 {
        ship.set_varint(11, u64::from(view.intimacy));
    }
    project_shadow_skins(ship, &view.skin_shadow_list)?;
    if let Some(time) = view.oath_time {
        ship.set_varint(16, u64::from(time));
    }
    if let Some(value) = view.locked {
        ship.set_varint(8, u64::from(value));
    }
    if let Some(name) = &view.name_override {
        ship.set_length_delimited(17, name.as_bytes().to_vec());
        ship.set_varint(18, u64::from(view.rename_time_override.unwrap_or_default()));
    }
    if let Some(value) = view.preference {
        ship.set_varint(20, u64::from(value));
    }
    if let Some(skin_id) = view.skin_id
        && view.skin_shadow.unwrap_or_default() == 0
    {
        ship.set_varint(15, u64::from(skin_id));
    }
    if let Some(phantoms) = &view.phantoms {
        ship.fields.retain(|field| field.tag != 25);
        for &shadow in phantoms {
            ship.fields.push(WireField {
                tag: 25,
                value: WireValue::Varint(u64::from(shadow)),
            });
        }
    }
    Some(())
}

fn project_shadow_skins(ship: &mut WireMessage, skins: &BTreeMap<u32, u32>) -> Option<()> {
    for (&shadow, &skin) in skins {
        let mut exists = false;
        for field in &mut ship.fields {
            if field.tag == 24
                && let WireValue::LengthDelimited(bytes) = &mut field.value
            {
                let mut kv = WireMessage::parse(bytes)?;
                if kv.last_varint(1) == Some(u64::from(shadow)) {
                    kv.set_varint(2, u64::from(skin));
                    *bytes = kv.encode();
                    exists = true;
                }
            }
        }
        if !exists {
            let mut kv = WireMessage::default();
            kv.set_varint(1, u64::from(shadow));
            kv.set_varint(2, u64::from(skin));
            ship.fields.push(WireField {
                tag: 24,
                value: WireValue::LengthDelimited(kv.encode()),
            });
        }
    }
    Some(())
}
