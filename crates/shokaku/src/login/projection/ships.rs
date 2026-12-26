use super::{GameData, GrantPlan, PlayerDocument, Roster};
use crate::login::roster::ShipView;
use prost::Message;
use shokaku_core::wire::{WireField, WireMessage, WireValue};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct DockPackets {
    pub(super) packets: std::collections::VecDeque<Vec<(u16, Vec<u8>)>>,
    pub(super) skins: Option<Vec<Vec<u8>>>,
    count: Option<usize>,
}

impl DockPackets {
    pub(super) fn assemble(
        snapshot: &super::Snapshot,
        doc: &PlayerDocument,
        roster: &Roster<'_>,
        grant: Option<&GrantPlan>,
        data: Option<&GameData>,
    ) -> Option<Self> {
        let mut acquired = Some(saved_ship_records(doc, roster)?);
        let gm = crate::gm::command::ship_frames(doc, roster)?;
        let changed = !doc.retired_ships.is_empty()
            || !doc.ship_advancement_removed.is_empty()
            || doc.meta_ships().next().is_some()
            || doc.built_ships().next().is_some()
            || !gm.is_empty()
            || doc.reward_ships().next().is_some()
            || doc.technology_research.as_ref().is_some_and(|s| {
                s.has_active_ship()
                    || !s.unlocked_blueprint_ships.is_empty()
                    || !s.blueprint_ids.is_empty()
            });
        let normalize = changed
            || doc.ship_rows.values().any(|r| r.canonical)
            || !doc.ship_max_level_updates.is_empty()
            || !doc.meta_ship_repairs.is_empty();
        let grant = if let Some(plan) = grant {
            let records = plan
                .ships
                .iter()
                .filter(|s| roster.owned_ids().contains(&s.id))
                .map(|s| {
                    match doc
                        .ship_rows
                        .get(&s.id)
                        .filter(|r| r.origin == Some(crate::ship::rows::Origin::Grant))
                    {
                        Some(row) => crate::proto::Shipinfo::decode(
                            row.payload(s.id, doc.ship_weapons())?.as_slice(),
                        )
                        .ok(),
                        None => Some(s.clone()),
                    }
                })
                .collect::<Option<Vec<_>>>()?
                .into_iter()
                .chain(acquired.take()?)
                .collect::<Vec<_>>();
            Some(plan.ship_frames_for(&records).ok()?)
        } else {
            None
        };
        let mut ids = BTreeSet::new();
        let mut project = |id, body: Vec<u8>| {
            let body = project_list(&body, id, doc, roster, data)?;
            Some((
                id,
                if changed {
                    unique_ship_records(body, &mut ids)?
                } else {
                    body
                },
            ))
        };
        let mut packets = std::collections::VecDeque::new();
        let mut groups = doc.ship_layout.as_ref().map(|s| s.iter());
        for frame in snapshot
            .frames()
            .filter(|f| matches!(f.packet_id, 12001 | 12010))
        {
            let id = frame.packet_id;
            let mut chunk = Vec::new();
            if let Some(grant) = &grant {
                if id == 12001 {
                    chunk.push(project(id, grant.first.clone())?);
                    for body in &grant.rest {
                        chunk.push(project(12010, body.clone())?);
                    }
                }
            } else {
                let mut body = if let Some(groups) = &mut groups {
                    crate::ship::rows::packet(
                        groups.next()?,
                        &doc.ship_rows,
                        doc.ship_weapons(),
                        None,
                    )?
                } else {
                    frame.payload.clone()
                };
                if normalize {
                    body = crate::login::snapshot::normalize_snapshot_ship_list(body)?;
                }
                if id == 12001
                    && let Some(acquired) = acquired.take()
                {
                    for ship in acquired {
                        body.extend(
                            WireMessage {
                                fields: vec![WireField {
                                    tag: 1,
                                    value: WireValue::LengthDelimited(ship.encode_to_vec()),
                                }],
                            }
                            .encode(),
                        );
                    }
                }
                chunk.push(project(id, body)?);
            }
            if id == 12001 {
                for frame in &gm {
                    chunk.push(project(12010, frame.payload.clone())?);
                }
            }
            packets.push_back(chunk);
        }
        let count = if changed {
            Some(ids.len())
        } else if grant.is_some() || !roster.owned_ids().is_empty() {
            Some(roster.owned_ids().len())
        } else {
            None
        };
        Some(Self {
            packets,
            skins: grant.map(|g| g.skins),
            count,
        })
    }
    pub(super) fn count_packet(&self, id: u16, payload: Vec<u8>) -> Option<Vec<u8>> {
        match (ship_count_tag(id), self.count) {
            (Some(tag), Some(n)) => set_ship_count(payload, tag, n),
            _ => Some(payload),
        }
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
        .flat_map(|state| {
            state
                .blueprint_ship
                .iter()
                .chain(
                    state
                        .active_ship_id
                        .and_then(|id| doc.ship_rows.get(&id).map(|r| &r.body)),
                )
                .chain(state.unlocked_rows(&doc.ship_rows).into_values())
        })
        .chain(doc.built_ships().map(|(_, body)| body))
        .chain(doc.reward_ships().map(|(_, body)| body))
        .chain(
            doc.meta_ships()
                .filter(|(id, _)| {
                    doc.ship_rows
                        .get(id)
                        .is_none_or(|row| row.origin == Some(crate::ship::rows::Origin::Meta))
                })
                .map(|(_, body)| body),
        )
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
    if !doc.weapons_pristine
        && let Some(state) = &doc.spweapons
    {
        payload = crate::equipment::spweapon::project_ships(&payload, packet_id, state)?;
    }
    if doc.ship_rows.values().any(|r| r.canonical)
        || !doc.ship_max_level_updates.is_empty()
        || !doc.meta_ship_repairs.is_empty()
    {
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
        if roster.current_row(id) {
            crate::ship::equipment_build_quick::fill_empty_wire_slots(&mut ship);
            if let Some(selected) = roster.current_selections(id) {
                ship.fields.retain(|f| f.tag != 25);
                ship.fields.extend(selected.map(|shadow| WireField {
                    tag: 25,
                    value: WireValue::Varint(shadow.into()),
                }));
            }
            let bytes = ship.encode();
            field.value = WireValue::LengthDelimited(match data {
                Some(data) => crate::fleet::skill_academy::project_missing_skills(&bytes, data)?,
                None => bytes,
            });
            continue;
        }
        if let Some(bytes) = roster.ship_update(id) {
            ship = WireMessage::parse(bytes)?;
        }
        crate::ship::equipment_build_quick::fill_empty_wire_slots(&mut ship);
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

pub(crate) fn project_shadow_skins(
    ship: &mut WireMessage,
    skins: &BTreeMap<u32, u32>,
) -> Option<()> {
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
