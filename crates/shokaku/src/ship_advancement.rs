use crate::inventory::{Cost, DropKind, Inventory};
use crate::packet::Packet;
use crate::proto::{
    Buildinfo, Cs12011, Cs12017, Cs12020, Cs12025, Sc12012, Sc12018, Sc12021, Sc12024, Sc12026,
    Shipinfo, StrengthInfo, TransformInfo,
};
use crate::router::{Commander, Ctx};
use prost::Message;
use serde_json::Value;
use std::collections::BTreeSet;

macro_rules! packet {
    ($name:ident, $request:ty, $response:ty, $id:expr) => {
        pub struct $name;
        impl Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $request;
            type Response = $response;
        }
    };
}

packet!(Remould, Cs12011, Sc12012, 12011);
packet!(Strengthen, Cs12017, Sc12018, 12017);
packet!(ShipNotice, Cs12020, Sc12021, 12020);
packet!(CollectBuild, Cs12025, Sc12026, 12025);

fn raw_number(value: &Value) -> Option<u32> {
    u32::try_from(value.as_u64()?).ok()
}

fn pair_values(value: &Value) -> Option<Vec<&Value>> {
    match value {
        Value::Array(values) => Some(values.iter().collect()),
        Value::Object(values) => (1..=values.len())
            .map(|index| values.get(&index.to_string()))
            .collect(),
        _ => None,
    }
}

fn unique_materials(ship_id: u32, material_ids: &[u32]) -> Option<BTreeSet<u32>> {
    let mut materials = BTreeSet::new();
    for id in material_ids {
        if *id == ship_id || !materials.insert(*id) {
            return None;
        }
    }
    Some(materials)
}

fn ship_bytes(ctx: &Ctx<'_>, commander: Commander, id: u32) -> Option<Vec<u8>> {
    let snapshot = ctx.snapshot?;
    let state = ctx.player_state?;
    state.read(Some(commander.0), |doc| {
        crate::login::roster::Roster::new(snapshot, ctx.grant, doc).ship_bytes(id)
    })?
}

fn spend_transform_cost(
    ctx: &Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    template: &crate::gamedata::TransformTemplate,
    level: u32,
) -> bool {
    let Some(snapshot) = ctx.snapshot else {
        return false;
    };
    let Some(resources) = snapshot.payload(11003) else {
        return false;
    };
    let Some(items) = snapshot.payload(15001) else {
        return false;
    };
    let Some(inventory) = Inventory::from_login(resources, items) else {
        return false;
    };
    let mut costs = Vec::new();
    if let Some(gold) = template.use_gold.filter(|value| *value > 0) {
        costs.push(Cost {
            kind: DropKind::Resource,
            id: 1,
            count: u64::from(gold),
        });
    }
    if let Some(rows) = &template.use_item
        && let Some(level_rows) = pair_values(rows)
        && let Some(row) = level_rows.get(level as usize)
        && let Some(pairs) = pair_values(row)
    {
        for pair in pairs {
            let Some(values) = pair_values(pair) else {
                return false;
            };
            if values.len() < 2 {
                return false;
            }
            let (Some(id), Some(count)) = (raw_number(values[0]), raw_number(values[1])) else {
                return false;
            };
            costs.push(Cost {
                kind: DropKind::Item,
                id,
                count: u64::from(count),
            });
        }
    }
    let ledger = doc.inventory.clone().unwrap_or_default();
    let Ok(updated) = inventory.spend(&ledger, &costs) else {
        return false;
    };
    doc.inventory = Some(updated);
    true
}

