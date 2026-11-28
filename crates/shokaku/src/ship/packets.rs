use std::collections::{BTreeMap, BTreeSet};

use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::player::store::StoreError;
use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{self, Cs11755, Cs12002, Cs12004, Cs12006, Sc11756, Sc12003, Sc12005, Sc12007},
};

const MAX_BUILD_QUEUE: usize = 10;
pub const BUILDING_TIME: u32 = 1_500;
const BUILD_COSTS: [(u32, u32, u32, u32); 17] = [
    (1_500, 2, 2, 2),
    (600, 1, 1, 1),
    (1_500, 2, 2, 2),
    (1_500, 2, 2, 2),
    (1_500, 2, 2, 2),
    (1_500, 2, 2, 2),
    (600, 1, 1, 1),
    (1_500, 2, 2, 2),
    (600, 1, 1, 1),
    (1_500, 2, 2, 0),
    (1_500, 1, 1, 0),
    (1_500, 2, 2, 2),
    (1_500, 2, 2, 2),
    (1_500, 2, 2, 2),
    (1_500, 2, 2, 2),
    (1_500, 2, 2, 0),
    (1_500, 2, 2, 0),
];
const MAX_EQUIP_SLOTS: u32 = 6;
const MAX_RETIRED_SHIPS: usize = 65_536;
const RETIRE_GOLD_BY_SHIP_TYPE: [(u32, u32); 24] = [
    (1, 12),
    (2, 14),
    (3, 18),
    (4, 22),
    (5, 26),
    (6, 16),
    (7, 24),
    (8, 10),
    (9, 18),
    (10, 25),
    (11, 15),
    (12, 13),
    (13, 13),
    (14, 0),
    (15, 0),
    (16, 0),
    (17, 10),
    (18, 19),
    (19, 11),
    (20, 12),
    (21, 12),
    (22, 12),
    (23, 14),
    (24, 22),
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildEntry {
    pub finish_time: u32,
    pub build_id: u32,
}

pub struct Build;
impl Packet for Build {
    const REQUEST: u16 = 12_002;
    const RESPONSE: u16 = 12_003;
    type Request = Cs12002;
    type Response = Sc12003;
}

pub struct Retire;
impl Packet for Retire {
    const REQUEST: u16 = 12_004;
    const RESPONSE: u16 = 12_005;
    type Request = Cs12004;
    type Response = Sc12005;
}

pub struct Equip;
impl Packet for Equip {
    const REQUEST: u16 = 12_006;
    const RESPONSE: u16 = 12_007;
    type Request = Cs12006;
    type Response = Sc12007;
}

pub struct RefluxAward;
impl Packet for RefluxAward {
    const REQUEST: u16 = 11_755;
    const RESPONSE: u16 = 11_756;
    type Request = Cs11755;
    type Response = Sc11756;
}

pub fn build(ctx: &Ctx<'_>, commander: Commander, request: Cs12002) -> Option<Sc12003> {
    let snapshot = ctx.snapshot?;
    let base = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let baseline_dock = snapshot
        .frames()
        .find(|frame| frame.packet_id == 12024)
        .and_then(|frame| proto::Sc12024::decode(frame.payload.as_slice()).ok());
    let costs = *BUILD_COSTS.get(request.id.checked_sub(1)? as usize)?;
    let result = write_outcome(ctx.player_state?.write(Some(commander.0), |doc| {
        let count = usize::try_from(request.count).map_err(|_| ())?;
        let baseline_count = baseline_dock
            .as_ref()
            .map_or(0, |dock| dock.worklist_list.len());
        if request.costtype != 0
            || count == 0
            || count > MAX_BUILD_QUEUE
            || baseline_count + doc.ship_builds.len() + count > MAX_BUILD_QUEUE
        {
            return Err(());
        }
        let item_count = u64::from(costs.1)
            .checked_mul(u64::from(request.count))
            .ok_or(())?;
        let gold_count = u64::from(costs.0)
            .checked_mul(u64::from(request.count))
            .ok_or(())?;
        let ledger = doc.inventory.clone().unwrap_or_default();
        let ledger = base
            .spend(
                &ledger,
                &[
                    Cost {
                        kind: DropKind::Resource,
                        id: 1,
                        count: gold_count,
                    },
                    Cost {
                        kind: DropKind::Item,
                        id: 20_001,
                        count: item_count,
                    },
                ],
            )
            .map_err(|_| ())?;
        let now = ctx.clock.unix_seconds();
        let mut infos = Vec::new();
        for index in 0..count {
            let dock_delay = u32::try_from((baseline_count + doc.ship_builds.len() + index) / 2)
                .map_err(|_| ())?
                .checked_mul(BUILDING_TIME)
                .ok_or(())?;
            let finish_time = now
                .checked_add(BUILDING_TIME)
                .and_then(|time| time.checked_add(dock_delay))
                .ok_or(())?;
            doc.ship_builds.push(BuildEntry {
                finish_time,
                build_id: request.id,
            });
            infos.push(proto::Buildinfo {
                time: BUILDING_TIME,
                finish_time,
                build_id: request.id,
            });
        }
        let exchange_count = doc.regular_build_exchange_count.unwrap_or_else(|| {
            baseline_dock
                .as_ref()
                .map_or(0, |state| state.exchange_count)
        });
        doc.regular_build_exchange_count = Some(
            exchange_count
                .saturating_add(costs.3.saturating_mul(request.count))
                .min(400),
        );
        doc.inventory = Some(ledger);
        Ok::<_, ()>(infos)
    }))?;
    match result {
        Ok(build_info) => Some(Sc12003 {
            result: 0,
            build_info,
        }),
        Err(()) => Some(Sc12003 {
            result: 1,
            build_info: Vec::new(),
        }),
    }
}

pub fn equip(ctx: &Ctx<'_>, commander: Commander, request: Cs12006) -> Option<Sc12007> {
    let snapshot = ctx.snapshot?;
    let base = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let result = write_outcome(ctx.player_state?.write(Some(commander.0), |doc| {
        if request.r#type != 0 || !(1..=MAX_EQUIP_SLOTS).contains(&request.pos) {
            return Err(());
        }
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        if !roster.owned_ids().contains(&request.ship_id) {
            return Err(());
        }
        let ship = roster
            .ship_bytes(request.ship_id)
            .and_then(|bytes| crate::wire::WireMessage::parse(&bytes))
            .ok_or(())?;
        if ship.repeated(5).count() < request.pos as usize {
            return Err(());
        }
        let template_id = ship
            .last_varint(2)
            .and_then(|id| u32::try_from(id).ok())
            .ok_or(())?;
        let template = ctx
            .gamedata
            .and_then(|data| data.ship_template(template_id))
            .ok_or(())?;
        let equipment_data = &ctx.gamedata.ok_or(())?.equipment_templates;
        let current = doc
            .ship_equipment
            .get(&request.ship_id)
            .and_then(|slots| slots.get(&request.pos))
            .copied()
            .or_else(|| {
                roster.ship_bytes(request.ship_id).and_then(|bytes| {
                    let ship = crate::wire::WireMessage::parse(&bytes)?;
                    ship.repeated(5)
                        .nth(request.pos as usize - 1)?
                        .as_bytes()
                        .and_then(crate::wire::WireMessage::parse)?
                        .last_varint(1)
                        .and_then(|id| u32::try_from(id).ok())
                })
            })
            .unwrap_or(0);
        if current == request.equip_id {
            return Err(());
        }
        if request.equip_id != 0 {
            let equip = equipment_data.get(&request.equip_id).ok_or(())?;
            let equip_type = equip
                .get("type")
                .and_then(Value::as_u64)
                .and_then(|value| u32::try_from(value).ok())
                .ok_or(())?;
            let allowed = match request.pos {
                1 => template.equip_id_1.as_ref(),
                2 => template.equip_id_2.as_ref(),
                3 => template.equip_id_3.as_ref(),
                _ => None,
            }
            .ok_or(())?;
            if !numbered_values(allowed).contains(&equip_type) {
                return Err(());
            }
            let equip_limit = equip
                .get("equip_limit")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            if equip_limit != 0 {
                for (index, slot) in ship.repeated(5).enumerate() {
                    let pos = index as u32 + 1;
                    if pos == request.pos {
                        continue;
                    }
                    let existing_id = doc
                        .ship_equipment
                        .get(&request.ship_id)
                        .and_then(|slots| slots.get(&pos))
                        .copied()
                        .or_else(|| {
                            slot.as_bytes()
                                .and_then(crate::wire::WireMessage::parse)
                                .and_then(|item| item.last_varint(1))
                                .and_then(|id| u32::try_from(id).ok())
                        })
                        .unwrap_or(0);
                    if existing_id != 0
                        && equipment_data
                            .get(&existing_id)
                            .and_then(|row| row.get("equip_limit"))
                            .and_then(Value::as_u64)
                            == Some(equip_limit)
                    {
                        return Err(());
                    }
                }
            }
        }
        let mut ledger = doc.inventory.clone().unwrap_or_default();
        if request.equip_id != 0 {
            ledger = base
                .spend(
                    &ledger,
                    &[Cost {
                        kind: DropKind::Item,
                        id: request.equip_id,
                        count: 1,
                    }],
                )
                .map_err(|_| ())?;
        }
        if current != 0 {
            ledger = base
                .grant(
                    &ledger,
                    &[Drop {
                        kind: DropKind::Item,
                        id: current,
                        count: 1,
                    }],
                )
                .map_err(|_| ())?;
        }
        let slots = doc.ship_equipment.entry(request.ship_id).or_default();
        if request.equip_id == 0 {
            slots.remove(&request.pos);
        } else {
            slots.insert(request.pos, request.equip_id);
        }
        if slots.is_empty() {
            doc.ship_equipment.remove(&request.ship_id);
        }
        doc.inventory = Some(ledger);
        Ok::<_, ()>(())
    }))?;
    Some(Sc12007 {
        result: u32::from(result.is_err()),
    })
}

