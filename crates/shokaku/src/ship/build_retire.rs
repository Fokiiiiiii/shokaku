use crate::{
    inventory::ledger as inventory,
    network::router::{Ctx, Reply},
    packet::Packet,
    player::{document::PlayerDocument, gamedata::GameData},
    proto,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const MAX_BUILDS: usize = 10;
const ACTIVE_BUILDS: usize = 2;
const BUILD_DURATION_SECONDS: u32 = 1800;
const GOLD_RESOURCE: u32 = 1;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildQueue {
    #[serde(default)]
    pub entries: Vec<BuildEntry>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildEntry {
    pub pool_id: u32,
    pub template_id: u32,
    pub duration: u32,
    pub finish_time: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct BuildCounters {
    pub slots: u32,
    draw_one: u32,
    draw_ten: u32,
}

impl BuildCounters {
    pub(crate) fn current(&self, doc: &PlayerDocument) -> Option<proto::Sc12024> {
        let empty = BuildQueue::default();
        let mut p = self.packet(
            doc.ship_build_queue.as_ref().unwrap_or(&empty),
            doc.regular_build_exchange_count?,
        );
        if doc.ship_build_queue.is_none() {
            p.worklist_list = doc
                .collected_build_slots
                .as_ref()?
                .iter()
                .map(|b| proto::Buildinfo::decode(b.as_slice()).ok())
                .collect::<Option<_>>()?;
        }
        Some(p)
    }
    pub(crate) fn packet(&self, queue: &BuildQueue, exchange_count: u32) -> proto::Sc12024 {
        proto::Sc12024 {
            worklist_count: self.slots,
            draw_count_1: self.draw_one,
            draw_count_10: self.draw_ten,
            exchange_count,
            worklist_list: queue
                .entries
                .iter()
                .map(|entry| proto::Buildinfo {
                    time: entry.duration,
                    finish_time: entry.finish_time,
                    build_id: entry.pool_id,
                })
                .collect(),
        }
    }
}

pub(crate) fn import_builds(doc: &mut PlayerDocument, bytes: &[u8]) -> Option<()> {
    let packet = proto::Sc12024::decode(bytes).ok()?;
    if packet.encode_to_vec() != bytes {
        return None;
    }
    let mut counters = BuildCounters {
        slots: packet.worklist_count,
        draw_one: packet.draw_count_1,
        draw_ten: packet.draw_count_10,
    };
    let entry = |slot: proto::Buildinfo| BuildEntry {
        pool_id: slot.build_id,
        template_id: 1,
        duration: slot.time,
        finish_time: slot.finish_time,
    };
    let mut queue = if let Some(queue) = &doc.ship_build_queue {
        counters.slots = 2;
        queue.clone()
    } else {
        let slots = match &doc.collected_build_slots {
            None => packet.worklist_list,
            Some(slots) => slots
                .iter()
                .map(|s| proto::Buildinfo::decode(s.as_slice()).ok())
                .collect::<Option<_>>()?,
        };
        BuildQueue {
            entries: slots.into_iter().map(entry).collect(),
        }
    };
    if !doc.ship_builds.is_empty() {
        counters.slots = 2;
        for (pos, slot) in queue.entries.iter_mut().enumerate() {
            if let Some(time) = doc.ship_build_updates.get(&(pos as u32 + 1)) {
                slot.finish_time = *time;
            }
        }
        queue
            .entries
            .extend(doc.ship_builds.iter().map(|s| BuildEntry {
                pool_id: s.build_id,
                template_id: 1,
                duration: super::build_queue::BUILDING_TIME,
                finish_time: s.finish_time,
            }));
    }
    doc.regular_build_exchange_count
        .get_or_insert(packet.exchange_count);
    if queue.valid() {
        doc.collected_build_slots = None;
        doc.ship_build_queue = Some(queue);
    } else {
        doc.collected_build_slots = Some(
            counters
                .packet(&queue, 0)
                .worklist_list
                .iter()
                .map(Message::encode_to_vec)
                .collect(),
        );
        doc.ship_build_queue = None;
    }
    doc.ship_builds.clear();
    doc.ship_build_updates.clear();
    doc.build_counters = Some(counters);
    Some(())
}

impl BuildQueue {
    pub(crate) fn current(
        doc: &PlayerDocument,
        snapshot: &crate::login::snapshot::Snapshot,
    ) -> Option<Self> {
        if let Some(q) = &doc.ship_build_queue {
            return Some(q.clone());
        }
        let slots = if let Some(slots) = &doc.collected_build_slots {
            slots
                .iter()
                .map(|s| proto::Buildinfo::decode(s.as_slice()).ok())
                .collect::<Option<_>>()?
        } else {
            proto::Sc12024::decode(snapshot.payload(12024)?)
                .ok()?
                .worklist_list
        };
        Some(Self {
            entries: slots
                .into_iter()
                .map(|s| BuildEntry {
                    pool_id: s.build_id,
                    template_id: 1,
                    duration: s.time,
                    finish_time: s.finish_time,
                })
                .collect(),
        })
    }
    pub fn valid(&self) -> bool {
        self.entries.len() <= MAX_BUILDS
            && self.entries.iter().all(|entry| {
                entry.pool_id != 0
                    && entry.template_id != 0
                    && entry.duration != 0
                    && entry.finish_time != 0
            })
    }
}

pub struct Build;
impl Packet for Build {
    const REQUEST: u16 = 12002;
    const RESPONSE: u16 = 12003;
    type Request = proto::Cs12002;
    type Response = proto::Sc12003;
}

pub struct Retire;
impl Packet for Retire {
    const REQUEST: u16 = 12004;
    const RESPONSE: u16 = 12005;
    type Request = proto::Cs12004;
    type Response = proto::Sc12005;
}

fn inventory(ctx: &Ctx<'_>) -> Option<inventory::Inventory> {
    let base = inventory::Inventory::starting(ctx.snapshot?)?;
    Some(base)
}

fn build_candidate(data: &GameData, pool_id: u32, seed: u32) -> Option<u32> {
    let pool = data.world_config("ship_data_create_material", pool_id)?;
    let pool_name = pool.get("name")?.as_str()?;
    let candidates = data
        .ship_groups()
        .into_iter()
        .filter_map(|group| {
            let id = group.group_type?;
            if group.handbook_type == Some(2) || data.is_meta(id * 10 + 1) {
                return None;
            }
            let text = group.description.as_ref()?.to_string();
            let matches_pool = text.contains(pool_name);
            (matches_pool && data.ship_template(id * 10 + 1).is_some()).then_some(id * 10 + 1)
        })
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        let candidates = data
            .ship_groups()
            .into_iter()
            .filter_map(|group| {
                let id = group.group_type?;
                (group.handbook_type != Some(2)
                    && !data.is_meta(id * 10 + 1)
                    && data.ship_template(id * 10 + 1).is_some())
                .then_some(id * 10 + 1)
            })
            .collect::<Vec<_>>();
        return (!candidates.is_empty()).then(|| candidates[seed as usize % candidates.len()]);
    }
    Some(candidates[seed as usize % candidates.len()])
}

pub fn build(
    ctx: &Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs12002,
) -> Option<proto::Sc12003> {
    build_with_weekly(ctx, commander, request).map(|reply| reply.response)
}

pub(crate) fn build_with_weekly(
    ctx: &Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs12002,
) -> Option<Reply<proto::Sc12003>> {
    queue_build(ctx, commander, request, false, true, |_| Ok(()))
}

pub(crate) fn build_activity(
    ctx: &Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs12002,
) -> Option<proto::Sc12003> {
    queue_build(ctx, commander, request, true, false, |_| Ok(())).map(|reply| reply.response)
}

pub(crate) fn build_event_pool(
    ctx: &Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs12002,
    update_activity: impl FnOnce(&mut PlayerDocument) -> Result<(), ()>,
) -> Option<proto::Sc12003> {
    queue_build(ctx, commander, request, false, false, update_activity).map(|reply| reply.response)
}

fn queue_build(
    ctx: &Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs12002,
    limited: bool,
    weekly: bool,
    update_activity: impl FnOnce(&mut PlayerDocument) -> Result<(), ()>,
) -> Option<Reply<proto::Sc12003>> {
    let mut response = proto::Sc12003 {
        result: 1,
        build_info: Vec::new(),
    };
    let (Some(data), Some(state), Some(base)) = (ctx.gamedata, ctx.player_state, inventory(ctx))
    else {
        return Some(response.into());
    };
    if request.costtype > 1
        || (limited && request.costtype != 0)
        || request.count == 0
        || request.count > MAX_BUILDS as u32
    {
        return Some(response.into());
    }
    let Some(pool) = data.world_config("ship_data_create_material", request.id) else {
        return Some(response.into());
    };
    let ticket_activity = if request.costtype == 1 {
        let Some(activity) = crate::activity::event_shop::build_ticket_activity(ctx, request.id)
        else {
            return Some(response.into());
        };
        Some(activity)
    } else {
        None
    };
    let now = ctx.clock.unix_seconds();
    let snapshot = ctx.snapshot?;
    let snapshot_exchange_count = || {
        snapshot
            .payload(12024)
            .and_then(|b| proto::Sc12024::decode(b).ok())
            .map_or(0, |p| p.exchange_count)
    };
    let result = state.write(Some(commander.0), |doc| {
        update_activity(doc)?;
        if limited {
            let event = doc
                .gm_event
                .as_mut()
                .filter(|event| event.open(now))
                .ok_or(())?;
            event.builds += request.count;
        }
        let mut queue = BuildQueue::current(doc, snapshot).ok_or(())?;
        if queue.entries.len() + request.count as usize > MAX_BUILDS {
            return Err(());
        }
        if let Some(activity) = &ticket_activity {
            crate::activity::event_shop::spend_build_tickets(doc, activity, request.count)
                .ok_or(())?;
        } else {
            let total = |key| {
                pool.get(key)?
                    .as_u64()?
                    .checked_mul(u64::from(request.count))
            };
            let costs = [
                inventory::Cost {
                    kind: inventory::DropKind::Resource,
                    id: GOLD_RESOURCE,
                    count: total("use_gold").ok_or(())?,
                },
                inventory::Cost {
                    kind: inventory::DropKind::Item,
                    id: pool
                        .get("use_item")
                        .and_then(serde_json::Value::as_u64)
                        .ok_or(())? as u32,
                    count: total("number_1").ok_or(())?,
                },
            ];
            doc.inventory = Some(
                base.spend(&doc.inventory.clone().unwrap_or_default(), &costs)
                    .map_err(|_| ())?,
            );
        }
        let exchange_count = pool
            .get("exchange_count")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0) as u32;
        for index in 0..request.count {
            let seed = now.wrapping_add(commander.0).wrapping_add(index);
            let template_id = if limited && seed.wrapping_mul(2654435761) % 100 < 10 {
                [9600171, 9600191][seed as usize % 2]
            } else {
                build_candidate(data, if limited { 3 } else { request.id }, seed).ok_or(())?
            };
            let mut finishes = queue
                .entries
                .iter()
                .map(|entry| entry.finish_time)
                .collect::<Vec<_>>();
            finishes.sort_unstable_by_key(|finish| std::cmp::Reverse(*finish));
            let start = if finishes.len() < ACTIVE_BUILDS {
                now
            } else {
                now.max(*finishes.get(ACTIVE_BUILDS - 1).ok_or(())?)
            };
            let finish_time = start.checked_add(BUILD_DURATION_SECONDS).ok_or(())?;
            queue.entries.push(BuildEntry {
                pool_id: request.id,
                template_id,
                duration: BUILD_DURATION_SECONDS,
                finish_time,
            });
            response.build_info.push(proto::Buildinfo {
                time: BUILD_DURATION_SECONDS,
                finish_time,
                build_id: request.id,
            });
        }
        let points_delta = u64::from(exchange_count)
            .checked_mul(u64::from(request.count))
            .ok_or(())?;
        let point_value = doc
            .regular_build_exchange_count
            .unwrap_or_else(snapshot_exchange_count)
            .saturating_add(u32::try_from(points_delta).unwrap_or(u32::MAX))
            .min(400);
        if point_value
            != doc
                .regular_build_exchange_count
                .unwrap_or_else(snapshot_exchange_count)
        {
            doc.regular_build_exchange_count = Some(point_value);
        }
        doc.ship_build_queue = Some(queue);
        if let Some(counters) = &mut doc.build_counters {
            counters.slots = 2;
        }
        Ok::<_, ()>(if weekly {
            crate::activity::tasks::record_weekly_progress(ctx, doc, &[(30, request.count)])
        } else {
            None
        })
    })?;
    match result {
        Ok(push) => {
            response.result = 0;
            Some(Reply {
                response,
                pushes: push.into_iter().collect(),
            })
        }
        Err(_) => {
            response.build_info.clear();
            Some(response.into())
        }
    }
}

fn retirement_drops(data: &GameData, template_id: u32) -> Vec<inventory::Drop> {
    let Some(stat) = data.ship(template_id) else {
        return Vec::new();
    };
    let mut drops = Vec::new();
    let kind = stat.kind.unwrap_or_default();
    let rarity = stat.rarity.unwrap_or_default();
    if let Some(row) = data.world_config("ship_data_by_type", kind)
        && let Some(count) = row
            .get("distory_resource_gold_ratio")
            .and_then(serde_json::Value::as_u64)
        && count > 0
    {
        drops.push(inventory::Drop {
            kind: inventory::DropKind::Resource,
            id: GOLD_RESOURCE,
            count,
        });
    }
    if let Some(items) = data
        .world_config("ship_data_by_star", rarity)
        .and_then(|row| row.get("destory_item"))
        .and_then(serde_json::Value::as_array)
    {
        for item in items {
            let Some(fields) = item.as_array() else {
                continue;
            };
            let (Some(kind), Some(id), Some(count)) = (
                fields.first().and_then(serde_json::Value::as_u64),
                fields.get(1).and_then(serde_json::Value::as_u64),
                fields.get(2).and_then(serde_json::Value::as_u64),
            ) else {
                continue;
            };
            let kind = match kind {
                1 => inventory::DropKind::Resource,
                2 => inventory::DropKind::Item,
                _ => continue,
            };
            if count != 0 {
                drops.push(inventory::Drop {
                    kind,
                    id: id as u32,
                    count,
                });
            }
        }
    }
    drops
}

pub fn retire(
    ctx: &Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs12004,
) -> Option<proto::Sc12005> {
    retire_with_weekly(ctx, commander, request).map(|reply| reply.response)
}

pub(crate) fn retire_with_weekly(
    ctx: &Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs12004,
) -> Option<Reply<proto::Sc12005>> {
    let mut response = proto::Sc12005 {
        result: 1,
        ship_id_list: Vec::new(),
    };
    let (Some(state), Some(snapshot), Some(_), Some(base)) =
        (ctx.player_state, ctx.snapshot, ctx.gamedata, inventory(ctx))
    else {
        return Some(response.into());
    };
    let ids = request.ship_id_list;
    let unique = ids.iter().copied().collect::<BTreeSet<_>>();
    if ids.is_empty() || unique.len() != ids.len() || ids.contains(&0) {
        return Some(response.into());
    }
    let equipment = proto::Sc14001::decode(snapshot.payload(14001)?).ok()?;
    let result = state.write(Some(commander.0), |doc| {
        retire_ships(ctx, doc, &ids, equipment, Some(&base))?;
        Ok::<_, ()>(crate::activity::tasks::record_weekly_progress(
            ctx,
            doc,
            &[(31, ids.len() as u32)],
        ))
    })?;
    match result {
        Ok(push) => {
            response.result = 0;
            response.ship_id_list = ids;
            Some(Reply {
                response,
                pushes: push.into_iter().collect(),
            })
        }
        Err(_) => Some(response.into()),
    }
}

pub(crate) fn retire_ships(
    ctx: &Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    ids: &[u32],
    equipment_base: proto::Sc14001,
    rewards: Option<&inventory::Inventory>,
) -> Result<(), ()> {
    let snapshot = ctx.snapshot.ok_or(())?;
    let data = ctx.gamedata.ok_or(())?;
    let mut equipment_counts = equipment_base
        .equip_list
        .into_iter()
        .map(|item| (item.id, item.count))
        .collect::<std::collections::BTreeMap<_, _>>();
    let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
    let mut drops = Vec::new();
    let mut returned_equipment = std::collections::BTreeMap::<u32, u32>::new();
    let mut returned_skins = Vec::new();
    let mut has_spweapon = !doc.weapons_pristine && doc.spweapons.is_some();
    for &id in ids {
        let ship = roster.ship(id).ok_or(())?;
        if rewards.is_some() {
            if ship.effective_locked
                || data.is_blueprint(ship.template_id / 10)
                || data.is_meta(ship.template_id)
            {
                return Err(());
            }
            drops.extend(retirement_drops(data, ship.template_id));
        }
        let slots =
            crate::ship::equipment_build_quick::effective_slots(&roster, doc, id).ok_or(())?;
        for item in slots.into_values() {
            if item.id != 0 {
                *returned_equipment.entry(item.id).or_default() += 1;
            }
            if item.skin_id != 0 {
                returned_skins.push(item.skin_id);
            }
        }
        if !has_spweapon {
            has_spweapon = roster
                .ship_bytes(id)
                .and_then(|bytes| crate::wire::WireMessage::parse(&bytes))
                .is_some_and(|ship| ship.length_delimited(23).is_some());
        }
    }
    if let Some(base) = rewards {
        let next = base
            .grant(&doc.inventory.clone().unwrap_or_default(), &drops)
            .map_err(|_| ())?;
        doc.inventory = Some(next);
    }
    let complete = doc.equipment_layout.is_some();
    let equipment = doc.equipment_mut();
    for (&id, &count) in &equipment.counts {
        equipment_counts.insert(id, count);
    }
    for (id, count) in &returned_equipment {
        let next = equipment_counts
            .get(id)
            .copied()
            .unwrap_or_default()
            .checked_add(*count)
            .ok_or(())?;
        equipment.counts.insert(*id, next);
    }
    if !equipment.valid_with(complete) {
        return Err(());
    }
    for skin_id in returned_skins {
        crate::ship::dockyard::adjust_equip_skin(doc, skin_id, 1).ok_or(())?;
    }
    if has_spweapon {
        crate::equipment::spweapon::return_ships_to_bag(ctx, doc, ids).ok_or(())?;
    }
    for id in ids {
        doc.regular_build_exchange_ships.remove(id);
    }
    doc.retired_ships.extend(ids.iter().copied());
    if doc.retired_ships.len() > 65_536 {
        return Err(());
    }
    doc.prune_consumed_ship_rows();
    Ok::<_, ()>(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_queue_validates_client_visible_work() {
        assert!(BuildQueue::default().valid());
        assert!(
            !BuildQueue {
                entries: vec![BuildEntry {
                    pool_id: 0,
                    template_id: 1,
                    duration: 1,
                    finish_time: 1
                }]
            }
            .valid()
        );
    }
}
