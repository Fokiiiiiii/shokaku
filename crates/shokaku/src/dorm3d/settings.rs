use crate::{
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::document::Dorm3dState,
    proto::*,
};
use prost::Message;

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
packet!(ChangeSkin, Cs28013, Sc28014, 28013);
packet!(SetCare, Cs28032, Sc28033, 28032);
packet!(SetTopic, Cs28034, Sc28035, 28034);
packet!(RecordVisit, Cs28036, Sc28037, 28036);

fn snapshot(ctx: &Ctx<'_>) -> Option<Sc28000> {
    Sc28000::decode(ctx.snapshot?.frame(28000)?.payload.as_slice()).ok()
}

fn ship(ctx: &Ctx<'_>, state: &Dorm3dState, id: u32) -> Option<ApartmentShip> {
    state
        .ships
        .get(&id)
        .and_then(|v| ApartmentShip::decode(v.as_slice()).ok())
        .or_else(|| {
            snapshot(ctx)?
                .ships
                .into_iter()
                .find(|v| v.ship_group == id)
        })
}

pub(crate) fn ins(ctx: &Ctx<'_>, state: &Dorm3dState, id: u32) -> Option<ApartmentIns> {
    state
        .ins
        .get(&id)
        .and_then(|v| ApartmentIns::decode(v.as_slice()).ok())
        .or_else(|| snapshot(ctx)?.ins.into_iter().find(|v| v.ship_group == id))
}

fn update_ship(
    ctx: &Ctx<'_>,
    commander: Commander,
    id: u32,
    f: impl FnOnce(&Dorm3dState, &mut ApartmentShip) -> Result<(), ()>,
) -> Option<u32> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.dorm3d.clone().unwrap_or_default();
        let mut item = ship(ctx, &state, id).ok_or(())?;
        f(&state, &mut item)?;
        state.ships.insert(id, item.encode_to_vec());
        doc.dorm3d = Some(state);
        Ok::<_, ()>(())
    })?;
    Some(u32::from(result.is_err()))
}

fn invited_skin(ctx: &Ctx<'_>, state: &Dorm3dState, group: u32, skin: u32) -> bool {
    let Some(resource) = ctx.gamedata.and_then(|data| data.dorm3d("resource", skin)) else {
        return false;
    };
    let Some(unlock) = resource.get("unlock").and_then(serde_json::Value::as_array) else {
        return false;
    };
    let Some(room_id) = invite_unlock_room(unlock, group) else {
        return false;
    };
    let room = state
        .rooms
        .get(&room_id)
        .and_then(|bytes| ApartmentRoom::decode(bytes.as_slice()).ok())
        .or_else(|| {
            snapshot(ctx)?
                .rooms
                .into_iter()
                .find(|room| room.id == room_id)
        });
    room.is_some_and(|room| room.ships.contains(&group))
}

fn invite_unlock_room(unlock: &[serde_json::Value], group: u32) -> Option<u32> {
    if unlock.first()?.as_u64()? != 5 || unlock.get(2)?.as_u64()? != u64::from(group) {
        return None;
    }
    u32::try_from(unlock.get(1)?.as_u64()?).ok()
}

fn update_ins(
    ctx: &Ctx<'_>,
    commander: Commander,
    id: u32,
    f: impl FnOnce(&mut ApartmentIns) -> Result<(), ()>,
) -> Option<u32> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.dorm3d.clone().unwrap_or_default();
        let mut item = ins(ctx, &state, id).ok_or(())?;
        f(&mut item)?;
        state.ins.insert(id, item.encode_to_vec());
        doc.dorm3d = Some(state);
        Ok::<_, ()>(())
    })?;
    Some(u32::from(result.is_err()))
}

pub fn change_skin(ctx: &Ctx<'_>, commander: Commander, req: Cs28013) -> Option<Sc28014> {
    let base = ctx
        .gamedata
        .and_then(|g| g.dorm3d("dorm_template", req.ship_group))
        .and_then(|r| r.get("skin_model"))
        .and_then(|v| v.as_u64());
    Some(Sc28014 {
        result: update_ship(ctx, commander, req.ship_group, |state, ship| {
            if !ship.skins.contains(&req.skin)
                && base != Some(u64::from(req.skin))
                && !invited_skin(ctx, state, req.ship_group, req.skin)
            {
                return Err(());
            }
            ship.cur_skin = req.skin;
            Ok(())
        })?,
    })
}

pub fn set_care(ctx: &Ctx<'_>, commander: Commander, req: Cs28032) -> Option<Sc28033> {
    Some(Sc28033 {
        result: update_ins(ctx, commander, req.ship_id, |ins| {
            if req.value > 1 {
                return Err(());
            }
            ins.care_flag = req.value;
            Ok(())
        })?,
    })
}

pub fn set_topic(ctx: &Ctx<'_>, commander: Commander, req: Cs28034) -> Option<Sc28035> {
    Some(Sc28035 {
        result: update_ins(ctx, commander, req.ship_id, |ins| {
            if !ins.comm_list.iter().any(|v| v.id == req.comm_id) {
                return Err(());
            }
            ins.cur_comm_id = req.comm_id;
            Ok(())
        })?,
    })
}

pub fn record_visit(ctx: &Ctx<'_>, commander: Commander, req: Cs28036) -> Option<Reply<Sc28037>> {
    let result = ctx.player_state.and_then(|store| {
        store.write(Some(commander.0), |doc| {
            let mut state = doc.dorm3d.clone().unwrap_or_default();
            let mut ship = ship(ctx, &state, req.ship_id).ok_or(())?;
            let now = ctx.clock.unix_seconds();
            let region = super::weekly::region(ctx);
            let today = super::weekly::day(now, region);
            let first_visit = ship.visit_time == 0;
            let previous = if first_visit {
                today
            } else {
                super::weekly::day(ship.visit_time, region)
            };
            if first_visit || previous != today {
                let days = state
                    .visit_days
                    .entry(req.ship_id)
                    .or_insert(u32::from(!first_visit));
                *days = days.saturating_add(1);
            }
            ship.visit_time = now;
            state.ships.insert(req.ship_id, ship.encode_to_vec());
            let unlocked = super::events::unlock(ctx, &mut state, req.ship_id, None);
            doc.dorm3d = Some(state);
            Ok::<_, ()>(unlocked)
        })
    });
    let (result, unlocked) = match result {
        Some(Ok(unlocked)) => (0, unlocked),
        _ => (1, vec![]),
    };
    Some(super::events::with_unlocks(Sc28037 { result }, unlocked))
}

#[cfg(test)]
mod tests {
    use super::invite_unlock_room;

    #[test]
    fn invitation_skin_unlock_requires_the_configured_room_and_character() {
        let unlock = vec![
            serde_json::json!(5),
            serde_json::json!(4),
            serde_json::json!(20220),
        ];
        assert_eq!(invite_unlock_room(&unlock, 20220), Some(4));
        assert_eq!(invite_unlock_room(&unlock, 20707), None);
        assert_eq!(invite_unlock_room(&unlock[..2], 20220), None);
    }
}
