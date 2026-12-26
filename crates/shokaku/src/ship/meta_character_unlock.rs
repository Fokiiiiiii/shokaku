use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs70005, Sc70006, Shipinfo},
};
use prost::Message;

const INVALID: u32 = 1;
const MAX_UNLOCKED_META_SHIPS: usize = 300;

pub struct UnlockShipLegacy;
impl Packet for UnlockShipLegacy {
    const REQUEST: u16 = 4469;
    const RESPONSE: u16 = 4470;
    type Request = Cs70005;
    type Response = Sc70006;
}

fn response(result: u32, ship: Option<Shipinfo>) -> Sc70006 {
    Sc70006 { result, ship }
}

fn find_ship(ctx: &Ctx<'_>, commander: Commander, template_id: u32) -> Option<Shipinfo> {
    let snapshot = ctx.snapshot?;
    ctx.player_state?.read(Some(commander.0), |doc| {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        roster
            .owned_ids()
            .iter()
            .filter_map(|id| roster.ship_bytes(*id))
            .filter_map(|bytes| {
                let normalized = crate::login::snapshot::normalize_snapshot_ship(&bytes)?;
                Shipinfo::decode(normalized.as_slice()).ok()
            })
            .find(|s| s.template_id == template_id)
    })?
}

pub fn unlock(ctx: &Ctx<'_>, commander: Commander, req: Cs70005) -> Option<Sc70006> {
    let Some(data) = ctx.gamedata else {
        return Some(response(INVALID, None));
    };
    let Some(template_id) = data.meta_unlock_ship(req.id) else {
        return Some(response(INVALID, None));
    };
    let Some(template) = data.ship_template(template_id) else {
        return Some(response(INVALID, None));
    };
    if !data.is_meta(template_id) {
        return Some(response(INVALID, None));
    }
    if let Some(ship) = find_ship(ctx, commander, template_id) {
        return Some(response(0, Some(ship)));
    }
    let (Some(snapshot), Some(state)) = (ctx.snapshot, ctx.player_state) else {
        return Some(response(INVALID, None));
    };
    let existing_max = snapshot.owned_ship_ids().iter().copied().max().unwrap_or(0);
    let saved_max = state.read(Some(commander.0), |doc| {
        doc.ship_rows
            .keys()
            .chain(doc.meta_ship_updates.keys())
            .chain(&doc.retired_ships)
            .chain(&doc.ship_advancement_removed)
            .copied()
            .max()
            .unwrap_or(0)
    })?;
    let grant_max = ctx.grant.map_or(0, |grant| {
        grant.ships.iter().map(|ship| ship.id).max().unwrap_or(0)
    });
    let Some(id) = existing_max.max(saved_max).max(grant_max).checked_add(1) else {
        return Some(response(INVALID, None));
    };
    let group = template.group_type;
    let mut config = crate::ship::grant::GrantConfig::default();
    config.ships.mode = crate::ship::grant::ShipMode::Groups;
    config.ships.groups = vec![group];
    config.level = crate::ship::grant::Maximum::Value(1);
    config.intimacy = crate::ship::grant::Maximum::Value(crate::ship::grant::NEW_SHIP_INTIMACY);
    config.oath = false;
    config.retrofit = crate::ship::grant::Retrofit::None;
    config.strength = crate::ship::grant::Retrofit::None;
    let Some(id_offset) = id.checked_sub(group) else {
        return Some(response(INVALID, None));
    };
    config.id_offset = id_offset;
    config.create_time = ctx.clock.unix_seconds();
    let Some(mut ship) = crate::ship::grant::build(data, &config)
        .ok()
        .and_then(|plan| {
            plan.ships
                .into_iter()
                .find(|ship| ship.template_id == template_id)
        })
    else {
        return Some(response(INVALID, None));
    };
    for skill in &mut ship.skill_id_list {
        skill.skill_lv = 1;
        skill.skill_exp = 0;
    }
    let saved = state.write(Some(commander.0), |doc| {
        if doc.meta_ships().count() >= MAX_UNLOCKED_META_SHIPS {
            return Err(());
        }
        doc.write_meta_ship(ship.id, ship.encode_to_vec())
            .ok_or(())?;
        Ok::<_, ()>(())
    });
    if !saved.is_some_and(|result| result.is_ok()) {
        return Some(response(INVALID, None));
    }
    Some(response(0, Some(ship)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_matches_lua_legacy_meta_unlock_contract() {
        assert_eq!(
            (UnlockShipLegacy::REQUEST, UnlockShipLegacy::RESPONSE),
            (4469, 4470)
        );
        let result = Sc70006 {
            result: 0,
            ship: Some(Shipinfo::default()),
        };
        assert_eq!(
            Sc70006::decode(result.encode_to_vec().as_slice())
                .unwrap()
                .result,
            0
        );
    }
}
