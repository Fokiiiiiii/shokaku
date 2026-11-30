use crate::{
    dorm3d::room_and_favor_progress::{FavorMode, apply_favor, owned_ship},
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    proto::{ApartmentRoom, Cs28011, Sc28000, Sc28012},
};
use prost::Message;
use serde_json::Value;

pub struct Collection;
impl Packet for Collection {
    const REQUEST: u16 = 28011;
    const RESPONSE: u16 = 28012;
    type Request = Cs28011;
    type Response = Sc28012;
}

fn number(row: &Value, key: &str) -> Option<u32> {
    u32::try_from(row.get(key)?.as_u64()?).ok()
}

fn unlock_level(unlock: &Value) -> Option<Option<(u32, u32)>> {
    if unlock.as_str() == Some("")
        || unlock.as_array().is_some_and(Vec::is_empty)
        || unlock.as_object().is_some_and(|v| v.is_empty())
    {
        return Some(None);
    }
    let get = |i: usize| {
        unlock
            .as_array()
            .and_then(|v| v.get(i))
            .or_else(|| unlock.as_object().and_then(|v| v.get(&(i + 1).to_string())))?
            .as_u64()
            .and_then(|v| u32::try_from(v).ok())
    };
    if get(0)? != 1 {
        return None;
    }
    Some(Some((get(1)?, get(2)?)))
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, req: Cs28011) -> Option<Reply<Sc28012>> {
    let result = ctx.player_state.and_then(|store| {
        store.write(Some(commander.0), |doc| {
            let row = ctx
                .gamedata
                .and_then(|g| g.dorm3d("collection_template", req.collection_id))
                .ok_or(())?;
            if number(row, "room_id") != Some(req.room_id) {
                return Err(());
            }
            let mut state = doc.dorm3d.clone().unwrap_or_default();
            let baseline = ctx
                .snapshot
                .and_then(|s| s.frame(28000))
                .and_then(|f| Sc28000::decode(f.payload.as_slice()).ok());
            let mut room = state
                .rooms
                .get(&req.room_id)
                .and_then(|v| ApartmentRoom::decode(v.as_slice()).ok())
                .or_else(|| {
                    baseline
                        .as_ref()?
                        .rooms
                        .iter()
                        .find(|r| r.id == req.room_id)
                        .cloned()
                })
                .ok_or(())?;
            if room.collections.contains(&req.collection_id) {
                return Err(());
            }
            if let Some((group, level)) = unlock_level(row.get("unlock").ok_or(())?).ok_or(())?
                && owned_ship(ctx, &state, group).is_none_or(|ship| ship.favor_lv < level)
            {
                return Err(());
            }
            let award = number(row, "award").ok_or(())?;
            if req.ship_group != 0 && owned_ship(ctx, &state, req.ship_group).is_none() {
                return Err(());
            }
            if award != 0 {
                let mut ship = owned_ship(ctx, &state, req.ship_group).ok_or(())?;
                apply_favor(
                    ctx,
                    &mut state,
                    &mut ship,
                    award,
                    1,
                    ctx.clock.unix_seconds(),
                    FavorMode::Trigger,
                )?;
                state.ships.insert(req.ship_group, ship.encode_to_vec());
            }
            room.collections.push(req.collection_id);
            state.rooms.insert(req.room_id, room.encode_to_vec());
            let mut unlocked = Vec::new();
            if let Some(rooms) = ctx
                .gamedata
                .and_then(|data| data.dorm3d_rows("dorm_template"))
            {
                for (&group, template) in rooms {
                    if number(template, "bind_room") == Some(req.room_id) {
                        unlocked.extend(super::events::unlock(ctx, &mut state, group, None));
                    }
                }
            }
            if !crate::dorm3d::overview::valid_state(&state) {
                return Err(());
            }
            doc.dorm3d = Some(state);
            Ok::<_, ()>(unlocked)
        })
    });
    let (result, unlocked) = match result {
        Some(Ok(unlocked)) => (0, unlocked),
        _ => (1, vec![]),
    };
    Some(super::events::with_unlocks(Sc28012 { result }, unlocked))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn collection_unlock_accepts_empty_and_level_requirements() {
        assert_eq!(unlock_level(&serde_json::json!([])), Some(None));
        assert_eq!(
            unlock_level(&serde_json::json!([1, 20220, 3])),
            Some(Some((20220, 3)))
        );
        assert_eq!(unlock_level(&serde_json::json!([1, 20220])), None);
        assert_eq!(unlock_level(&serde_json::json!([9, 20220, 3])), None);
    }
}
