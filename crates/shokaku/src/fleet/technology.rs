use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory, Ledger},
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{
        Cs64001, Cs64003, Cs64005, Cs64007, Cs64009, Dropinfo, Fleettech, Sc64002, Sc64004,
        Sc64006, Sc64008, Sc64010, Techset,
    },
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const INVALID: u32 = 1;
const GROUPS: [u32; 4] = [1, 2, 3, 4];
const COSTS: [u32; 9] = [1000, 1200, 1500, 3000, 4000, 5000, 10000, 12000, 15000];
const TIMES: [u32; 9] = [1800, 3600, 7200, 14400, 21600, 28800, 50400, 68400, 86400];
const IRONBLOOD_COSTS: [u32; 9] = [1500, 1800, 2250, 4500, 6000, 7500, 15000, 18000, 22500];
const IRONBLOOD_TIMES: [u32; 9] = [
    2700, 5400, 10800, 21600, 32400, 43200, 75600, 102600, 129600,
];
const MAX_TECHSET_ENTRIES: usize = 256;
const MAX_TECHSET_SHIP_TYPE: u32 = 30;
const MAX_TECHSET_ATTR_TYPE: u32 = 12;
const REWARDS: [Drop; 3] = [
    Drop {
        kind: DropKind::Item,
        id: 15012,
        count: 50,
    },
    Drop {
        kind: DropKind::Item,
        id: 15008,
        count: 100,
    },
    Drop {
        kind: DropKind::Resource,
        id: 1,
        count: 1000,
    },
];

pub struct Start;
impl Packet for Start {
    const REQUEST: u16 = 64001;
    const RESPONSE: u16 = 64002;
    type Request = Cs64001;
    type Response = Sc64002;
}
pub struct Finish;
impl Packet for Finish {
    const REQUEST: u16 = 64003;
    const RESPONSE: u16 = 64004;
    type Request = Cs64003;
    type Response = Sc64004;
}
pub struct Award;
impl Packet for Award {
    const REQUEST: u16 = 64005;
    const RESPONSE: u16 = 64006;
    type Request = Cs64005;
    type Response = Sc64006;
}
pub struct AwardAll;
impl Packet for AwardAll {
    const REQUEST: u16 = 64007;
    const RESPONSE: u16 = 64008;
    type Request = Cs64007;
    type Response = Sc64008;
}