pub fn retire(ctx: &Ctx<'_>, commander: Commander, request: Cs12004) -> Option<Sc12005> {
    let snapshot = ctx.snapshot?;
    let gamedata = ctx.gamedata?;
    let result = write_outcome(ctx.player_state?.write(Some(commander.0), |doc| {
        let unique: BTreeSet<_> = request.ship_id_list.iter().copied().collect();
        if request.ship_id_list.is_empty()
            || unique.len() != request.ship_id_list.len()
            || doc.retired_ships.len().saturating_add(unique.len()) > MAX_RETIRED_SHIPS
        {
            return Err(());
        }
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        if unique
            .iter()
            .any(|id| !roster.owned_ids().contains(id) || doc.ship_locks.get(id) == Some(&true))
        {
            return Err(());
        }
        let fleets = doc
            .fleet_groups
            .clone()
            .or_else(|| snapshot.fleet_groups())
            .unwrap_or_default();
        if unique
            .iter()
            .any(|id| crate::fleet::formation::contains_ship(&fleets, *id) != Some(false))
        {
            return Err(());
        }
        let base = Inventory::from_login(
            snapshot.payload(11003).ok_or(())?,
            snapshot.payload(15001).ok_or(())?,
        )
        .ok_or(())?;
        let mut refunds = Vec::new();
        let mut gold = 0_u64;
        for id in &unique {
            let ship = roster
                .ship_bytes(*id)
                .and_then(|bytes| crate::wire::WireMessage::parse(&bytes))
                .ok_or(())?;
            let saved = doc.ship_equipment.get(id);
            let template_id = ship
                .last_varint(2)
                .and_then(|value| u32::try_from(value).ok())
                .ok_or(())?;
            let statistics = gamedata.ship_statistics(template_id).ok_or(())?;
            let ship_type = statistics.kind.ok_or(())?;
            gold = gold
                .checked_add(u64::from(
                    RETIRE_GOLD_BY_SHIP_TYPE
                        .get(ship_type.saturating_sub(1) as usize)
                        .map_or(0, |entry| if entry.0 == ship_type { entry.1 } else { 0 }),
                ))
                .ok_or(())?;
            let rarity = statistics.rarity.unwrap_or_default();
            let destroy_item_count = match rarity {
                3 => 1,
                4 => 4,
                5 => 10,
                6 => 30,
                _ => 0,
            };
            if destroy_item_count > 0 {
                refunds.push(Drop {
                    kind: DropKind::Item,
                    id: 15_001,
                    count: destroy_item_count,
                });
            }
            for (index, field) in ship.repeated(5).enumerate() {
                let base_id = field
                    .as_bytes()
                    .and_then(crate::wire::WireMessage::parse)
                    .and_then(|equip| equip.last_varint(1))
                    .and_then(|id| u32::try_from(id).ok())
                    .unwrap_or(0);
                let equip_id = saved
                    .and_then(|slots| slots.get(&(index as u32 + 1)))
                    .copied()
                    .unwrap_or(base_id);
                if equip_id != 0 {
                    refunds.push(Drop {
                        kind: DropKind::Item,
                        id: equip_id,
                        count: 1,
                    });
                }
            }
        }
        let mut grants = refunds;
        if gold > 0 {
            grants.push(Drop {
                kind: DropKind::Resource,
                id: 1,
                count: gold,
            });
        }
        let ledger = base
            .grant(&doc.inventory.clone().unwrap_or_default(), &grants)
            .map_err(|_| ())?;
        doc.inventory = Some(ledger);
        for id in &unique {
            doc.ship_equipment.remove(id);
            doc.ship_equipment_upgrades.remove(id);
            doc.retired_ships.insert(*id);
        }
        Ok::<_, ()>(())
    }))?;
    Some(match result {
        Ok(()) => Sc12005 {
            result: 0,
            ship_id_list: request.ship_id_list,
        },
        Err(()) => Sc12005 {
            result: 1,
            ship_id_list: Vec::new(),
        },
    })
}

