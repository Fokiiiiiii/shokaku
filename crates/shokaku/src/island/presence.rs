use prost::Message;
use serde::{Deserialize, Serialize};

use crate::network::router::{Commander, Ctx};
use crate::proto::{Cs21202, Cs21204, Cs21208, Cs21209, Cs21211, Sc21203, Sc21205, Sc21210};

const MAX_SYNC_BYTES: usize = 65536;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Presence {
    pub object: Option<(u32, u32, u32, u32)>,
    pub sync: Vec<u8>,
    #[serde(default)]
    pub map_id: u32,
    #[serde(skip)]
    pub visiting: Option<u32>,
    #[serde(default, rename = "heartbeat", skip_serializing)]
    _heartbeat: u32,
}

impl Presence {
    pub fn valid(&self) -> bool {
        self.sync.len() <= MAX_SYNC_BYTES
            && (self.sync.is_empty() || Cs21211::decode(self.sync.as_slice()).is_ok())
    }
}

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
packet!(Exit, Cs21204, Sc21205, 21204, 21205);
packet!(Queue, Cs21208, Sc21203, 21208, 21203);
packet!(Control, Cs21209, Sc21210, 21209, 21210);
packet!(Sync, Cs21211, Sc21210, 21211, 21212);

pub(crate) fn matches_island(
    doc: &crate::player::document::PlayerDocument,
    island_id: u32,
) -> bool {
    island_id
        == doc
            .island_presence
            .as_ref()
            .and_then(|presence| presence.visiting)
            .unwrap_or(doc.commander_id)
}

pub fn exit(ctx: &Ctx<'_>, commander: Commander, req: Cs21204) -> Option<Sc21205> {
    let state = ctx.player_state?;
    if !state.read(Some(commander.0), |doc| matches_island(doc, req.island_id))? {
        return Some(Sc21205 { result: 1 });
    }
    ctx.player_state?
        .write_island_presence(commander.0, None, |doc| {
            if !matches_island(doc, req.island_id) {
                return Err(());
            }
            doc.island_presence = None;
            Ok::<_, ()>(Sc21205 { result: 0 })
        })?
        .ok()
}

pub fn queue(ctx: &Ctx<'_>, commander: Commander, req: Cs21208) -> Option<Sc21203> {
    crate::island::fishing_exchange::enter(
        ctx,
        commander,
        Cs21202 {
            island_id: req.island_id,
            code: None,
        },
    )
}

pub fn control(ctx: &Ctx<'_>, commander: Commander, req: Cs21209) -> Option<Sc21210> {
    if req.island_id != commander.0 || req.op > 1 {
        return Some(Sc21210 { result: 1 });
    }
    ctx.player_state?
        .write(Some(commander.0), |doc| {
            let presence = doc.island_presence.get_or_insert_with(Presence::default);
            presence.object = if req.op == 1 {
                Some((req.r#type, req.obj_id, req.slot_id, req.status))
            } else {
                None
            };
            Ok::<_, ()>(Sc21210 { result: 0 })
        })?
        .ok()
}

pub fn sync(ctx: &Ctx<'_>, commander: Commander, req: Option<Cs21211>) {
    let Some(req) = req.filter(|req| req.island_id == commander.0) else {
        return;
    };
    let bytes = req.encode_to_vec();
    if bytes.len() > MAX_SYNC_BYTES {
        return;
    }
    if let Some(state) = ctx.player_state {
        let _ = state.write(Some(commander.0), |doc| {
            doc.island_presence
                .get_or_insert_with(Presence::default)
                .sync = bytes;
            Ok::<_, ()>(())
        });
    }
}