pub struct SetAttrAddition;
impl Packet for SetAttrAddition {
    const REQUEST: u16 = 64009;
    const RESPONSE: u16 = 64010;
    type Request = Cs64009;
    type Response = Sc64010;
    fn valid_payload(payload: &[u8]) -> bool {
        use crate::packet::Required;
        let Some(wire) = crate::wire::WireMessage::parse(payload) else {
            return false;
        };
        wire.repeated(1).all(|value| {
            value
                .as_bytes()
                .is_some_and(|bytes| crate::wire::has_fields(bytes, Techset::REQUIRED))
        })
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FleetTechnologyAttrAddition {
    pub ship_type: u32,
    pub attr_type: u32,
    pub set_value: u32,
}

impl FleetTechnologyAttrAddition {
    pub fn valid_list(values: &[Self]) -> bool {
        let mut seen = std::collections::BTreeSet::new();
        values.len() <= MAX_TECHSET_ENTRIES
            && values.iter().all(|value| {
                (1..=MAX_TECHSET_SHIP_TYPE).contains(&value.ship_type)
                    && (1..=MAX_TECHSET_ATTR_TYPE).contains(&value.attr_type)
                    && seen.insert((value.ship_type, value.attr_type))
            })
    }
}

pub fn set_attr_addition(ctx: &Ctx<'_>, commander: Commander, req: Cs64009) -> Option<Sc64010> {
    let values = req
        .techset_list
        .into_iter()
        .map(|value| FleetTechnologyAttrAddition {
            ship_type: value.ship_type,
            attr_type: value.attr_type,
            set_value: value.set_value,
        })
        .collect::<Vec<_>>();
    if !FleetTechnologyAttrAddition::valid_list(&values) {
        return Some(Sc64010 { result: INVALID });
    }
    if let Some(rows) = ctx
        .gamedata
        .and_then(|data| data.world_table("fleet_tech_ship_template"))
    {
        let mut maximums = BTreeMap::<(u32, u32), u32>::new();
        for row in rows.values() {
            for (types, attr, value) in [
                ("add_get_shiptype", "add_get_attr", "add_get_value"),
                ("add_level_shiptype", "add_level_attr", "add_level_value"),
            ] {
                let (Some(attr), Some(value)) = (row[attr].as_u64(), row[value].as_u64()) else {
                    continue;
                };
                for ship in row[types]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|v| v.as_u64())
                {
                    let total = maximums.entry((ship as u32, attr as u32)).or_default();
                    *total = total.saturating_add(value as u32);
                }
            }
        }
        if values.iter().any(|value| {
            value.set_value
                > maximums
                    .get(&(value.ship_type, value.attr_type))
                    .copied()
                    .unwrap_or(0)
        }) {
            return Some(Sc64010 { result: INVALID });
        }
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        doc.fleet_technology_attr_additions = Some(values);
        doc.fleet_extra_attrs.clear();
        Ok::<_, ()>(())
    })?;
    Some(Sc64010 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FleetTechnologyState {
    pub groups: BTreeMap<u32, FleetTechnologyGroup>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FleetTechnologyGroup {
    pub effect_tech_id: u32,
    pub study_tech_id: u32,
    pub study_finish_time: u32,
    pub rewarded_tech: u32,
}

impl FleetTechnologyState {
    pub(crate) fn import(
        doc: &mut crate::player::document::PlayerDocument,
        bytes: &[u8],
    ) -> Option<()> {
        let packet = crate::proto::Sc64000::decode(bytes).ok()?;
        if packet.encode_to_vec() != bytes {
            return None;
        }
        let mut state = Self::default();
        let mut order = Vec::new();
        let mut extra = BTreeMap::new();
        for row in packet.tech_list {
            let id = row.group_id;
            if GROUPS.contains(&id) && !state.groups.contains_key(&id) {
                state.groups.insert(
                    id,
                    FleetTechnologyGroup {
                        effect_tech_id: row.effect_tech_id,
                        study_tech_id: row.study_tech_id,
                        study_finish_time: row.study_finish_time,
                        rewarded_tech: row.rewarded_tech,
                    },
                );
                if !state.valid() {
                    state.groups.remove(&id);
                    extra.insert(order.len(), row.encode_to_vec());
                }
            } else {
                extra.insert(order.len(), row.encode_to_vec());
            }
            order.push(id);
        }
        for group in GROUPS {
            state.groups.entry(group).or_default();
        }
        let attrs = packet
            .techset_list
            .iter()
            .map(|row| FleetTechnologyAttrAddition {
                ship_type: row.ship_type,
                attr_type: row.attr_type,
                set_value: row.set_value,
            })
            .collect::<Vec<_>>();
        if doc.fleet_technology_attr_additions.is_none() {
            if FleetTechnologyAttrAddition::valid_list(&attrs) {
                doc.fleet_technology_attr_additions = Some(attrs);
            } else {
                doc.fleet_extra_attrs = packet
                    .techset_list
                    .iter()
                    .map(Message::encode_to_vec)
                    .collect();
            }
        }
        if doc.fleet_technology.is_some() {
            order = GROUPS.to_vec();
            extra.clear();
        }
        doc.fleet_extra_groups = extra;
        doc.fleet_technology_order = Some(order);
        doc.fleet_technology.get_or_insert(state);
        Some(())
    }

    pub(crate) fn packet(
        &self,
        order: &[u32],
        attrs: &[FleetTechnologyAttrAddition],
        extra: &BTreeMap<usize, Vec<u8>>,
    ) -> crate::proto::Sc64000 {
        let groups = self.projection();
        crate::proto::Sc64000 {
            tech_list: order
                .iter()
                .enumerate()
                .filter_map(|(i, id)| {
                    extra
                        .get(&i)
                        .and_then(|bytes| Fleettech::decode(bytes.as_slice()).ok())
                        .or_else(|| groups.iter().find(|g| g.group_id == *id).cloned())
                })
                .collect(),
            techset_list: attrs
                .iter()
                .map(|v| Techset {
                    ship_type: v.ship_type,
                    attr_type: v.attr_type,
                    set_value: v.set_value,
                })
                .collect(),
        }
    }
    pub fn valid(&self) -> bool {
        self.groups.len() <= 4
            && self.groups.iter().all(|(id, group)| {
                GROUPS.contains(id)
                    && valid_tech(*id, group.effect_tech_id)
                    && valid_tech(*id, group.study_tech_id)
                    && valid_tech(*id, group.rewarded_tech)
                    && ((group.study_tech_id == 0 && group.study_finish_time == 0)
                        || (group.study_tech_id != 0 && group.study_finish_time != 0))
                    && (group.rewarded_tech == 0 || group.rewarded_tech <= group.effect_tech_id)
            })
    }

    fn from_snapshot(ctx: &Ctx<'_>) -> Self {
        let mut state = Self::default();
        if let Some(frame) = ctx.snapshot.and_then(|snapshot| snapshot.frame(64000))
            && let Ok(message) = crate::proto::Sc64000::decode(frame.payload.as_slice())
        {
            for tech in message.tech_list {
                if GROUPS.contains(&tech.group_id) {
                    state.groups.insert(
                        tech.group_id,
                        FleetTechnologyGroup {
                            effect_tech_id: tech.effect_tech_id,
                            study_tech_id: tech.study_tech_id,
                            study_finish_time: tech.study_finish_time,
                            rewarded_tech: tech.rewarded_tech,
                        },
                    );
                }
            }
        }
        for id in GROUPS {
            state.groups.entry(id).or_default();
        }
        state
    }

    pub fn projection(&self) -> Vec<Fleettech> {
        GROUPS
            .iter()
            .map(|id| {
                let group = self.groups.get(id).cloned().unwrap_or_default();
                Fleettech {
                    group_id: *id,
                    effect_tech_id: group.effect_tech_id,
                    study_tech_id: group.study_tech_id,
                    study_finish_time: group.study_finish_time,
                    rewarded_tech: group.rewarded_tech,
                }
            })
            .collect()
    }
}

fn valid_tech(group: u32, tech: u32) -> bool {
    tech == 0 || (1000 * group + 1..=1000 * group + 9).contains(&tech)
}

fn index(group: u32, tech: u32) -> Option<usize> {
    if !GROUPS.contains(&group) || !valid_tech(group, tech) || tech == 0 {
        None
    } else {
        Some((tech % 1000 - 1) as usize)
    }
}

fn cost(group: u32, tech: u32) -> Option<u32> {
    let i = index(group, tech)?;
    Some(if group == 4 {
        IRONBLOOD_COSTS[i]
    } else {
        COSTS[i]
    })
}

fn duration(group: u32, tech: u32) -> Option<u32> {
    let i = index(group, tech)?;
    Some(if group == 4 {
        IRONBLOOD_TIMES[i]
    } else {
        TIMES[i]
    })
}

fn next_tech(group: u32, current: u32) -> Option<u32> {
    let tech = if current == 0 {
        group * 1000 + 1
    } else {
        current + 1
    };
    index(group, tech).map(|_| tech)
}

fn grants(ledger: &mut Ledger, ctx: &Ctx<'_>, drops: &[Drop]) -> Result<Vec<Dropinfo>, ()> {
    let snapshot = ctx.snapshot.ok_or(())?;
    let inventory = Inventory::starting(snapshot).ok_or(())?;
    let next = inventory.grant(ledger, drops).map_err(|_| ())?;
    *ledger = next;
    Ok(drops
        .iter()
        .map(|drop| Dropinfo {
            r#type: match drop.kind {
                DropKind::Resource => 1,
                DropKind::Item => 2,
                DropKind::Unsupported(_) => 0,
            },
            id: drop.id,
            number: drop.count as u32,
        })
        .collect())
}

fn collect_group(
    state: &mut FleetTechnologyState,
    group_id: u32,
    requested: Option<u32>,
    rewards: &mut Vec<Drop>,
) -> Result<(), ()> {
    let group = state.groups.get_mut(&group_id).ok_or(())?;
    let mut next = next_tech(group_id, group.rewarded_tech);
    let mut collected = false;
    while let Some(tech) = next {
        if tech > group.effect_tech_id || requested.is_some_and(|id| id != tech) {
            break;
        }
        rewards.extend(REWARDS.iter().cloned());
        group.rewarded_tech = tech;
        collected = true;
        if requested.is_some() {
            break;
        }
        next = next_tech(group_id, group.rewarded_tech);
    }
    if !collected {
        return Err(());
    }
    Ok(())
}

pub fn start(ctx: &Ctx<'_>, commander: Commander, req: Cs64001) -> Option<Sc64002> {
    let now = ctx.clock.unix_seconds();
    let Some(cost) = cost(req.tech_group_id, req.tech_id) else {
        return Some(Sc64002 { result: INVALID });
    };
    let Some(duration) = duration(req.tech_group_id, req.tech_id) else {
        return Some(Sc64002 { result: INVALID });
    };
    let snapshot = ctx.snapshot?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc
            .fleet_technology
            .take()
            .unwrap_or_else(|| FleetTechnologyState::from_snapshot(ctx));
        if state.groups.values().any(|group| group.study_tech_id != 0) {
            doc.fleet_technology = Some(state);
            return Err(());
        }
        let group = state.groups.get_mut(&req.tech_group_id).ok_or(())?;
        if next_tech(req.tech_group_id, group.effect_tech_id) != Some(req.tech_id) {
            doc.fleet_technology = Some(state);
            return Err(());
        }
        let inventory = Inventory::starting(snapshot).ok_or(())?;
        let ledger = doc.inventory.get_or_insert_with(Default::default);
        *ledger = inventory
            .spend(
                ledger,
                &[Cost {
                    kind: DropKind::Resource,
                    id: 1,
                    count: u64::from(cost),
                }],
            )
            .map_err(|_| ())?;
        group.study_tech_id = req.tech_id;
        group.study_finish_time = now.saturating_add(duration);
        doc.fleet_technology = Some(state);
        if let Some(order) = &mut doc.fleet_technology_order {
            *order = GROUPS.to_vec();
            doc.fleet_extra_groups.clear();
        }
        Ok(())
    })?;
    Some(Sc64002 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

pub fn finish(ctx: &Ctx<'_>, commander: Commander, req: Cs64003) -> Option<Sc64004> {
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc
            .fleet_technology
            .take()
            .unwrap_or_else(|| FleetTechnologyState::from_snapshot(ctx));
        let group = state.groups.get_mut(&req.tech_group_id).ok_or(())?;
        if group.study_tech_id == 0 || group.study_finish_time > now {
            doc.fleet_technology = Some(state);
            return Err(());
        }
        group.effect_tech_id = group.study_tech_id;
        group.study_tech_id = 0;
        group.study_finish_time = 0;
        doc.fleet_technology = Some(state);
        if let Some(order) = &mut doc.fleet_technology_order {
            *order = GROUPS.to_vec();
            doc.fleet_extra_groups.clear();
        }
        Ok(())
    })?;
    Some(Sc64004 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

pub fn award(ctx: &Ctx<'_>, commander: Commander, req: Cs64005) -> Option<Sc64006> {
    let snapshot = ctx.snapshot?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc
            .fleet_technology
            .take()
            .unwrap_or_else(|| FleetTechnologyState::from_snapshot(ctx));
        let mut drops = Vec::new();
        if collect_group(&mut state, req.group_id, Some(req.tech_id), &mut drops).is_err() {
            doc.fleet_technology = Some(state);
            return Err(());
        }
        let rewards = grants(
            doc.inventory.get_or_insert_with(Default::default),
            ctx,
            &drops,
        )?;
        doc.fleet_technology = Some(state);
        if let Some(order) = &mut doc.fleet_technology_order {
            *order = GROUPS.to_vec();
            doc.fleet_extra_groups.clear();
        }
        Ok(rewards)
    });
    let _ = snapshot;
    let result = result?;
    Some(match result {
        Ok(rewards) => Sc64006 { result: 0, rewards },
        Err(_) => Sc64006 {
            result: INVALID,
            rewards: Vec::new(),
        },
    })
}

