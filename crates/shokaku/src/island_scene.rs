use prost::Message;

use crate::proto::{
    Cs21213, Cs21215, Cs21229, Cs21230, PbObject, PbSlot, Sc21201, Sc21210, Sc21214, Sc21231,
};
use crate::router::{Commander, Ctx};

const PRESENCE_TIMEOUT_SECONDS: u32 = 30;

macro_rules! packet {
    ($name:ident, $request:ty, $response:ty, $id:expr, $reply:expr) => {
        pub struct $name;
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $reply;
            type Request = $request;
            type Response = $response;
        }
    };
}
packet!(EnterMap, Cs21213, Sc21214, 21213, 21214);
packet!(Heartbeat, Cs21215, Sc21210, 21215, 0);
packet!(Record, Cs21229, Sc21210, 21229, 0);
packet!(Reconnect, Cs21230, Sc21231, 21230, 21231);

pub fn enter_map(ctx: &Ctx<'_>, commander: Commander, req: Cs21213) -> Option<Sc21214> {
    if req.island_id != commander.0 || req.map_id == 0 {
        return Some(Sc21214 {
            result: 1,
            ..Default::default()
        });
    }
    ctx.player_state?
        .write(Some(commander.0), |doc| {
            let presence = doc.island_presence.get_or_insert_with(Default::default);
            presence.map_id = req.map_id;
            presence.heartbeat = ctx.clock.unix_seconds();
            let object_list = presence
                .object
                .map(|(kind, id, slot_id, status)| PbObject {
                    id,
                    r#type: kind,
                    status,
                    slots: vec![PbSlot {
                        slot_id,
                        owner_id: commander.0,
                    }],
                })
                .into_iter()
                .collect();
            let mut reply = Sc21214 {
                result: 0,
                object_list,
                ..Default::default()
            };
            if let Some(data) = ctx.gamedata {
                let snapshot = match &doc.island {
                    Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
                    None => crate::island_snapshot::initial(commander.0, ctx.gamedata),
                };
                crate::island_wild::map(
                    &snapshot,
                    &doc.island_wild.clone().unwrap_or_default(),
                    &data.island,
                    ctx.clock.unix_seconds(),
                    req.map_id,
                    &mut reply,
                );
            }
            Ok::<_, ()>(reply)
        })?
        .ok()
}

pub fn heartbeat(ctx: &Ctx<'_>, commander: Commander, req: Option<Cs21215>) {
    if !req.is_some_and(|r| r.island_id == commander.0) {
        return;
    }
    if let Some(state) = ctx.player_state {
        let _ = state.write(Some(commander.0), |doc| {
            if let Some(presence) = doc.island_presence.as_mut() {
                presence.heartbeat = ctx.clock.unix_seconds();
            }
            Ok::<_, ()>(())
        });
    }
}

pub fn record(ctx: &Ctx<'_>, commander: Commander, req: Option<Cs21229>) {
    let Some(req) = req.filter(|r| r.island_id == commander.0 && r.player_position.map_id != 0)
    else {
        return;
    };
    if let Some(state) = ctx.player_state {
        let _ = state.write(Some(commander.0), |doc| {
            let saved = doc
                .island
                .get_or_insert_with(|| crate::island_snapshot::IslandState {
                    snapshot: crate::island_snapshot::initial(commander.0, ctx.gamedata)
                        .encode_to_vec(),
                });
            let mut snapshot = Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?;
            snapshot.player_position = req.player_position;
            saved.snapshot = snapshot.encode_to_vec();
            Ok::<_, ()>(())
        });
    }
}

pub fn reconnect(ctx: &Ctx<'_>, commander: Commander, req: Cs21230) -> Option<Sc21231> {
    let active = req.island_id == commander.0
        && ctx.player_state?.read(Some(commander.0), |doc| {
            doc.island_presence.as_ref().is_some_and(|presence| {
                presence.map_id != 0
                    && ctx.clock.unix_seconds().saturating_sub(presence.heartbeat)
                        <= PRESENCE_TIMEOUT_SECONDS
            })
        })?;
    Some(Sc21231 {
        result: u32::from(!active),
    })
}