pub fn remould(ctx: &Ctx<'_>, commander: Commander, request: Cs12011) -> Option<Sc12012> {
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let result = state.write(Some(commander.0), |doc| {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        let bytes = roster.ship_bytes(request.ship_id).ok_or(())?;
        let mut ship = Shipinfo::decode(bytes.as_slice()).map_err(|_| ())?;
        let template = data.ship_template(ship.template_id).ok_or(())?;
        let transform = data.transform_template(request.remould_id).ok_or(())?;
        let group = data.ship_trans(template.group_type).ok_or(())?;
        if !group
            .transform_list
            .iter()
            .flatten()
            .any(|(_, id)| *id == request.remould_id)
        {
            return Err(());
        }
        let level = ship
            .transform_list
            .iter()
            .find(|row| row.id == request.remould_id)
            .map_or(0, |row| row.level);
        let max = transform.max_level.unwrap_or(transform.effect.len() as u32);
        if level >= max
            || transform
                .level_limit
                .is_some_and(|required| ship.level < required)
            || transform
                .star_limit
                .is_some_and(|required| template.star.unwrap_or(0) < required)
            || request.material_id.len() != transform.use_ship.unwrap_or(0) as usize
            || transform.effect.get(level as usize).is_none()
        {
            return Err(());
        }
        if let Some(conditions) = &transform.condition
            && let Some(conditions) = pair_values(conditions)
        {
            for condition in conditions {
                let Some(required_id) = raw_number(condition) else {
                    return Err(());
                };
                let required_level = data
                    .transform_template(required_id)
                    .and_then(|row| row.max_level)
                    .unwrap_or(1);
                if ship
                    .transform_list
                    .iter()
                    .find(|row| row.id == required_id)
                    .is_none_or(|row| row.level < required_level)
                {
                    return Err(());
                }
            }
        }
        let materials = unique_materials(request.ship_id, &request.material_id).ok_or(())?;
        for id in &request.material_id {
            let bytes = roster.ship_bytes(*id).ok_or(())?;
            let material = Shipinfo::decode(bytes.as_slice()).map_err(|_| ())?;
            if material.is_locked != 0 {
                return Err(());
            }
        }
        if !spend_transform_cost(ctx, doc, transform, level) {
            return Err(());
        }
        if let Some(row) = ship
            .transform_list
            .iter_mut()
            .find(|row| row.id == request.remould_id)
        {
            row.level = level + 1;
        } else {
            ship.transform_list.push(TransformInfo {
                id: request.remould_id,
                level: 1,
            });
        }
        for id in &transform.edit_trans {
            ship.transform_list.retain(|row| row.id != *id);
        }
        if let Some(targets) = &transform.ship_id
            && let Some(entries) = pair_values(targets)
        {
            for pair in entries {
                let Some(values) = pair_values(pair) else {
                    continue;
                };
                if values.len() >= 2
                    && raw_number(values[0]) == Some(ship.template_id)
                    && let Some(target) = raw_number(values[1])
                {
                    ship.template_id = target;
                    break;
                }
            }
        }
        doc.ship_advancement
            .insert(request.ship_id, ship.encode_to_vec());
        doc.ship_advancement_removed.extend(materials);
        Ok::<_, ()>(())
    })?;
    Some(Sc12012 {
        result: u32::from(result.is_err()),
    })
}

pub fn strengthen(ctx: &Ctx<'_>, commander: Commander, request: Cs12017) -> Option<Sc12018> {
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let result = state.write(Some(commander.0), |doc| {
        if request.material_id_list.is_empty() || request.material_id_list.len() > 12 {
            return Err(());
        }
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        let bytes = roster.ship_bytes(request.ship_id).ok_or(())?;
        let bytes = crate::login::snapshot::normalize_snapshot_ship(&bytes).ok_or(())?;
        let mut ship = Shipinfo::decode(bytes.as_slice()).map_err(|_| ())?;
        let template = data.ship_template(ship.template_id).ok_or(())?;
        data.strengthen(template.strengthen_id.ok_or(())?)
            .ok_or(())?;
        let ids = unique_materials(request.ship_id, &request.material_id_list).ok_or(())?;
        let mut total = vec![0u32; 6];
        for id in &request.material_id_list {
            let bytes = roster.ship_bytes(*id).ok_or(())?;
            let bytes = crate::login::snapshot::normalize_snapshot_ship(&bytes).ok_or(())?;
            let material = Shipinfo::decode(bytes.as_slice()).map_err(|_| ())?;
            if material.is_locked != 0 {
                return Err(());
            }
            let material_template = data.ship_template(material.template_id).ok_or(())?;
            let material_strength = data
                .strengthen(material_template.strengthen_id.ok_or(())?)
                .ok_or(())?;
            for (index, value) in material_strength
                .attr_exp
                .iter()
                .take(total.len())
                .enumerate()
            {
                if index == 2 {
                    continue;
                }
                let rate = if material_template.group_type == template.group_type {
                    2
                } else {
                    1
                };
                total[index] = total[index].saturating_add(value.saturating_mul(rate));
            }
        }
        let mut current: std::collections::BTreeMap<u32, u32> = ship
            .strength_list
            .iter()
            .map(|row| (row.id, row.exp))
            .collect();
        for (index, gain) in total.into_iter().enumerate() {
            if gain == 0 {
                continue;
            }
            let id = index as u32 + 1;
            current.insert(
                id,
                current.get(&id).copied().unwrap_or(0).saturating_add(gain),
            );
        }
        ship.strength_list = current
            .into_iter()
            .map(|(id, exp)| StrengthInfo { id, exp })
            .collect();
        doc.ship_advancement
            .insert(request.ship_id, ship.encode_to_vec());
        doc.ship_advancement_removed.extend(ids);
        Ok::<_, ()>(())
    })?;
    Some(Sc12018 {
        result: u32::from(result.is_err()),
    })
}