pub fn reflux_award(ctx: &Ctx<'_>, commander: Commander, _request: Cs11755) -> Option<Sc11756> {
    const AWARD_COUNT: u32 = 1;
    const MAX_STAGES: u32 = 30;
    let snapshot = ctx.snapshot?;
    let base = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let result = write_outcome(ctx.player_state?.write(Some(commander.0), |doc| {
        let reflux = doc.reflux.as_ref().ok_or(())?;
        if reflux.return_time == 0
            || reflux.pt_stage >= MAX_STAGES
            || reflux.pt < (reflux.pt_stage + 1).saturating_mul(50)
        {
            return Err(());
        }
        let ledger = base
            .grant(
                &doc.inventory.clone().unwrap_or_default(),
                &[Drop {
                    kind: DropKind::Item,
                    id: 20001,
                    count: u64::from(AWARD_COUNT),
                }],
            )
            .map_err(|_| ())?;
        doc.reflux.as_mut().ok_or(())?.pt_stage += 1;
        doc.inventory = Some(ledger);
        Ok::<_, ()>(proto::Dropinfo {
            r#type: 2,
            id: 20_001,
            number: AWARD_COUNT,
        })
    }))?;
    Some(match result {
        Ok(drop) => Sc11756 {
            result: 0,
            award_list: vec![drop],
        },
        Err(()) => Sc11756 {
            result: 1,
            award_list: Vec::new(),
        },
    })
}

