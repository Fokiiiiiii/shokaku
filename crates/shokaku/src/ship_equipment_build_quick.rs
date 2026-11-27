use std::collections::{BTreeMap, BTreeSet};

use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    inventory::{self, Cost, DropKind, Inventory},
    packet::Packet,
    proto::{self, Cs12006, Cs12008, Sc12007, Sc12009},
    router::{Commander, Ctx},
};

const QUICK_FINISH_ITEM_ID: u32 = 15003;
const MAX_SHIP_EQUIP_POSITIONS: u32 = 5;
const ACTIVE_BUILD_SLOTS: usize = 2;

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EquippedItem {
    pub id: u32,
    pub skin_id: u32,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShipEquipmentState {
    pub ships: BTreeMap<u32, BTreeMap<u32, EquippedItem>>,
}

impl ShipEquipmentState {
    pub fn valid(&self) -> bool {
        self.ships.len() <= 65_536
            && self.ships.iter().all(|(&ship, slots)| {
                ship != 0
                    && slots.len() <= MAX_SHIP_EQUIP_POSITIONS as usize
                    && slots.iter().all(|(&pos, item)| {
                        (1..=MAX_SHIP_EQUIP_POSITIONS).contains(&pos)
                            && (item.id != 0 || item.skin_id == 0)
                    })
            })
    }
}

pub struct Equip;
impl Packet for Equip {
    const REQUEST: u16 = 12006;
    const RESPONSE: u16 = 12007;
    type Request = Cs12006;
    type Response = Sc12007;
}

pub struct QuickFinish;
impl Packet for QuickFinish {
    const REQUEST: u16 = 12008;
    const RESPONSE: u16 = 12009;
    type Request = Cs12008;
    type Response = Sc12009;
}

fn base_equipment(ctx: &Ctx<'_>) -> Option<Inventory> {
    let snapshot = ctx.snapshot?;
    let resources =
        inventory::Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    Some(resources)
}

pub(crate) fn baseline_slots(ctx: &Ctx<'_>, ship_id: u32) -> Option<BTreeMap<u32, EquippedItem>> {
    let snapshot = ctx.snapshot?;
    let doc = Default::default();
    let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, &doc);
    let bytes = roster.ship_bytes(ship_id)?;
    equipment_slots(&bytes)
}

fn equipment_slots(bytes: &[u8]) -> Option<BTreeMap<u32, EquippedItem>> {
    let ship = crate::wire::WireMessage::parse(bytes)?;
    ship.repeated(5)
        .filter_map(|field| field.as_bytes())
        .filter_map(crate::wire::WireMessage::parse)
        .enumerate()
        .map(|(index, info)| {
            Some((
                index as u32 + 1,
                EquippedItem {
                    id: u32::try_from(info.last_varint(1)?).ok()?,
                    skin_id: u32::try_from(info.last_varint(2)?).ok()?,
                },
            ))
        })
        .collect::<Option<BTreeMap<_, _>>>()
}

pub(crate) fn effective_slots(
    roster: &crate::login::roster::Roster<'_>,
    doc: &crate::player::document::PlayerDocument,
    ship_id: u32,
) -> Option<BTreeMap<u32, EquippedItem>> {
    let mut slots = equipment_slots(&roster.ship_bytes(ship_id)?)?;
    if let Some(upgrades) = doc.ship_equipment_upgrades.get(&ship_id) {
        for (&pos, &id) in upgrades {
            slots.entry(pos).or_default().id = id;
        }
    }
    if let Some(saved) = doc.ship_equipment.get(&ship_id) {
        for (&pos, &id) in saved {
            slots.entry(pos).or_default().id = id;
        }
    }
    if let Some(saved) = doc
        .ship_equipment_build
        .as_ref()
        .and_then(|saved| saved.ships.get(&ship_id))
    {
        slots.extend(saved.iter().map(|(&pos, &item)| (pos, item)));
    }
    Some(slots)
}

fn array(value: &Value) -> Option<Vec<u32>> {
    value
        .as_array()?
        .iter()
        .map(|entry| u32::try_from(entry.as_u64()?).ok())
        .collect()
}

