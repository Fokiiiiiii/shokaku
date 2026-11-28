use prost::Message;

use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    player::store::StoreError,
    proto,
};

#[derive(Clone, PartialEq, Message)]
pub struct Cs12038 {
    #[prost(uint32, optional, tag = "1")]
    pub ship_id: Option<u32>,
}

#[derive(Clone, PartialEq, Message)]
pub struct Sc12039 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct Cs12043 {
    #[prost(uint32, optional, tag = "1")]
    pub r#type: Option<u32>,
}

#[derive(Clone, PartialEq, Message)]
pub struct BuildResultInfo {
    #[prost(uint32, required, tag = "1")]
    pub pos: u32,
    #[prost(uint32, required, tag = "2")]
    pub tid: u32,
}

#[derive(Clone, PartialEq, Message)]
pub struct Sc12044 {
    #[prost(message, repeated, tag = "1")]
    pub info_list: Vec<BuildResultInfo>,
}

#[derive(Clone, PartialEq, Message)]
pub struct Cs12045 {
    #[prost(uint32, optional, tag = "1")]
    pub r#type: Option<u32>,
}

impl crate::packet::Required for Cs12038 {
    const REQUIRED: &'static [u32] = &[];
}

impl crate::packet::Required for Cs12043 {
    const REQUIRED: &'static [u32] = &[];
}

impl crate::packet::Required for Cs12045 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, Message)]
pub struct Sc12046 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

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

packet!(UpgradeMaxLevel, Cs12038, Sc12039, 12038);
packet!(BuildResults, Cs12043, Sc12044, 12043);
packet!(ConfirmBuilds, Cs12045, Sc12046, 12045);

pub fn upgrade_max_level(ctx: &Ctx<'_>, commander: Commander, request: Cs12038) -> Option<Sc12039> {
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let resources = snapshot.payload(11003)?;
    let items = snapshot.payload(15001)?;
    let base = Inventory::from_login(resources, items)?;
    let ship_id = request.ship_id?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        let bytes = roster.ship_bytes(ship_id).ok_or(())?;
        let ship = proto::Shipinfo::decode(bytes.as_slice()).map_err(|_| ())?;
        if ship.level != ship.max_level || ship.exp == 0 {
            return Err(());
        }
        let next = data.next_ship_max_level(ship.max_level).ok_or(())?;
        let rarity = data
            .ship_statistics(ship.template_id)
            .and_then(|stats| stats.rarity)
            .ok_or(())?;
        let configured = data.ship_max_level_cost(ship.max_level, rarity).ok_or(())?;
        if configured.is_empty() {
            return Err(());
        }
        let costs = configured
            .into_iter()
            .map(|[kind, id, count]| Cost {
                kind: DropKind::from_lua(kind),
                id,
                count: u64::from(count),
            })
            .collect::<Vec<_>>();
        let ledger = base
            .spend(&doc.inventory.clone().unwrap_or_default(), &costs)
            .map_err(|_| ())?;
        doc.ship_max_level_updates.insert(ship_id, next);
        doc.inventory = Some(ledger);
        Ok(())
    });
    match result {
        Some(Ok(())) => Some(Sc12039 { result: 0 }),
        Some(Err(StoreError::Rejected(()))) => Some(Sc12039 { result: 1 }),
        Some(Err(StoreError::Persist(_))) | None => None,
    }
}

pub fn build_results(ctx: &Ctx<'_>, _commander: Commander, request: Cs12043) -> Option<Sc12044> {
    if request.r#type != Some(0) {
        return Some(Sc12044 {
            info_list: Vec::new(),
        });
    }
    let snapshot = ctx.snapshot?;
    let mut builds = snapshot
        .frames()
        .find(|frame| frame.packet_id == 12024)
        .and_then(|frame| proto::Sc12024::decode(frame.payload.as_slice()).ok())
        .map(|state| state.worklist_list)
        .unwrap_or_default();
    if let Some(state) = ctx.player_state {
        let (extra, updates) = state.read(Some(_commander.0), |doc| {
            (doc.ship_builds.clone(), doc.ship_build_updates.clone())
        })?;
        for (index, build) in builds.iter_mut().enumerate() {
            if let Some(finish_time) = updates.get(&(index as u32 + 1)) {
                build.finish_time = *finish_time;
            }
        }
        builds.extend(extra.into_iter().map(|entry| proto::Buildinfo {
            time: crate::ship::packets::BUILDING_TIME,
            finish_time: entry.finish_time,
            build_id: entry.build_id,
        }));
    }
    let fallback_template = snapshot
        .payload(12001)
        .and_then(|payload| proto::Sc12001::decode(payload).ok())
        .and_then(|state| state.shiplist.first().map(|ship| ship.template_id))
        .unwrap_or(0);
    let now = ctx.clock.unix_seconds();
    Some(Sc12044 {
        info_list: builds
            .iter()
            .enumerate()
            .filter(|(_, build)| build.finish_time <= now)
            .map(|(index, build)| BuildResultInfo {
                pos: index as u32 + 1,
                tid: if fallback_template == 0 {
                    build.build_id
                } else {
                    fallback_template
                },
            })
            .collect(),
    })
}

pub fn confirm_builds(_ctx: &Ctx<'_>, _commander: Commander, _request: Cs12045) -> Option<Sc12046> {
    Some(Sc12046 { result: 0 })
}