pub fn ship_notice(ctx: &Ctx<'_>, commander: Commander, request: Cs12020) -> Option<Sc12021> {
    let bytes = ship_bytes(ctx, commander, request.ship_id);
    Some(Sc12021 {
        result: u32::from(bytes.is_none()),
    })
}

pub(crate) const FALLBACK_BUILD_TEMPLATE: u32 = 101171;

fn select_finished(slots: &[Buildinfo], positions: &[u32], now: u32) -> Vec<usize> {
    let positions: BTreeSet<usize> = positions
        .iter()
        .filter_map(|position| position.checked_sub(1))
        .map(|position| position as usize)
        .collect();
    positions
        .into_iter()
        .filter(|&index| {
            slots
                .get(index)
                .is_some_and(|slot| slot.finish_time > 0 && slot.finish_time <= now)
        })
        .collect()
}

pub fn collect_builds(ctx: &Ctx<'_>, commander: Commander, request: Cs12025) -> Option<Sc12026> {
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let initial = Sc12024::decode(snapshot.payload(12024)?)
        .ok()?
        .worklist_list;
    let now = ctx.clock.unix_seconds();
    let result = state.write(Some(commander.0), |doc| {
        let queue = doc.ship_build_queue.clone();
        let slots = match &queue {
            Some(queue) => queue
                .entries
                .iter()
                .map(|entry| Buildinfo {
                    time: entry.duration,
                    finish_time: entry.finish_time,
                    build_id: entry.pool_id,
                })
                .collect(),
            None => match &doc.collected_build_slots {
                Some(saved) => saved
                    .iter()
                    .map(|bytes| Buildinfo::decode(bytes.as_slice()).map_err(|_| ()))
                    .collect::<Result<Vec<_>, _>>()?,
                None => initial.clone(),
            },
        };
        doc.regular_build_exchange_ships.retain(|id, _| {
            !doc.retired_ships.contains(id) && !doc.ship_advancement_removed.contains(id)
        });
        let selected = select_finished(&slots, &request.pos_list, now);
        if selected.is_empty() || doc.regular_build_exchange_ships.len() + selected.len() > 256 {
            return Err(());
        }
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        let mut id = roster
            .owned_ids()
            .iter()
            .chain(&doc.retired_ships)
            .chain(&doc.ship_advancement_removed)
            .copied()
            .max()
            .unwrap_or(0);
        let mut ships = Vec::new();
        for &index in &selected {
            let template_id = queue.as_ref().map_or(FALLBACK_BUILD_TEMPLATE, |queue| {
                match queue.entries[index].template_id {
                    1 => FALLBACK_BUILD_TEMPLATE,
                    id => id,
                }
            });
            let template = data.ship_template(template_id).ok_or(())?;
            id = id.checked_add(1).ok_or(())?.max(template.group_type);
            let mut config = crate::ship_grant::GrantConfig::default();
            config.ships.mode = crate::ship_grant::ShipMode::Groups;
            config.ships.groups = vec![template.group_type];
            config.level = crate::ship_grant::Maximum::Value(1);
            config.intimacy = crate::ship_grant::Maximum::Value(0);
            config.oath = false;
            config.retrofit = crate::ship_grant::Retrofit::None;
            config.strength = crate::ship_grant::Retrofit::None;
            config.id_offset = id - template.group_type;
            config.create_time = now;
            let mut ship = crate::ship_grant::build_one(data, &config, template_id)
                .map_err(|_| ())?
                .ships
                .into_iter()
                .find(|ship| ship.template_id == template_id)
                .ok_or(())?;
            ship.id = id;
            ships.push(ship);
        }
        for ship in &ships {
            doc.regular_build_exchange_ships
                .insert(ship.id, ship.encode_to_vec());
        }
        if let Some(mut queue) = queue {
            queue.entries = queue
                .entries
                .into_iter()
                .enumerate()
                .filter(|(index, _)| !selected.contains(index))
                .map(|(_, entry)| entry)
                .collect();
            doc.ship_build_queue = Some(queue);
        } else {
            doc.collected_build_slots = Some(
                slots
                    .into_iter()
                    .enumerate()
                    .filter(|(index, _)| !selected.contains(index))
                    .map(|(_, slot)| slot.encode_to_vec())
                    .collect(),
            );
        }
        Ok::<_, ()>(ships)
    })?;
    Some(match result {
        Ok(ship_list) => Sc12026 {
            result: 0,
            ship_list,
        },
        Err(_) => Sc12026 {
            result: 1,
            ship_list: vec![],
        },
    })
}