fn can_equip(
    ctx: &Ctx<'_>,
    template_id: u32,
    pos: u32,
    equip_id: u32,
    slots: &BTreeMap<u32, EquippedItem>,
) -> bool {
    let Some(data) = ctx.gamedata else {
        return false;
    };
    let Some(ship_data) = data.ship_template(template_id) else {
        return false;
    };
    let equip_rules = |id| {
        let row = data.equipment_templates.get(&id)?;
        let base = row.get("base").and_then(Value::as_u64);
        if row.get("type").is_none()
            && let Some(base) = base.and_then(|id| u32::try_from(id).ok())
        {
            return data.equipment_templates.get(&base);
        }
        Some(row)
    };
    let Some(equip_data) = equip_rules(equip_id) else {
        return false;
    };
    let Some(equip_type) = equip_data.get("type").and_then(Value::as_u64) else {
        return false;
    };
    let allowed_types = match pos {
        1 => Some(&ship_data.equip_1),
        2 => Some(&ship_data.equip_2),
        3 => Some(&ship_data.equip_3),
        4 => Some(&ship_data.equip_4),
        5 => Some(&ship_data.equip_5),
        _ => None,
    };
    let Some(allowed) = allowed_types else {
        return false;
    };
    if !allowed.contains(&(equip_type as u32)) {
        return false;
    }
    if equip_data
        .get("ship_type_forbidden")
        .and_then(array)
        .is_some_and(|forbidden| {
            data.ship(template_id)
                .and_then(|ship| ship.kind)
                .is_some_and(|kind| forbidden.contains(&kind))
        })
    {
        return false;
    }
    let equip_limit = equip_data
        .get("equip_limit")
        .and_then(Value::as_u64)
        .unwrap_or_default();
    equip_limit == 0
        || slots.iter().all(|(&other_pos, current)| {
            other_pos == pos
                || current.id == 0
                || equip_rules(current.id)
                    .and_then(|row| row.get("equip_limit"))
                    .and_then(Value::as_u64)
                    .unwrap_or_default()
                    != equip_limit
        })
}

pub fn route_equip(ctx: &Ctx<'_>, commander: Commander, request: Cs12006) -> Option<Sc12007> {
    let mut response = Sc12007 { result: 1 };
    let (Some(snapshot), Some(state)) = (ctx.snapshot, ctx.player_state) else {
        return Some(response);
    };
    if request.r#type != 0
        || request.ship_id == 0
        || !(1..=MAX_SHIP_EQUIP_POSITIONS).contains(&request.pos)
    {
        return Some(response);
    }
    let result = state.write(Some(commander.0), |doc| {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        let ship = roster.ship(request.ship_id).ok_or(())?;
        let mut slots = effective_slots(&roster, doc, request.ship_id).ok_or(())?;
        let slot = slots.get(&request.pos).copied().unwrap_or_default();
        if request.equip_id == 0 && slot.id == 0 {
            return Err(());
        }
        if request.equip_id != 0
            && !can_equip(ctx, ship.template_id, request.pos, request.equip_id, &slots)
        {
            return Err(());
        }
        let mut counts = ctx
            .snapshot
            .and_then(|snapshot| snapshot.payload(14001))
            .and_then(|payload| proto::Sc14001::decode(payload).ok())
            .map(|bag| {
                let mut counts = BTreeMap::<u32, u32>::new();
                for equip in bag.equip_list {
                    counts.insert(equip.id, equip.count);
                }
                counts
            })
            .ok_or(())?;
        if let Some(saved) = &doc.equipment {
            counts.extend(saved.counts.iter().map(|(&id, &count)| (id, count)));
        }
        let new_count = counts.get(&request.equip_id).copied().unwrap_or_default();
        if request.equip_id != 0 && new_count == 0 {
            return Err(());
        }
        if request.equip_id == 0 && slot.id != 0 {
            let capacity = ctx
                .snapshot
                .and_then(|snapshot| snapshot.equipment_capacity())
                .map(u64::from)
                .filter(|capacity| *capacity > 0)
                .unwrap_or(u64::MAX);
            let current = counts.values().map(|count| u64::from(*count)).sum::<u64>();
            if current >= capacity {
                return Err(());
            }
        }
        if request.equip_id != 0 {
            counts.insert(request.equip_id, new_count - 1);
        }
        if slot.id != 0 {
            let old_count = counts.get(&slot.id).copied().unwrap_or_default();
            counts.insert(slot.id, old_count.checked_add(1).ok_or(())?);
        }
        slots.insert(
            request.pos,
            EquippedItem {
                id: request.equip_id,
                skin_id: 0,
            },
        );
        let equipment = doc
            .ship_equipment_build
            .get_or_insert_with(ShipEquipmentState::default);
        equipment
            .ships
            .entry(request.ship_id)
            .or_default()
            .insert(request.pos, slots[&request.pos]);
        if let Some(upgrades) = doc.ship_equipment_upgrades.get_mut(&request.ship_id) {
            upgrades.remove(&request.pos);
            if upgrades.is_empty() {
                doc.ship_equipment_upgrades.remove(&request.ship_id);
            }
        }
        let bag = doc
            .equipment
            .get_or_insert_with(crate::equipment_upgrade::EquipmentState::default);
        bag.counts.extend(counts);
        Ok::<_, ()>(())
    })?;
    if result.is_ok() {
        response.result = 0;
    }
    Some(response)
}

