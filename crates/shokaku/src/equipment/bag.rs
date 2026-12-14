use super::upgrade::EquipmentState;
use crate::{
    login::snapshot::Snapshot,
    player::document::PlayerDocument,
    proto::{Equipinfo, Sc14001},
    wire::{WireField, WireMessage, WireValue},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Serialize, Deserialize)]
enum Slot {
    Item(u32),
    Stack {
        id: u32,
        shape: crate::inventory::quantity::Shape,
        fixed: Option<u32>,
    },
    Weapon(u32),
    Field(Vec<u8>),
}

#[derive(Clone, Copy, Serialize, Deserialize)]
enum Order {
    Imported,
    Quantity,
    Sorted,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Layout {
    slots: Vec<Slot>,
    order: Order,
    #[serde(default)]
    pub weapons: bool,
    pub capacity: Option<u32>,
}

pub(crate) fn import(doc: &mut PlayerDocument, snapshot: &Snapshot) -> Option<()> {
    let bytes = snapshot.payload(14001)?;
    let payload = crate::login::projection::equipment(bytes, doc)?;
    let mut counts = BTreeMap::new();
    let mut slots = Vec::new();
    for field in WireMessage::parse(&payload)?.fields {
        if field.tag == 1 {
            let bytes = field.value.as_bytes()?;
            let row = Equipinfo::decode(bytes).ok()?;
            if row.id == 0 {
                slots.push(Slot::Field(
                    WireMessage {
                        fields: vec![field],
                    }
                    .encode(),
                ));
                continue;
            }
            let fixed = counts.contains_key(&row.id).then_some(row.count);
            let current = counts.entry(row.id).or_insert(0u32);
            *current = current.checked_add(row.count)?;
            if fixed.is_some() || row.count == 0 || row.encode_to_vec() != bytes {
                slots.push(Slot::Stack {
                    id: row.id,
                    shape: crate::inventory::quantity::Shape::import(bytes)?,
                    fixed,
                });
            } else {
                slots.push(Slot::Item(row.id));
            }
        } else {
            slots.push(Slot::Field(
                WireMessage {
                    fields: vec![field],
                }
                .encode(),
            ));
        }
    }
    for id in doc
        .equipment
        .iter()
        .flat_map(|s| s.counts.keys())
        .chain(doc.equipment_inventory_deltas.keys())
    {
        counts.entry(*id).or_default();
    }
    let state = EquipmentState { counts };
    if !state.valid_with(true) {
        return None;
    }
    doc.equipment_layout = Some(Layout {
        slots,
        order: if doc.equipment.is_some() {
            Order::Sorted
        } else {
            Order::Imported
        },
        weapons: false,
        capacity: snapshot.equipment_capacity(),
    });
    doc.equipment = Some(state);
    doc.equipment_inventory_deltas.clear();
    Some(())
}

pub(crate) fn import_weapons(doc: &mut PlayerDocument) -> Option<()> {
    let mut layout = doc.equipment_layout.clone()?;
    doc.ship_layout.as_ref()?;
    let mut ships = doc.ship_rows.clone();
    let mut state = super::spweapon::SpWeaponState::default();
    let mut record = |bytes: &[u8], owner: u32| {
        let info = crate::proto::Spweaponinfo::decode(bytes).ok()?;
        if state.weapons.insert(info.id, bytes.to_vec()).is_some() {
            return None;
        }
        state.owners.insert(info.id, owner);
        Some(info.id)
    };
    for (&id, row) in &mut ships {
        let mut ship = WireMessage::parse(&row.body)?;
        if let Some(at) = ship.fields.iter().position(|f| f.tag == 23) {
            let field = ship.fields.remove(at);
            record(field.value.as_bytes()?, id)?;
            if ship.fields.iter().any(|f| f.tag == 23) {
                return None;
            }
            row.weapon_slot = Some(at);
            row.body = ship.encode();
        }
    }
    for slot in &mut layout.slots {
        if let Slot::Field(bytes) = slot {
            let field = WireMessage::parse(bytes)?.fields.pop()?;
            if field.tag == 3 {
                *slot = Slot::Weapon(record(field.value.as_bytes()?, 0)?);
            }
        }
    }
    if !state.valid() {
        return None;
    }
    doc.weapons_pristine = doc.spweapons.is_none();
    doc.spweapons.get_or_insert(state);
    layout.weapons = true;
    doc.ship_rows = ships;
    doc.equipment_layout = Some(layout);
    Some(())
}

impl Layout {
    pub(crate) fn special_capacity(&self) -> u32 {
        self.slots
            .iter()
            .filter_map(|slot| match slot {
                Slot::Field(bytes) => WireMessage::parse(bytes)?.last_varint(4)?.try_into().ok(),
                _ => None,
            })
            .next_back()
            .unwrap_or(0)
    }
    pub(crate) fn increase_special_capacity(&mut self, n: u32) {
        let mut field = WireMessage::default();
        field.set_varint(4, self.special_capacity().saturating_add(n).into());
        if let Some(slot)=self.slots.iter_mut().find(|s|matches!(s,Slot::Field(bytes) if WireMessage::parse(bytes).is_some_and(|m|m.last_varint(4).is_some()))){
            *slot=Slot::Field(field.encode());
        }else{self.slots.push(Slot::Field(field.encode()));}
    }
    pub(crate) fn packet(
        &self,
        counts: &BTreeMap<u32, u32>,
        weapons: Option<&super::spweapon::SpWeaponState>,
        pristine: bool,
    ) -> Option<Vec<u8>> {
        let mut bytes = Vec::new();
        let mut seen_weapons = BTreeSet::new();
        let mut seen = BTreeSet::new();
        let mut reserved = BTreeMap::<u32, u32>::new();
        for slot in &self.slots {
            if let Slot::Stack {
                id, fixed: Some(n), ..
            } = slot
            {
                let sum = reserved.entry(*id).or_default();
                *sum = sum.checked_add(*n)?;
            }
        }
        let first = |id: &u32| {
            counts
                .get(id)
                .copied()
                .unwrap_or(0)
                .checked_sub(reserved.get(id).copied().unwrap_or(0))
        };
        let emit = |bytes: &mut Vec<u8>, id: u32, count: u32| {
            if count != 0 {
                bytes.extend(
                    WireMessage {
                        fields: vec![WireField {
                            tag: 1,
                            value: WireValue::LengthDelimited(
                                Equipinfo { id, count }.encode_to_vec(),
                            ),
                        }],
                    }
                    .encode(),
                );
            }
        };
        for slot in &self.slots {
            match slot {
                Slot::Item(id) if !matches!(self.order, Order::Sorted) => {
                    seen.insert(*id);
                    emit(&mut bytes, *id, first(id)?);
                }
                Slot::Item(_) => {}
                Slot::Stack { id, shape, fixed } if !matches!(self.order, Order::Sorted) => {
                    seen.insert(*id);
                    let n = match fixed {
                        Some(n) => *n,
                        None => first(id)?,
                    };
                    if n != 0 || matches!(self.order, Order::Imported) {
                        bytes.extend(shape.field(1, n)?);
                    }
                }
                Slot::Stack { .. } => {}
                Slot::Weapon(_) if !pristine => {}
                Slot::Weapon(id) => {
                    let state = weapons?;
                    if state.owners.get(id).copied().unwrap_or(0) == 0
                        && let Some(body) = state.weapons.get(id)
                    {
                        bytes.extend(weapon_field(body));
                        seen_weapons.insert(*id);
                    }
                }
                Slot::Field(field) => bytes.extend(field),
            }
        }
        for (&id, &count) in counts {
            if !seen.contains(&id) {
                emit(&mut bytes, id, count);
            }
        }
        if self.weapons {
            let state = weapons?;
            for (id, body) in &state.weapons {
                if state.owners.get(id).copied().unwrap_or(0) == 0 && !seen_weapons.contains(id) {
                    bytes.extend(weapon_field(body));
                }
            }
        }
        if self.weapons && !pristine || matches!(self.order, Order::Quantity) {
            bytes = Sc14001::decode(bytes.as_slice()).ok()?.encode_to_vec();
        }
        Some(bytes)
    }
}

fn weapon_field(bytes: &[u8]) -> Vec<u8> {
    WireMessage {
        fields: vec![WireField {
            tag: 3,
            value: WireValue::LengthDelimited(bytes.to_vec()),
        }],
    }
    .encode()
}

impl PlayerDocument {
    pub(crate) fn take_weapon_owners(&mut self) {
        let Some(layout) = self.equipment_layout.as_mut().filter(|l| !l.weapons) else {
            return;
        };
        let Some(state) = &self.spweapons else {
            return;
        };
        if !state.valid() {
            return;
        }
        layout.slots.retain(|s|!matches!(s,Slot::Field(b) if WireMessage::parse(b).is_some_and(|m|m.fields.iter().any(|f|f.tag==3))));
        for row in self.ship_rows.values_mut() {
            if let Some(mut ship) = WireMessage::parse(&row.body)
                && ship.fields.iter().any(|f| f.tag == 23)
            {
                ship.fields.retain(|f| f.tag != 23);
                row.weapon_slot = None;
                row.body = ship.encode();
            }
        }
        layout.weapons = true;
        self.weapons_pristine = false;
    }
    pub(crate) fn ship_weapons(&self) -> Option<&super::spweapon::SpWeaponState> {
        self.equipment_layout
            .as_ref()
            .filter(|layout| layout.weapons)?;
        self.spweapons.as_ref()
    }
    pub(crate) fn bag_counts<'a>(
        &'a self,
        payload: &[u8],
    ) -> Option<std::borrow::Cow<'a, BTreeMap<u32, u32>>> {
        if self.equipment_layout.is_some() {
            return Some(std::borrow::Cow::Borrowed(&self.equipment.as_ref()?.counts));
        }
        let bytes = crate::login::projection::equipment(payload, self)?;
        Some(std::borrow::Cow::Owned(super::upgrade::base_counts(
            &bytes,
        )?))
    }
    pub(crate) fn equipment_mut(&mut self) -> &mut EquipmentState {
        if let Some(layout) = &mut self.equipment_layout {
            layout.order = Order::Sorted;
            layout
                .slots
                .retain(|s| !matches!(s, Slot::Item(_) | Slot::Stack { .. }));
        }
        self.equipment.get_or_insert_with(Default::default)
    }

    pub(crate) fn adjust_bag_count(&mut self, id: u32, delta: i64) -> Option<()> {
        let layout = self.equipment_layout.as_mut()?;
        if matches!(layout.order, Order::Imported) {
            layout.order = Order::Quantity;
        }
        let count = self.equipment.as_mut()?.counts.entry(id).or_default();
        *count = i64::from(*count).checked_add(delta)?.try_into().ok()?;
        Some(())
    }

    pub(crate) fn bag_capacity(&self, snapshot: &Snapshot) -> Option<u32> {
        self.equipment_layout
            .as_ref()
            .map_or_else(|| snapshot.equipment_capacity(), |layout| layout.capacity)
    }
}
