use crate::island::config::IslandConfig;
use crate::network::router::{Commander, Ctx, Reply};
use crate::proto::*;
use prost::Message;

pub(crate) const TECHNOLOGY_SITE: u32 = 702;
const STARTING_PLACES: [u32; 3] = [101, 401, 402];

fn starts_open(id: u32, unlock_type: u32) -> bool {
    unlock_type == 0 || STARTING_PLACES.contains(&id)
}

pub(crate) fn refresh(public: &mut PbIslandPublic, config: &IslandConfig) {
    let unlocked = |kind, effect| {
        public.ability_list.iter().any(|id| {
            config
                .abilities
                .get(id)
                .is_some_and(|a| a.r#type == kind && a.effect == effect)
        })
    };
    let defaults = config
        .setting_value("mining_default_slot")
        .and_then(|value| value.as_array());
    for (&id, place) in &config.production_places {
        if !starts_open(id, place.unlock_type) && !unlocked(2, id) {
            continue;
        }
        let index = public
            .build_list
            .iter()
            .position(|b| b.id == id)
            .unwrap_or_else(|| {
                public.build_list.push(PbIslandBuild {
                    id,
                    ..Default::default()
                });
                public.build_list.len() - 1
            });
        let building = &mut public.build_list[index];
        building
            .build_collect
            .get_or_insert_with(|| PbIslandBuildCollect {
                collect_list: defaults
                    .into_iter()
                    .flatten()
                    .find_map(|entry| {
                        (entry.get(0)?.as_u64()? == u64::from(id)).then(|| {
                            entry
                                .get(1)
                                .and_then(|list| list.as_array())
                                .into_iter()
                                .flatten()
                                .filter_map(|node| u32::try_from(node.as_u64()?).ok())
                                .collect()
                        })
                    })
                    .unwrap_or_default(),
                ..Default::default()
            });
        for (&slot_id, slot) in &config.production_slots {
            if slot.place != id || (slot.unlock_type != 0 && !unlocked(9, slot_id)) {
                continue;
            }
            match slot.r#type {
                1 if !building.hand_list.iter().any(|area| area.id == slot_id) => {
                    building.hand_list.push(PbIslandHandArea {
                        id: slot_id,
                        ..Default::default()
                    });
                }
                3 | 9 => {
                    let index = building
                        .appoint_list
                        .iter()
                        .position(|area| area.id == slot_id)
                        .unwrap_or_else(|| {
                            building.appoint_list.push(PbIslandAppointArea {
                                id: slot_id,
                                part_list: config
                                    .ranch_animals
                                    .iter()
                                    .filter_map(|(&id, a)| {
                                        (a.slot_id == slot_id
                                            && a.unlock == 0
                                            && slot.unlock_type == 0)
                                            .then_some(id)
                                    })
                                    .collect(),
                                ..Default::default()
                            });
                            building.appoint_list.len() - 1
                        });
                    let parts = &mut building.appoint_list[index].part_list;
                    for (&id, animal) in &config.ranch_animals {
                        if animal.slot_id == slot_id && unlocked(11, id) && !parts.contains(&id) {
                            parts.push(id);
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

pub(crate) fn with_pushes<T, R>(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: T,
    handler: impl FnOnce(&Ctx<'_>, Commander, T) -> Option<R>,
) -> Option<Reply<R>> {
    let buildings = || {
        ctx.player_state
            .and_then(|state| {
                state.read(Some(commander.0), |doc| {
                    let snapshot =
                        Sc21201::decode(doc.island.as_ref()?.snapshot.as_slice()).ok()?;
                    Some(snapshot.island.public_data.build_list)
                })
            })
            .flatten()
            .unwrap_or_default()
    };
    let before = buildings();
    let response = handler(ctx, commander, req)?;
    let mut reply = Reply::from(response);
    for build in buildings() {
        if !before.iter().any(|old| old.id == build.id)
            && ctx.gamedata.is_some_and(|data| {
                data.island
                    .production_places
                    .get(&build.id)
                    .is_some_and(|place| !starts_open(build.id, place.unlock_type))
            })
        {
            reply = reply.with_push(21519, &Sc21519 { build });
        }
    }
    Some(reply)
}