pub fn project_ship(
    ship: &mut crate::wire::WireMessage,
    slots: &BTreeMap<u32, EquippedItem>,
) -> Option<()> {
    let mut list = Vec::new();
    for field in &ship.fields {
        if field.tag == 5 {
            let bytes = field.value.as_bytes()?;
            let mut item = crate::wire::WireMessage::parse(bytes)?;
            let pos = list.len() as u32 + 1;
            if let Some(saved) = slots.get(&pos) {
                item.set_varint(1, u64::from(saved.id));
                item.set_varint(2, u64::from(saved.skin_id));
            }
            list.push(item.encode());
        }
    }
    let max_pos = slots.keys().copied().max().unwrap_or_default();
    for pos in (list.len() as u32 + 1)..=max_pos {
        let item = slots.get(&pos).copied().unwrap_or_default();
        let mut encoded = crate::wire::WireMessage::default();
        encoded.set_varint(1, u64::from(item.id));
        encoded.set_varint(2, u64::from(item.skin_id));
        list.push(encoded.encode());
    }
    ship.fields.retain(|field| field.tag != 5);
    ship.fields
        .extend(list.into_iter().map(|bytes| crate::wire::WireField {
            tag: 5,
            value: crate::wire::WireValue::LengthDelimited(bytes),
        }));
    Some(())
}

pub fn route_quick_finish(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs12008,
) -> Option<Sc12009> {
    let mut response = Sc12009 {
        result: 1,
        pos_list: Vec::new(),
    };
    let (Some(state), Some(base)) = (ctx.player_state, base_equipment(ctx)) else {
        return Some(response);
    };
    let now = ctx.clock.unix_seconds();
    let Some(snapshot_builds) = ctx
        .snapshot
        .and_then(|snapshot| snapshot.frame(12024))
        .and_then(|frame| proto::Sc12024::decode(frame.payload.as_slice()).ok())
        .map(|message| message.worklist_list)
    else {
        return Some(response);
    };
    let result = state.write(Some(commander.0), |doc| {
        let mut queue =
            doc.ship_build_queue
                .clone()
                .unwrap_or_else(|| crate::ship_build_retire::BuildQueue {
                    entries: snapshot_builds
                        .iter()
                        .map(|build| crate::ship_build_retire::BuildEntry {
                            pool_id: build.build_id,
                            template_id: 1,
                            duration: build.time,
                            finish_time: build.finish_time,
                        })
                        .collect(),
                });
        let mut positions = BTreeSet::new();
        let mut finish = Vec::new();
        for pos in request.pos_list {
            if pos == 0 || pos as usize > queue.entries.len() || !positions.insert(pos) {
                continue;
            }
            if queue.entries[pos as usize - 1].finish_time > now {
                finish.push(pos);
            }
        }
        if finish.is_empty() {
            return Err(());
        }
        let costs = [Cost {
            kind: DropKind::Item,
            id: QUICK_FINISH_ITEM_ID,
            count: finish.len() as u64,
        }];
        let ledger = base
            .spend(&doc.inventory.clone().unwrap_or_default(), &costs)
            .map_err(|_| ())?;
        for pos in &finish {
            queue.entries[*pos as usize - 1].finish_time = now;
        }
        for index in ACTIVE_BUILD_SLOTS..queue.entries.len() {
            let duration = queue.entries[index].duration;
            if queue.entries[index].finish_time.saturating_sub(duration) <= now {
                continue;
            }
            let start = queue.entries[..index]
                .iter()
                .map(|placed| placed.finish_time)
                .max()
                .unwrap_or(now)
                .max(now);
            queue.entries[index].finish_time = start.saturating_add(duration);
        }
        doc.ship_build_queue = Some(queue);
        doc.inventory = Some(ledger);
        Ok::<_, ()>(finish)
    })?;
    if let Ok(positions) = result {
        response.result = 0;
        response.pos_list = positions;
    }
    Some(response)
}
