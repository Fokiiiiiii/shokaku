use crate::{
    network::router::Ctx,
    player::{document::PlayerDocument, gamedata::GameData},
};

const RECOVER_SECONDS: u32 = 360;
const MAX_ENERGY: u32 = 150;
const NORMAL_MAX_ENERGY: u32 = 120;
const NORMAL_BAND: u32 = 3;
const TOP_BAND: u32 = 4;
const RECOVER_POINTS: u32 = 2;
const OATH_RECOVER_POINTS: u32 = 3;
const FIRST_FLOOR_POINTS: u32 = 2;
const SECOND_FLOOR_POINTS: u32 = 3;
const TICKS_TO_FULL: u32 = MAX_ENERGY;

/// Energy that every ship loses when a battle of this kind starts.
pub(crate) fn battle_cost(data: &GameData, system: u32) -> u32 {
    let costs = data
        .world_config("battle_cost_template", system)
        .and_then(|row| row["enter_energy_cost"].as_u64())
        .is_some_and(|cost| cost > 0);
    if costs {
        data.gameset_number("battle_consume_energy").unwrap_or(2)
    } else {
        0
    }
}

pub(crate) fn consume(ctx: &Ctx<'_>, doc: &mut PlayerDocument, ids: &[u32], cost: u32) {
    if cost == 0 {
        return;
    }
    recover(ctx, doc);
    for id in ids {
        if let Some(row) = doc.ship_rows.get_mut(id) {
            row.update_energy(|energy, _| energy.saturating_sub(cost));
        }
    }
}

/// Gives back the energy for the time since the last call, by the same rules
/// as the client's own timer.
pub(crate) fn recover(ctx: &Ctx<'_>, doc: &mut PlayerDocument) {
    let now = ctx.clock.unix_seconds();
    let Some(last) = doc.ship_energy_at.filter(|last| *last <= now) else {
        for row in doc.ship_rows.values_mut() {
            row.drop_combat_energy();
        }
        doc.ship_energy_at = Some(now);
        return;
    };
    let ticks = (now - last) / RECOVER_SECONDS;
    if ticks == 0 {
        return;
    }
    doc.ship_energy_at = Some(last + ticks * RECOVER_SECONDS);
    let bound = |band, default| {
        ctx.gamedata
            .and_then(|data| data.world_config("energy_template", band))
            .and_then(|row| u32::try_from(row["upper_bound"].as_u64()?).ok())
            .unwrap_or(default)
    };
    let normal = bound(NORMAL_BAND, NORMAL_MAX_ENERGY).saturating_sub(1);
    let top = bound(TOP_BAND, MAX_ENERGY);
    let dorm = crate::backyard::dorm_snapshot::read_dorm(ctx, doc)
        .map(|dorm| {
            dorm.ship_list
                .into_iter()
                .map(|ship| (ship.id, ship.floor))
                .collect::<std::collections::BTreeMap<_, _>>()
        })
        .unwrap_or_default();
    for (id, row) in &mut doc.ship_rows {
        let (extra, limit) = match dorm.get(id) {
            Some(1) => (FIRST_FLOOR_POINTS, top),
            Some(2) => (SECOND_FLOOR_POINTS, top),
            Some(_) => (0, top),
            None => (0, normal),
        };
        row.update_energy(|mut energy, oath| {
            let points = if oath {
                OATH_RECOVER_POINTS
            } else {
                RECOVER_POINTS
            };
            for _ in 0..ticks.min(TICKS_TO_FULL) {
                if energy >= limit {
                    break;
                }
                energy = (energy + points.min(limit - energy) + extra).min(top);
            }
            energy
        });
    }
}

pub fn recover_for_login(ctx: &Ctx<'_>, id: u32) -> Option<()> {
    ctx.player_state?
        .write(Some(id), |doc| {
            recover(ctx, doc);
            Ok::<_, ()>(())
        })?
        .ok()
}
