use prost::Message;

use super::buildings::{self, TECHNOLOGY_SITE};
use serde::{Deserialize, Serialize};

use crate::proto::{
    Cs21200, PbIsland, PbIslandAppointArea, PbIslandBuild, PbIslandBuildCollect, PbIslandDressUser,
    PbIslandPrivate, PbIslandPublic, PbPlayerPosRecord, PbVector3, Sc21201,
};

const INITIAL_LEVEL: u32 = 1;
const INITIAL_SCENE: u32 = 1004;
const INITIAL_SEASON: u32 = 5;
const INITIAL_TECHNOLOGY_SLOT: u32 = 70201;
const MAX_SNAPSHOT_BYTES: usize = 262_144;

fn decode_public(id: u32, bytes: &[u8]) -> Option<PbIslandPublic> {
    if id == 0 || bytes.len() > MAX_SNAPSHOT_BYTES {
        return None;
    }
    let public = PbIslandPublic::decode(bytes).ok()?;
    (public.id == id && public.level > 0 && public.storage_level > 0 && public.agora_level > 0)
        .then_some(public)
}

pub(crate) fn valid_public_snapshots(snapshots: &std::collections::BTreeMap<u32, Vec<u8>>) -> bool {
    snapshots.len() <= 100
        && snapshots
            .iter()
            .all(|(&id, bytes)| decode_public(id, bytes).is_some())
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IslandState {
    pub snapshot: Vec<u8>,
}

impl IslandState {
    pub fn valid(&self, commander: u32) -> bool {
        self.snapshot.len() <= MAX_SNAPSHOT_BYTES
            && Sc21201::decode(self.snapshot.as_slice()).is_ok_and(|snapshot| {
                snapshot.island.public_data.id == commander
                    && snapshot.island.public_data.level > 0
                    && snapshot.island.public_data.storage_level > 0
                    && snapshot.island.public_data.agora_level > 0
                    && snapshot.island.private_data.is_some()
            })
    }
}

pub struct IslandSnapshot;

impl crate::packet::Packet for IslandSnapshot {
    const REQUEST: u16 = 21200;
    const RESPONSE: u16 = 21201;
    type Request = Cs21200;
    type Response = Sc21201;
}

pub(crate) fn initial(
    commander: u32,
    config: Option<&crate::player::gamedata::GameData>,
) -> Sc21201 {
    let mut public_data = PbIslandPublic {
        id: commander,
        level: INITIAL_LEVEL,
        storage_level: INITIAL_LEVEL,
        agora_level: INITIAL_LEVEL,
        ..Default::default()
    };
    if let Some(data) = config {
        buildings::refresh(&mut public_data, &data.island);
    }
    let mut private_data = PbIslandPrivate::default();
    private_data.season.id = config
        .and_then(|data| data.island.season().map(|season| season.0))
        .unwrap_or(INITIAL_SEASON);
    let (map_id, position, rotation) = config
        .and_then(|data| data.island.spawn())
        .map(|spawn| (spawn.map_id, spawn.param.position, spawn.param.rotation))
        .unwrap_or((INITIAL_SCENE, [93.05, 2.969, 65.89], [0.0; 3]));
    Sc21201 {
        island: PbIsland {
            public_data,
            private_data: Some(private_data),
        },
        player_position: PbPlayerPosRecord {
            map_id,
            position: PbVector3 {
                x: position[0],
                y: position[1],
                z: position[2],
            },
            rotation: PbVector3 {
                x: rotation[0],
                y: rotation[1],
                z: rotation[2],
            },
        },
    }
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs21200,
) -> Option<Sc21201> {
    if request.island_id != commander.0 {
        if let Some(mut overview) = ctx
            .player_state
            .and_then(|state| state.peer_island(request.island_id))
        {
            overview.island.private_data = None;
            return Some(overview);
        }
        let (peer, public) = ctx
            .player_state
            .and_then(|state| {
                state.read(Some(commander.0), |doc| {
                    let peer = doc
                        .local_peers
                        .get(&request.island_id)
                        .and_then(|peer| peer.island());
                    let public = doc
                        .island_public_snapshots
                        .get(&request.island_id)
                        .and_then(|bytes| decode_public(request.island_id, bytes));
                    (peer, public)
                })
            })
            .unwrap_or_default();
        let mut overview = peer.unwrap_or_else(|| {
            let mut overview = initial(request.island_id, ctx.gamedata);
            overview.player_position = PbPlayerPosRecord::default();
            overview
        });
        if let Some(public) = public {
            overview.island.public_data = public;
        }
        overview.island.private_data = None;
        return Some(overview);
    }
    let state = ctx.player_state?;
    state
        .write(Some(commander.0), |doc| {
            let mut snapshot = match &doc.island {
                Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
                None => initial(commander.0, ctx.gamedata),
            };
            let buildings = &mut snapshot.island.public_data.build_list;
            if !buildings
                .iter()
                .any(|building| building.id == TECHNOLOGY_SITE)
            {
                buildings.push(PbIslandBuild {
                    id: TECHNOLOGY_SITE,
                    appoint_list: vec![PbIslandAppointArea {
                        id: INITIAL_TECHNOLOGY_SLOT,
                        ..Default::default()
                    }],
                    build_collect: Some(PbIslandBuildCollect::default()),
                    ..Default::default()
                });
            }
            if let Some(data) = ctx.gamedata {
                buildings::refresh(&mut snapshot.island.public_data, &data.island);
                if let Some(private) = snapshot.island.private_data.as_mut() {
                    let dress = &mut private.user_dress;
                    let colors = data.island.ids("initial_dress_colordiff");
                    for id in data.island.ids("initial_dress") {
                        if dress.had_dress.iter().any(|item| item.id == id) {
                            continue;
                        }
                        dress.had_dress.push(PbIslandDressUser {
                            id,
                            state: 1,
                            color: 0,
                            color_list: colors
                                .iter()
                                .copied()
                                .filter(|color| {
                                    data.island
                                        .dress_colors
                                        .get(color)
                                        .is_some_and(|row| row.belongto_dress == id)
                                })
                                .collect(),
                        });
                    }
                }
                crate::island::order_manage::refresh(&mut snapshot, &data.island);
                crate::island::order_submit::refresh(
                    &mut snapshot,
                    &data.island,
                    ctx.clock.unix_seconds(),
                );
                super::order_ops::refresh_firm(
                    &mut snapshot,
                    &data.island,
                    ctx.clock.unix_seconds(),
                    &doc.region,
                );
                let now = ctx.clock.unix_seconds();
                let anchor = super::shop::anchor(&doc.region);
                for &id in data.island.normal_shops.keys() {
                    super::shop::get_shop(&data.island, &mut snapshot, id, now, anchor);
                }
            }
            super::order_submit::refresh_period(&mut snapshot, doc, ctx.clock.unix_seconds());
            let day = crate::island::trade::day_end(ctx.clock.unix_seconds(), &doc.region);
            if doc.island_restaurant_day != day {
                snapshot.island.public_data.trade_sys.today_num.clear();
                doc.island_restaurant_day = day;
            }
            let feedback_day =
                crate::island::greeting::day_end(ctx.clock.unix_seconds(), &doc.region);
            let login_day = crate::island::config::next_boundary(
                ctx.clock.unix_seconds(),
                super::tasks::anchor(&doc.region),
                crate::island::config::DAY,
            );
            super::achievements::record_login(&mut snapshot, &mut doc.island_login_day, login_day);
            crate::island::greeting::refresh(
                &mut snapshot,
                &mut doc.island_feedback_day,
                feedback_day,
            );
            crate::island::trade::refresh(&mut snapshot, ctx.clock.unix_seconds(), &doc.region);
            crate::island::social::refresh(&mut snapshot, ctx.clock.unix_seconds());
            super::action_flags_and_invites::reset_invite_day(
                &mut snapshot,
                ctx.clock.unix_seconds(),
                &doc.region,
                &mut doc.island_invite_reset,
            );
            doc.island = Some(IslandState {
                snapshot: snapshot.encode_to_vec(),
            });
            Ok::<_, ()>(snapshot)
        })
        .and_then(|result| match result {
            Ok(snapshot) => Some(snapshot),
            Err(crate::player::store::StoreError::Persist(error)) => {
                eprintln!("island snapshot save failed: {error}");
                state.read(Some(commander.0), |doc| {
                    let saved = doc.island.as_ref()?;
                    Sc21201::decode(saved.snapshot.as_slice()).ok()
                })?
            }
            Err(crate::player::store::StoreError::Rejected(())) => None,
        })
}

pub fn route_with_pushes(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs21200,
) -> Option<crate::network::router::Reply<Sc21201>> {
    let is_self = request.island_id == commander.0;
    let snapshot = route(ctx, commander, request)?;
    let mut reply = crate::network::router::Reply::from(snapshot);
    if is_self {
        let state = ctx.player_state?;
        for inviter_id in state.take_island_invites(commander.0).unwrap_or_default() {
            let public = state
                .peer_island(inviter_id)
                .map(|island| island.island.public_data);
            let notification = crate::proto::Sc21314 {
                island_id: inviter_id,
                gift_count: public.as_ref().map_or(0, |data| data.tree_gift_count),
                gift_visitor: public
                    .as_ref()
                    .map_or_else(Vec::new, |data| data.tree_gift_visitor.clone()),
                gift_timestamp: public.as_ref().map_or(0, |data| data.tree_gift_timestamp),
                cmd: 2,
            };
            reply = reply.with_push(21314, &notification);
        }
    }
    Some(reply)
}
