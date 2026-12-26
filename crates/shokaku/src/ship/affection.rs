//! Affection that ships gain in battle.
use crate::{
    network::router::Ctx,
    player::document::PlayerDocument,
    proto::{Cs40003, ShipExp},
};

/// The client takes this much off the value in a battle result.
const RESULT_BASE: u32 = 10_000;
/// A battle gives 0.0625 on the ship's page and the MVP twice as much. The
/// saved value is a hundred times the one shown, so these are quarters of it.
const BATTLE_QUARTERS: u32 = 25;
const MVP_QUARTERS: u32 = 50;
const WINNING_SCORE: u32 = 2;
const CHEERFUL_BAND: u32 = 3;
const CHEERFUL_ENERGY: u32 = 31;
const FALLBACK_MAX_INTIMACY: u32 = 20_000;

/// Result rows for the ships of a battle that gives them no experience.
pub(crate) fn result_rows(doc: &PlayerDocument, request: &Cs40003) -> Vec<ShipExp> {
    let mut seen = std::collections::BTreeSet::new();
    request
        .statistics
        .iter()
        .map(|stat| stat.ship_id)
        .filter(|id| doc.ship_rows.contains_key(id) && seen.insert(*id))
        .map(|ship_id| ShipExp {
            ship_id,
            exp: 0,
            intimacy: RESULT_BASE,
            energy: 0,
        })
        .collect()
}

pub(crate) fn mvp(request: &Cs40003) -> u32 {
    request
        .statistics
        .iter()
        .max_by_key(|stat| stat.damage_cause)
        .map_or(0, |stat| stat.ship_id)
}

/// Raises the affection of the ships of a won battle and puts what each one
/// gained into its result row. `cost` is the energy that the battle took:
/// battles that take none leave affection alone, as do ships that set out in
/// low spirits.
pub(crate) fn award(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    cost: u32,
    score: u32,
    mvp: u32,
    results: &mut [ShipExp],
) {
    if cost == 0 || score < WINNING_SCORE {
        return;
    }
    doc.store_intimacy();
    let cheerful = ctx
        .gamedata
        .and_then(|data| data.world_config("energy_template", CHEERFUL_BAND))
        .and_then(|row| u32::try_from(row["lower_bound"].as_u64()?).ok())
        .unwrap_or(CHEERFUL_ENERGY);
    let max = ctx
        .gamedata
        .and_then(crate::player::gamedata::GameData::max_intimacy)
        .unwrap_or(FALLBACK_MAX_INTIMACY);
    for result in results {
        let quarters = if result.ship_id == mvp {
            MVP_QUARTERS
        } else {
            BATTLE_QUARTERS
        };
        let gained = doc
            .ship_rows
            .get_mut(&result.ship_id)
            .filter(|row| row.energy().is_some_and(|left| left + cost >= cheerful))
            .and_then(|row| row.add_intimacy(quarters, max))
            .unwrap_or_default();
        result.intimacy = RESULT_BASE + gained;
        if let Some(academy) = &mut doc.academy
            && let Some(pending) = academy.world_intimacy.get_mut(&result.ship_id)
        {
            *pending += gained;
        }
    }
}