pub fn collect_builds_with_collection(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs12025,
) -> Option<crate::router::Reply<Sc12026>> {
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let mut known = ctx.player_state?.read(Some(commander.0), |doc| {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc).with_ship_index();
        let mut groups: std::collections::BTreeSet<u32> = roster
            .owned_ids()
            .iter()
            .filter_map(|id| roster.ship_bytes(*id))
            .filter_map(|bytes| crate::proto::Shipinfo::decode(bytes.as_slice()).ok())
            .filter_map(|ship| {
                data.ship_template(ship.template_id)
                    .map(|template| template.group_type)
            })
            .collect();
        if let Some(collection) = snapshot
            .payload(17001)
            .and_then(|bytes| crate::proto::Sc17001::decode(bytes).ok())
        {
            groups.extend(collection.ship_info_list.into_iter().map(|entry| entry.id));
        }
        groups
    })?;
    let response = collect_builds(ctx, commander, request)?;
    let mut pushes = Vec::new();
    for ship in &response.ship_list {
        if let Some(template) = data.ship_template(ship.template_id)
            && known.insert(template.group_type)
        {
            pushes.push(crate::proto::Sc17004 {
                ship_info: crate::proto::ShipStatisticsInfo {
                    id: template.group_type,
                    star: template.star.unwrap_or(0),
                    heart_flag: 0,
                    heart_count: 0,
                    marry_flag: ship.propose,
                    intimacy_max: ship.intimacy,
                    lv_max: ship.level,
                },
            });
        }
    }
    let mut reply = crate::router::Reply::from(response);
    for push in pushes {
        reply = reply.with_push(17004, &push);
    }
    Some(reply)
}

#[cfg(test)]
mod tests {
    use super::{select_finished, unique_materials};
    use crate::proto::Buildinfo;

    #[test]
    fn finished_build_positions_are_selected_once() {
        let slots = vec![
            Buildinfo {
                time: 10,
                finish_time: 20,
                build_id: 1,
            },
            Buildinfo {
                time: 10,
                finish_time: 40,
                build_id: 2,
            },
            Buildinfo {
                time: 10,
                finish_time: 25,
                build_id: 1,
            },
        ];
        assert_eq!(select_finished(&slots, &[3, 1, 1, 2], 30), vec![0, 2]);
    }
    use std::collections::BTreeSet;

    #[test]
    fn material_selection_rejects_target_and_duplicates() {
        assert_eq!(
            unique_materials(10, &[11, 12]),
            Some(BTreeSet::from([11, 12]))
        );
        assert_eq!(unique_materials(10, &[10]), None);
        assert_eq!(unique_materials(10, &[11, 11]), None);
    }
}
