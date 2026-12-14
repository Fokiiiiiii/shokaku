use super::{PlayerDocument, invalid};
use prost::Message;
use std::{collections::BTreeSet, io};

pub(super) fn validate_equipment_inventory(document: &PlayerDocument) -> io::Result<()> {
    if document.equipment_skin_deltas.len() > 10_000
        || document
            .equipment_skin_deltas
            .iter()
            .any(|(id, delta)| *id == 0 || delta.unsigned_abs() > 1_000_000)
    {
        return Err(invalid());
    }
    if document.equipment_inventory_deltas.len() > 10_000
        || document
            .equipment_inventory_deltas
            .iter()
            .any(|(id, delta)| *id == 0 || delta.unsigned_abs() > 1_000_000)
    {
        return Err(invalid());
    }
    Ok(())
}

pub(super) fn validate_ship_shadows(document: &PlayerDocument) -> io::Result<()> {
    if document.phantom_victories.len() > 65536
        || document
            .phantom_victories
            .iter()
            .any(|(&id, &count)| id == 0 || count > crate::ship::phantom::VICTORY_TARGET)
    {
        return Err(invalid());
    }
    if document.ship_shadows.len() > 65536
        || document.ship_shadows.iter().any(|(&id, shadows)| {
            id == 0 || shadows.len() > 6 || shadows.iter().any(|shadow| !(1..=6).contains(shadow))
        })
    {
        return Err(invalid());
    }
    if document.ship_shadow_skins.len() > 65536
        || document.ship_shadow_skins.iter().any(|(&id, skins)| {
            id == 0 || skins.len() > 6 || skins.keys().any(|shadow| !(1..=6).contains(shadow))
        })
    {
        return Err(invalid());
    }
    Ok(())
}

pub(super) fn validate_collected_build_slots(document: &PlayerDocument) -> io::Result<()> {
    if document
        .collected_build_slots
        .as_ref()
        .is_some_and(|slots| {
            (document.build_counters.is_none() && slots.len() > 100)
                || slots.iter().any(|bytes| {
                    bytes.len() > 256 || crate::proto::Buildinfo::decode(bytes.as_slice()).is_err()
                })
        })
    {
        return Err(invalid());
    }
    Ok(())
}

pub(super) fn validate_ship_builds_and_oaths(document: &PlayerDocument) -> io::Result<()> {
    if document.regular_build_exchange_ships.len() > 256
        || document
            .regular_build_exchange_ships
            .iter()
            .any(|(&id, bytes)| {
                id == 0
                    || bytes.is_empty()
                    || bytes.len() > 16_384
                    || !crate::proto::Shipinfo::decode(bytes.as_slice())
                        .is_ok_and(|ship| ship.id == id)
            })
    {
        return Err(invalid());
    }
    if document.support_shop.as_ref().is_some_and(|state| {
        state.ships.len() > 256
            || state.medal_purchases.len() > 256
            || state.requisition_count > 999
            || state.ships.iter().any(|(&id, bytes)| {
                id == 0
                    || bytes.is_empty()
                    || bytes.len() > 16_384
                    || !crate::proto::Shipinfo::decode(bytes.as_slice())
                        .is_ok_and(|ship| ship.id == id)
            })
    }) {
        return Err(invalid());
    }
    if document.retired_ships.len() > 65536
        || document.retired_ships.contains(&0)
        || document
            .ship_build_queue
            .as_ref()
            .is_some_and(|queue| !queue.valid())
        || document
            .ship_equipment_build
            .as_ref()
            .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document.oath_groups.len() > 65536
        || document.oath_groups.contains(&0)
        || document.ship_oaths.len() > 65536
        || document
            .ship_oaths
            .iter()
            .any(|(&id, &time)| id == 0 || time == 0)
    {
        return Err(invalid());
    }
    Ok(())
}

pub(super) fn validate_ship_equipment_and_development(document: &PlayerDocument) -> io::Result<()> {
    if !crate::ship::equipment_upgrade::valid(&document.ship_equipment_upgrades) {
        return Err(invalid());
    }
    if !crate::ship::build_queue::valid_state(
        &document.ship_equipment,
        &document.retired_ships,
        &document.ship_builds,
    ) {
        return Err(invalid());
    }
    if !crate::ship::development::valid_state(&document.ship_development)
        || document.ship_max_level_updates.len() > 65_536
        || document
            .ship_max_level_updates
            .iter()
            .any(|(&ship_id, &level)| ship_id == 0 || !(100..=125).contains(&level))
        || document.ship_build_updates.len() > 20
        || document
            .ship_build_updates
            .iter()
            .any(|(position, _)| *position == 0)
    {
        return Err(invalid());
    }
    if document
        .equipment
        .as_ref()
        .is_some_and(|s| !s.valid_with(document.equipment_layout.is_some()))
    {
        return Err(invalid());
    }
    if document.spweapons.as_ref().is_some_and(|s| !s.valid()) {
        return Err(invalid());
    }
    Ok(())
}

pub(super) fn validate_meta_ships_and_academy(document: &PlayerDocument) -> io::Result<()> {
    if document.meta_ship_repairs.len() > 300
        || document.meta_ship_repairs.iter().any(|(ship_id, repairs)| {
            *ship_id == 0
                || repairs.len() > 100
                || repairs.contains(&0)
                || repairs.iter().collect::<BTreeSet<_>>().len() != repairs.len()
        })
    {
        return Err(invalid());
    }
    if document.meta_ship_updates.len() > 300
        || document
            .meta_ship_updates
            .iter()
            .any(|(ship_id, bytes)| *ship_id == 0 || bytes.is_empty() || bytes.len() > 16_384)
        || document.meta_tactics.len() > 300
        || document
            .meta_tactics
            .iter()
            .any(|(ship_id, tactics)| *ship_id == 0 || !tactics.valid())
    {
        return Err(invalid());
    }
    if document.skill_academy.as_ref().is_some_and(|state| {
        state.lessons.len() > 4
            || state.lessons.iter().any(|(&room, lesson)| {
                !(1..=4).contains(&room)
                    || lesson.ship_id == 0
                    || lesson.skill_id == 0
                    || lesson.item_id == 0
                    || lesson.finish_time <= lesson.start_time
            })
    }) {
        return Err(invalid());
    }
    if document
        .academy
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    Ok(())
}
