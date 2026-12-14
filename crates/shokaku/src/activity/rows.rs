use crate::{
    player::document::PlayerDocument,
    wire::{WireField, WireMessage, WireValue},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Serialize, Deserialize)]
pub enum Slot {
    Activity(u32),
    Extra(u32, Row),
    Field(Vec<u8>),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stages: Option<Vec<u32>>,
    body: Vec<u8>,
    amount: Option<(usize, u32)>,
    changed: bool,
}

impl Row {
    fn import(bytes: &[u8]) -> Option<(u32, Self)> {
        let mut message = WireMessage::parse(bytes)?;
        let id = message.last_varint(1)?.try_into().ok()?;
        let amount = if let Some(pos) = message
            .fields
            .iter()
            .rposition(|f| f.tag == 3 && f.value.as_varint().is_some())
        {
            let value = message
                .fields
                .remove(pos)
                .value
                .as_varint()?
                .try_into()
                .ok()?;
            Some((pos, value))
        } else {
            None
        };
        Some((
            id,
            Self {
                stages: None,
                body: message.encode(),
                amount,
                changed: false,
            },
        ))
    }
    fn packet(&self) -> Option<Vec<u8>> {
        let Some((pos, value)) = self.amount else {
            return Some(self.body.clone());
        };
        let mut m = WireMessage::parse(&self.body)?;
        m.fields.insert(
            pos.min(m.fields.len()),
            WireField {
                tag: 3,
                value: WireValue::Varint(value.into()),
            },
        );
        Some(m.encode())
    }
    pub(crate) fn change(&mut self, delta: i64) -> Option<()> {
        let (pos, n) = self.amount.unwrap_or((usize::MAX, 0));
        self.amount = Some((pos, i64::from(n).checked_add(delta)?.try_into().ok()?));
        self.changed = true;
        Some(())
    }
    pub(crate) fn changed_amount(&self) -> Option<u32> {
        self.changed.then_some(self.amount?.1)
    }
}

impl PlayerDocument {
    pub(crate) fn take_activity_fields(&mut self) {
        use prost::Message;
        for (id, row) in self.activity_rows.iter_mut().map(|(&id, r)| (id, r)).chain(
            self.activity_order.iter_mut().flatten().filter_map(|s| {
                if let Slot::Extra(id, r) = s {
                    Some((*id, r))
                } else {
                    None
                }
            }),
        ) {
            let permanent = self.activity_permanent.as_ref();
            let fleet = permanent.is_some_and(|s| s.fleets.contains_key(&id));
            let operation = permanent.is_some_and(|s| s.operation_activities.contains_key(&id));
            let pass = self
                .charge_state
                .as_ref()
                .and_then(|s| s.passes.get(&id))
                .and_then(|b| crate::proto::Activityinfo::decode(b.as_slice()).ok());
            let cleared = self
                .battle_packets
                .as_mut()
                .and_then(|s| s.cooperative_progress.cleared.get_mut(&id));
            if !fleet && !operation && pass.is_none() && cleared.is_none() {
                continue;
            }
            let Some(mut m) = WireMessage::parse(&row.body) else {
                continue;
            };
            if row.stages.is_none()
                && let Some(cleared) = cleared
            {
                let stage_order: Vec<_> = m
                    .repeated(7)
                    .filter_map(|v| u32::try_from(v.as_varint()?).ok())
                    .collect();
                cleared.extend(&stage_order);
                row.stages = Some(stage_order);
            }
            if operation && !row.changed {
                row.amount = None;
            }
            if let Some(n) = pass.as_ref().and_then(|p| p.data1)
                && !operation
                && !row.changed
            {
                let (pos, old) = row.amount.unwrap_or((usize::MAX, 0));
                row.amount = Some((pos, n.max(old)));
            }
            m.fields.retain(|f| {
                !(fleet && f.tag == 11
                    || operation && matches!(f.tag, 4..=8)
                    || pass.is_some() && matches!(f.tag, 4 | 8)
                    || row.stages.is_some() && f.tag == 7)
            });
            row.body = m.encode();
        }
    }