pub fn award_all(ctx: &Ctx<'_>, commander: Commander, req: Cs64007) -> Option<Sc64008> {
    if req.r#type != 1 {
        return Some(Sc64008 {
            result: INVALID,
            rewards: Vec::new(),
        });
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc
            .fleet_technology
            .take()
            .unwrap_or_else(|| FleetTechnologyState::from_snapshot(ctx));
        let mut drops = Vec::new();
        let mut count = 0;
        for group in GROUPS {
            let before = drops.len();
            if collect_group(&mut state, group, None, &mut drops).is_ok() {
                count += 1;
            }
            if drops.len() == before {
                continue;
            }
        }
        if count == 0 {
            doc.fleet_technology = Some(state);
            return Err(());
        }
        let rewards = grants(
            doc.inventory.get_or_insert_with(Default::default),
            ctx,
            &drops,
        )?;
        doc.fleet_technology = Some(state);
        if let Some(order) = &mut doc.fleet_technology_order {
            *order = GROUPS.to_vec();
            doc.fleet_extra_groups.clear();
        }
        Ok(rewards)
    })?;
    Some(match result {
        Ok(rewards) => Sc64008 { result: 0, rewards },
        Err(_) => Sc64008 {
            result: INVALID,
            rewards: Vec::new(),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fleet_technology_configuration_matches_lua_levels() {
        assert_eq!(cost(1, 1001), Some(1000));
        assert_eq!(duration(1, 1009), Some(86400));
        assert_eq!(cost(4, 4001), Some(1500));
        assert_eq!(duration(4, 4009), Some(129600));
    }

    #[test]
    fn fleet_technology_attribute_selection_replaces_unique_valid_entries() {
        let values = vec![
            FleetTechnologyAttrAddition {
                ship_type: 1,
                attr_type: 1,
                set_value: 10,
            },
            FleetTechnologyAttrAddition {
                ship_type: 2,
                attr_type: 12,
                set_value: 100,
            },
        ];
        assert!(FleetTechnologyAttrAddition::valid_list(&values));
        assert!(!FleetTechnologyAttrAddition::valid_list(&[
            values[0].clone(),
            values[0].clone(),
        ]));
    }

    #[test]
    fn award_progression_is_ordered_and_awards_three_configured_drops() {
        let mut state = FleetTechnologyState::default();
        state.groups.insert(
            1,
            FleetTechnologyGroup {
                effect_tech_id: 1002,
                ..Default::default()
            },
        );
        let mut rewards = Vec::new();
        collect_group(&mut state, 1, Some(1001), &mut rewards).unwrap();
        assert_eq!(rewards, REWARDS);
        assert_eq!(state.groups[&1].rewarded_tech, 1001);
        assert!(collect_group(&mut state, 1, Some(1002), &mut Vec::new()).is_ok());
        assert_eq!(state.groups[&1].rewarded_tech, 1002);
    }
}
