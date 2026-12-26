use crate::{
    network::router::{Commander, Ctx},
    player::store::StoreError,
    proto::{Cs12047, Cs12299, Dropinfo, Sc12024, Sc12048},
};
use prost::Message;

const EXCHANGE_COST: u32 = 400;
const EXCHANGE_SHIPS: &[u32] = &[
    105_171, 307_081, 301_291, 405_031, 718_011, 205_131, 305_101, 107_101, 207_071, 405_051,
    303_191,
];
const INVALID: u32 = 1;

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs12047) -> Option<Sc12048> {
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    if !EXCHANGE_SHIPS.contains(&request.ship_tid) || data.ship_template(request.ship_tid).is_none()
    {
        return Some(response(INVALID, None));
    }
    let snapshot_count = || {
        snapshot
            .frames()
            .find(|frame| frame.packet_id == 12024)
            .and_then(|frame| Sc12024::decode(frame.payload.as_slice()).ok())
            .map_or(0, |build| build.exchange_count)
    };
    let (count, saved_max) = state.read(Some(commander.0), |doc| {
        (
            doc.regular_build_exchange_count
                .unwrap_or_else(snapshot_count),
            doc.built_ships()
                .map(|(id, _)| id)
                .chain(doc.ship_rows.keys())
                .chain(&doc.retired_ships)
                .chain(&doc.ship_advancement_removed)
                .chain(doc.gm.iter().flat_map(|gm| gm.ships.keys()))
                .copied()
                .max()
                .unwrap_or(0),
        )
    })?;
    if count < EXCHANGE_COST {
        return Some(response(INVALID, None));
    }
    let existing_max = snapshot.owned_ship_ids().iter().copied().max().unwrap_or(0);
    let grant_max = ctx.grant.map_or(0, |grant| {
        grant.ships.iter().map(|ship| ship.id).max().unwrap_or(0)
    });
    let Some(id) = existing_max.max(grant_max).max(saved_max).checked_add(1) else {
        return Some(response(INVALID, None));
    };
    let template = data.ship_template(request.ship_tid)?;
    let Some(offset) = id.checked_sub(template.group_type) else {
        return Some(response(INVALID, None));
    };
    let mut config = crate::ship::grant::GrantConfig::default();
    config.ships.mode = crate::ship::grant::ShipMode::Groups;
    config.ships.groups = vec![template.group_type];
    config.level = crate::ship::grant::Maximum::Value(1);
    config.intimacy = crate::ship::grant::Maximum::Value(crate::ship::grant::NEW_SHIP_INTIMACY);
    config.oath = false;
    config.retrofit = crate::ship::grant::Retrofit::None;
    config.strength = crate::ship::grant::Retrofit::None;
    config.id_offset = offset;
    config.create_time = ctx.clock.unix_seconds();
    let Some(mut ship) = crate::ship::grant::build_one(data, &config, request.ship_tid)
        .ok()
        .and_then(|plan| {
            plan.ships
                .into_iter()
                .find(|ship| ship.template_id == request.ship_tid)
        })
    else {
        return Some(response(INVALID, None));
    };
    ship.id = id;
    let bytes = ship.encode_to_vec();
    if bytes.len() > 16_384 {
        return Some(response(INVALID, None));
    }
    let saved = state.write(Some(commander.0), |doc| {
        doc.regular_build_exchange_ships.retain(|id, _| {
            !doc.retired_ships.contains(id) && !doc.ship_advancement_removed.contains(id)
        });
        let current = doc
            .regular_build_exchange_count
            .unwrap_or_else(snapshot_count);
        if current < EXCHANGE_COST || doc.built_ships().count() >= 256 {
            return Err(());
        }
        doc.regular_build_exchange_count = Some(current - EXCHANGE_COST);
        doc.insert_built_ship(id, bytes);
        Ok(())
    })?;
    match saved {
        Ok(()) => Some(response(
            0,
            Some(Dropinfo {
                r#type: 4,
                id: request.ship_tid,
                number: 1,
            }),
        )),
        Err(StoreError::Rejected(())) | Err(StoreError::Persist(_)) => {
            Some(response(INVALID, None))
        }
    }
}

pub fn client_report(_ctx: &Ctx<'_>, _commander: Commander, _request: Option<Cs12299>) {}

fn response(result: u32, drop: Option<Dropinfo>) -> Sc12048 {
    Sc12048 {
        result,
        drop_list: drop.into_iter().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exchange_response_contains_ship_drop_only_on_success() {
        let success = response(
            0,
            Some(Dropinfo {
                r#type: 4,
                id: 105_171,
                number: 1,
            }),
        );
        assert_eq!(success.result, 0);
        assert_eq!(success.drop_list.len(), 1);
        assert_eq!(success.drop_list[0].r#type, 4);
        assert_eq!(success.drop_list[0].id, 105_171);
        assert_eq!(success.drop_list[0].number, 1);

        let failure = response(INVALID, None);
        assert_eq!(failure.result, INVALID);
        assert!(failure.drop_list.is_empty());
    }

    #[test]
    fn exchange_catalog_matches_the_regular_pool_choices() {
        assert_eq!(EXCHANGE_COST, 400);
        assert_eq!(EXCHANGE_SHIPS.len(), 11);
        assert!(EXCHANGE_SHIPS.contains(&105_171));
        assert!(!EXCHANGE_SHIPS.contains(&41_249));
    }
}