    fn current_activity(&self, id: u32, with_stages: bool) -> Option<Vec<u8>> {
        self.current_activity_row(id, self.activity_rows.get(&id)?, with_stages)
    }
    fn current_activity_row(&self, id: u32, row: &Row, with_stages: bool) -> Option<Vec<u8>> {
        use prost::Message;
        let body = row.packet()?;
        let state = self.activity_permanent.as_ref();
        let operation = state.and_then(|s| s.operation_info(id));
        let fleet = state.and_then(|s| s.fleets.get(&id));
        let pass = self.charge_state.as_ref().and_then(|s| s.passes.get(&id));
        if fleet.is_none() && operation.is_none() && pass.is_none() && row.stages.is_none() {
            return Some(body);
        }
        let mut info = crate::proto::Activityinfo::decode(body.as_slice()).ok()?;
        if let Some(order) = &row.stages {
            info.data1_list = order.clone();
            if with_stages
                && let Some(stages) = self
                    .battle_packets
                    .as_ref()
                    .and_then(|b| b.cooperative_progress.cleared.get(&id))
            {
                info.data1_list
                    .extend(stages.iter().filter(|id| !order.contains(id)));
            }
        }
        if let Some(fleet) = fleet {
            info.group_list = crate::proto::Activityinfo::decode(fleet.as_slice())
                .ok()?
                .group_list;
        }
        if let Some(op) = operation {
            info.data1 = op.data1;
            info.data2 = op.data2;
            info.data3 = op.data3;
            info.data4 = op.data4;
            info.data1_list = op.data1_list;
            info.data2_list = op.data2_list;
        }
        if let Some(pass) = pass {
            let pass = crate::proto::Activityinfo::decode(pass.as_slice()).ok()?;
            info.data1 = info.data1.max(pass.data1);
            info.data2 = pass.data2;
            info.data2_list = pass.data2_list;
        }
        if let Some(n) = row.changed_amount() {
            info.data1 = Some(n);
        }
        Some(info.encode_to_vec())
    }
    pub(crate) fn change_activity_amount(&mut self, id: u32, delta: i64) -> Option<()> {
        use prost::Message;
        let current = self.current_activity(id, true)?;
        let value = crate::proto::Activityinfo::decode(current.as_slice())
            .ok()?
            .data1
            .unwrap_or(0);
        let values = self
            .activity_order
            .as_ref()?
            .iter()
            .enumerate()
            .filter_map(|(i, slot)| match slot {
                Slot::Extra(k, r) if *k == id => Some(
                    self.current_activity_row(id, r, true)
                        .and_then(|b| crate::proto::Activityinfo::decode(b.as_slice()).ok())
                        .map(|t| (i, t.data1.unwrap_or(0))),
                ),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        for (i, n) in values {
            if let Slot::Extra(_, r) = self.activity_order.as_mut()?.get_mut(i)? {
                r.amount = Some((r.amount.map_or(usize::MAX, |p| p.0), n));
                r.change(delta)?;
            }
        }
        let row = self.activity_rows.get_mut(&id)?;
        row.amount = Some((row.amount.map_or(usize::MAX, |p| p.0), value));
        row.change(delta)
    }
    pub(crate) fn import_activities(&mut self, bytes: &[u8]) -> Option<()> {
        let mut order = Vec::new();
        let mut rows = BTreeMap::new();
        for f in WireMessage::parse(bytes)?.fields {
            if f.tag == 1 {
                let (id, mut row) = Row::import(f.value.as_bytes()?)?;
                if let Some(shop) = &self.activity_shop_purchases {
                    let tickets = shop
                        .build_tickets
                        .get(&id)
                        .copied()
                        .unwrap_or(0)
                        .checked_add(i64::from(
                            shop.virtual_items.get(&id).copied().unwrap_or(0),
                        ))?;
                    if tickets != 0 {
                        row.change(tickets)?;
                    }
                }
                if let Some(points) = self.shop_activity_points.get(&id) {
                    row.change(i64::from(*points))?;
                }
                if let std::collections::btree_map::Entry::Vacant(e) = rows.entry(id) {
                    e.insert(row);
                    order.push(Slot::Activity(id));
                } else {
                    order.push(Slot::Extra(id, row));
                }
            } else {
                order.push(Slot::Field(WireMessage { fields: vec![f] }.encode()));
            }
        }
        if let Some(shop) = &mut self.activity_shop_purchases {
            shop.build_tickets.retain(|id, _| !rows.contains_key(id));
            shop.virtual_items.retain(|id, _| !rows.contains_key(id));
        }
        self.shop_activity_points
            .retain(|id, _| !rows.contains_key(id));
        self.activity_rows = rows;
        self.activity_order = Some(order);
        Some(())
    }
    pub(crate) fn activity_packet(&self) -> Option<Vec<u8>> {
        self.activity_packet_for(true)
    }
    pub(crate) fn activity_packet_for(&self, with_stages: bool) -> Option<Vec<u8>> {
        let mut body = Vec::new();
        for slot in self.activity_order.as_ref()? {
            match slot {
                Slot::Field(b) => body.extend(b),
                Slot::Extra(id, r) => body.extend(
                    WireMessage {
                        fields: vec![WireField {
                            tag: 1,
                            value: WireValue::LengthDelimited(self.current_activity_row(
                                *id,
                                r,
                                with_stages,
                            )?),
                        }],
                    }
                    .encode(),
                ),
                Slot::Activity(id) => body.extend(
                    WireMessage {
                        fields: vec![WireField {
                            tag: 1,
                            value: WireValue::LengthDelimited(
                                self.current_activity(*id, with_stages)?,
                            ),
                        }],
                    }
                    .encode(),
                ),
            }
        }
        Some(body)
    }
    pub(crate) fn changed_amounts(&self) -> BTreeMap<u32, std::collections::VecDeque<Option<u32>>> {
        let mut result = BTreeMap::<u32, std::collections::VecDeque<_>>::new();
        for slot in self.activity_order.iter().flatten() {
            let (id, r) = match slot {
                Slot::Activity(id) => (*id, self.activity_rows.get(id)),
                Slot::Extra(id, r) => (*id, Some(r)),
                _ => continue,
            };
            result
                .entry(id)
                .or_default()
                .push_back(r.and_then(Row::changed_amount));
        }
        result
    }
    pub fn activity_points(&self, id: u32) -> u32 {
        self.activity_rows
            .get(&id)
            .and_then(|r| r.amount.map(|(_, n)| n))
            .or_else(|| self.shop_activity_points.get(&id).copied())
            .unwrap_or(0)
    }
    pub(crate) fn credit_activity(&mut self, id: u32, count: u32) -> Option<()> {
        if self.activity_rows.contains_key(&id) {
            return self.change_activity_amount(id, count.into());
        }
        let n = self.shop_activity_points.entry(id).or_default();
        *n = n.checked_add(count)?;
        Some(())
    }
}
