use crate::network::router::{Commander, Ctx};
use crate::packet::Packet;
use crate::proto::{Buildinfo, Cs12025, Sc12024, Sc12026};
use prost::Message;
use std::collections::BTreeSet;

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

packet!(CollectBuild, Cs12025, Sc12026, 12025);

pub(crate) const FALLBACK_BUILD_TEMPLATE: u32 = 101171;

fn select_finished(slots: &[Buildinfo], positions: &[u32], now: u32) -> Vec<usize> {
    let positions: BTreeSet<usize> = positions
        .iter()
        .filter_map(|position| position.checked_sub(1))
        .map(|position| position as usize)
        .collect();
    positions
        .into_iter()
        .filter(|&index| {
            slots
                .get(index)
                .is_some_and(|slot| slot.finish_time > 0 && slot.finish_time <= now)
        })
        .collect()
}

pub fn collect_builds(ctx: &Ctx<'_>, commander: Commander, request: Cs12025) -> Option<Sc12026> {
    let state = ctx.player_state?;
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let now = ctx.clock.unix_seconds();
    let result = state.write(Some(commander.0), |doc| {
        let queue = doc.ship_build_queue.clone();
        let slots = match &queue {
            Some(queue) => queue
                .entries
                .iter()
                .map(|entry| Buildinfo {
                    time: entry.duration,
                    finish_time: entry.finish_time,
                    build_id: entry.pool_id,
                })
                .collect(),
            None => match &doc.collected_build_slots {
                Some(saved) => saved
                    .iter()
                    .map(|bytes| Buildinfo::decode(bytes.as_slice()).map_err(|_| ()))
                    .collect::<Result<Vec<_>, _>>()?,
                None => {
                    Sc12024::decode(snapshot.payload(12024).ok_or(())?)
                        .map_err(|_| ())?
                        .worklist_list
                }
            },
        };
        doc.regular_build_exchange_ships.retain(|id, _| {
            !doc.retired_ships.contains(id) && !doc.ship_advancement_removed.contains(id)
        });
        let selected = select_finished(&slots, &request.pos_list, now);
        if selected.is_empty() || doc.built_ships().count() + selected.len() > 256 {
            return Err(());
        }
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        let mut id = roster
            .owned_ids()
            .iter()
            .chain(&doc.retired_ships)
            .chain(&doc.ship_advancement_removed)
            .copied()
            .max()
            .unwrap_or(0);
        let mut ships = Vec::new();
        for &index in &selected {
            let template_id = queue.as_ref().map_or(FALLBACK_BUILD_TEMPLATE, |queue| {
                match queue.entries[index].template_id {
                    1 => FALLBACK_BUILD_TEMPLATE,
                    id => id,
                }
            });
            let template = data.ship_template(template_id).ok_or(())?;
            id = id.checked_add(1).ok_or(())?.max(template.group_type);
            let mut config = crate::ship::grant::GrantConfig::default();
            config.ships.mode = crate::ship::grant::ShipMode::Groups;
            config.ships.groups = vec![template.group_type];
            config.level = crate::ship::grant::Maximum::Value(1);
            config.intimacy =
                crate::ship::grant::Maximum::Value(crate::ship::grant::NEW_SHIP_INTIMACY);
            config.oath = false;
            config.retrofit = crate::ship::grant::Retrofit::None;
            config.strength = crate::ship::grant::Retrofit::None;
            config.id_offset = id - template.group_type;
            config.create_time = now;
            let mut ship = crate::ship::grant::build_one(data, &config, template_id)
                .map_err(|_| ())?
                .ships
                .into_iter()
                .find(|ship| ship.template_id == template_id)
                .ok_or(())?;
            ship.id = id;
            ships.push(ship);
        }
        for ship in &ships {
            doc.insert_built_ship(ship.id, ship.encode_to_vec());
        }
        if let Some(mut queue) = queue {
            queue.entries = queue
                .entries
                .into_iter()
                .enumerate()
                .filter(|(index, _)| !selected.contains(index))
                .map(|(_, entry)| entry)
                .collect();
            doc.ship_build_queue = Some(queue);
        } else {
            doc.collected_build_slots = Some(
                slots
                    .into_iter()
                    .enumerate()
                    .filter(|(index, _)| !selected.contains(index))
                    .map(|(_, slot)| slot.encode_to_vec())
                    .collect(),
            );
        }
        Ok::<_, ()>(ships)
    })?;
    Some(match result {
        Ok(ship_list) => Sc12026 {
            result: 0,
            ship_list,
        },
        Err(_) => Sc12026 {
            result: 1,
            ship_list: vec![],
        },
    })
}

pub fn collect_builds_with_collection(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs12025,
) -> Option<crate::network::router::Reply<Sc12026>> {
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let mut known = ctx.player_state?.read(Some(commander.0), |doc| {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        let mut groups: std::collections::BTreeSet<u32> = roster
            .owned_ids()
            .iter()
            .filter_map(|id| roster.ship_bytes(*id))
            .filter_map(|bytes| crate::proto::Shipinfo::decode(bytes.as_slice()).ok())
            .filter_map(|ship| {
                data.ship_template(ship.template_id)
                    .map(|template| template.group_type)
            })
            .collect();
        if let Some(collection) = snapshot
            .payload(17001)
            .and_then(|bytes| crate::proto::Sc17001::decode(bytes).ok())
        {
            groups.extend(collection.ship_info_list.into_iter().map(|entry| entry.id));
        }
        groups
    })?;
    let response = collect_builds(ctx, commander, request)?;
    let mut pushes = Vec::new();
    for ship in &response.ship_list {
        if let Some(template) = data.ship_template(ship.template_id)
            && known.insert(template.group_type)
        {
            pushes.push(crate::proto::Sc17004 {
                ship_info: crate::proto::ShipStatisticsInfo {
                    id: template.group_type,
                    star: template.star.unwrap_or(0),
                    heart_flag: 0,
                    heart_count: 0,
                    marry_flag: ship.propose,
                    intimacy_max: ship.intimacy,
                    lv_max: ship.level,
                },
            });
        }
    }
    let mut reply = crate::network::router::Reply::from(response);
    for push in pushes {
        reply = reply.with_push(17004, &push);
    }
    Some(reply)
}

#[cfg(test)]
mod tests {
    use super::select_finished;
    use crate::proto::Buildinfo;

    #[test]
    fn finished_build_positions_are_selected_once() {
        let slots = vec![
            Buildinfo {
                time: 10,
                finish_time: 20,
                build_id: 1,
            },
            Buildinfo {
                time: 10,
                finish_time: 40,
                build_id: 2,
            },
            Buildinfo {
                time: 10,
                finish_time: 25,
                build_id: 1,
            },
        ];
        assert_eq!(select_finished(&slots, &[3, 1, 1, 2], 30), vec![0, 2]);
    }
}