fn write_outcome<T>(outcome: Option<Result<T, StoreError<()>>>) -> Option<Result<T, ()>> {
    match outcome? {
        Ok(result) => Some(Ok(result)),
        Err(StoreError::Rejected(error)) => Some(Err(error)),
        Err(StoreError::Persist(_)) => None,
    }
}

pub fn build_projection(
    state: &[BuildEntry],
    baseline: &[proto::Buildinfo],
    updates: &std::collections::BTreeMap<u32, u32>,
) -> Vec<proto::Buildinfo> {
    baseline
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let mut entry = entry.clone();
            if let Some(finish_time) = updates.get(&(index as u32 + 1)) {
                entry.finish_time = *finish_time;
            }
            entry
        })
        .chain(state.iter().map(|entry| proto::Buildinfo {
            time: BUILDING_TIME,
            finish_time: entry.finish_time,
            build_id: entry.build_id,
        }))
        .collect()
}

fn numbered_values(value: &Value) -> Vec<u32> {
    match value {
        Value::Array(values) => values
            .iter()
            .filter_map(|value| value.as_u64().and_then(|id| u32::try_from(id).ok()))
            .collect(),
        Value::Object(values) => (1..=values.len())
            .filter_map(|index| values.get(&index.to_string()))
            .filter_map(|value| value.as_u64().and_then(|id| u32::try_from(id).ok()))
            .collect(),
        Value::Number(number) => number
            .as_u64()
            .and_then(|id| u32::try_from(id).ok())
            .into_iter()
            .collect(),
        _ => Vec::new(),
    }
}

pub fn valid_state(
    equipment: &BTreeMap<u32, BTreeMap<u32, u32>>,
    retired: &BTreeSet<u32>,
    builds: &[BuildEntry],
) -> bool {
    equipment.len() <= MAX_RETIRED_SHIPS
        && equipment.iter().all(|(&ship, slots)| {
            ship != 0
                && slots.len() <= MAX_EQUIP_SLOTS as usize
                && slots.keys().all(|pos| (1..=MAX_EQUIP_SLOTS).contains(pos))
                && slots.values().all(|id| *id != 0)
        })
        && retired.len() <= MAX_RETIRED_SHIPS
        && !retired.contains(&0)
        && builds.len() <= MAX_BUILD_QUEUE
        && builds.iter().all(|b| (1..=17).contains(&b.build_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn construction_costs_follow_client_pool_table() {
        assert_eq!(BUILD_COSTS[0], (1_500, 2, 2, 2));
        assert_eq!(BUILD_COSTS[1], (600, 1, 1, 1));
        assert_eq!(BUILD_COSTS[9].3, 0);
        assert_eq!(BUILD_COSTS.len(), 17);
    }

    #[test]
    fn persisted_equipment_retirement_and_build_state_is_bounded() {
        assert!(valid_state(&BTreeMap::new(), &BTreeSet::new(), &[]));
        let mut equipment = BTreeMap::new();
        equipment.insert(10, BTreeMap::from([(1, 20)]));
        assert!(valid_state(&equipment, &BTreeSet::new(), &[]));
        equipment.get_mut(&10).unwrap().insert(0, 21);
        assert!(!valid_state(&equipment, &BTreeSet::new(), &[]));
        assert!(!valid_state(&BTreeMap::new(), &BTreeSet::from([0]), &[]));
    }
}
