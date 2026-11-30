use prost::Message;

use crate::network::router::{Commander, Ctx};
use crate::proto::{
    Cs21213, Cs21215, Cs21229, Cs21230, PbObject, PbSlot, Sc21201, Sc21210, Sc21214, Sc21231,
};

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
    let state = ctx.player_state?;
    if req.map_id == 0
        || !state.read(Some(commander.0), |doc| {
            super::presence::matches_island(doc, req.island_id)
        })?
    {
        return Some(Sc21214 {
            result: 1,
            ..Default::default()
        });
    }
    let now = ctx.clock.unix_seconds();
    ctx.player_state?
        .write_island_presence(commander.0, Some(now), |doc| {
            if !super::presence::matches_island(doc, req.island_id) {
                return Err(());
            }
            let other = req.island_id != doc.commander_id;
            let presence = doc.island_presence.get_or_insert_with(Default::default);
            presence.map_id = req.map_id;
            let object_list = presence
                .object
                .filter(|_| !other)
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
                let snapshot = if other {
                    doc.local_peers
                        .get(&req.island_id)
                        .and_then(|peer| peer.island())
                        .ok_or(())?
                } else {
                    match &doc.island {
                        Some(saved) => {
                            Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?
                        }
                        None => crate::island::snapshot::initial(commander.0, ctx.gamedata),
                    }
                };
                let wild = if other {
                    Default::default()
                } else {
                    doc.island_wild.clone().unwrap_or_default()
                };
                crate::island::wild::map(
                    &snapshot,
                    &wild,
                    &data.island,
                    now,
                    &doc.region,
                    req.map_id,
                    &mut reply,
                );
            }
            Ok::<_, ()>(reply)
        })?
        .ok()
}

pub fn heartbeat(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: Cs21215,
) -> Option<crate::network::router::Reply<Sc21210>> {
    let state = ctx.player_state?;
    if !state.read(Some(commander.0), |doc| {
        super::presence::matches_island(doc, req.island_id)
    })? {
        return None;
    }
    state.refresh_island_heartbeat(commander.0, ctx.clock.unix_seconds());
    let update =
        (req.island_id == commander.0).then(|| super::trade::price_rollover(ctx, commander))??;
    Some(crate::network::router::Reply::from(Sc21210::default()).with_push(21242, &update))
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
                .get_or_insert_with(|| crate::island::snapshot::IslandState {
                    snapshot: crate::island::snapshot::initial(commander.0, ctx.gamedata)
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
    let state = ctx.player_state?;
    let active = state.read(Some(commander.0), |doc| {
        super::presence::matches_island(doc, req.island_id)
    })? && state
        .island_heartbeat(commander.0)
        .is_some_and(|heartbeat| {
            ctx.clock.unix_seconds().saturating_sub(heartbeat) <= PRESENCE_TIMEOUT_SECONDS
        });
    Some(Sc21231 {
        result: u32::from(!active),
    })
}
