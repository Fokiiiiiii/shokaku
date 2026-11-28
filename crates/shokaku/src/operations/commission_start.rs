use crate::{packet::Packet, proto};
use prost::Message;
use std::collections::{BTreeMap, BTreeSet};

const MAX_SHIPS: usize = 6;

pub struct Start;
impl Packet for Start {
    const REQUEST: u16 = 13_003;
    const RESPONSE: u16 = 13_004;
    type Request = proto::Cs13003;
    type Response = proto::Sc13004;
}

pub fn project(
    payload: &[u8],
    starts: &BTreeMap<u32, crate::player::commission_started::StartedCommission>,
    cancellations: &BTreeSet<u32>,
    finished: &BTreeSet<u32>,
    offers: &BTreeMap<u32, Vec<u8>>,
) -> Option<Vec<u8>> {
    let mut response = proto::Sc13002::decode(payload).ok()?;
    response
        .collection_list
        .retain(|event| !finished.contains(&event.id));
    for (id, bytes) in offers {
        if !response.collection_list.iter().any(|event| event.id == *id) {
            response
                .collection_list
                .push(proto::Collectioninfo::decode(bytes.as_slice()).ok()?);
        }
    }
    for event in &mut response.collection_list {
        if cancellations.contains(&event.id) {
            event.finish_time = 0;
            event.ship_id_list.clear();
        } else if let Some(start) = starts.get(&event.id) {
            event.finish_time = start.finish_time;
            event.ship_id_list.clone_from(&start.ship_id_list);
        }
    }
    Some(response.encode_to_vec())
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs13003,
) -> Option<proto::Sc13004> {
    let snapshot = ctx.snapshot?;
    let state = ctx.player_state?;
    let events = proto::Sc13002::decode(snapshot.payload(13002)?).ok()?;
    let ships = proto::Sc12001::decode(snapshot.payload(12001)?).ok()?;
    let owned: BTreeSet<u32> = ships.shiplist.iter().map(|ship| ship.id).collect();
    let Some(config) = ctx.gamedata?.commission(request.id) else {
        return Some(proto::Sc13004 { result: 1 });
    };
    let mut ship_ids = BTreeSet::new();
    let valid_ships = request.ship_id_list.len() >= config.ship_num as usize
        && request.ship_id_list.len() <= MAX_SHIPS
        && request.ship_id_list.iter().all(|ship_id| {
            if !owned.contains(ship_id) || !ship_ids.insert(*ship_id) {
                return false;
            }
            ships
                .shiplist
                .iter()
                .find(|ship| ship.id == *ship_id)
                .and_then(|ship| {
                    ctx.gamedata?
                        .ship_template(ship.template_id)
                        .map(|template| (ship, template))
                })
                .is_some_and(|(ship, template)| {
                    config.ship_type.contains(&template.group_type) && ship.template_id != 0
                })
        });
    let now = ctx.clock.unix_seconds();
    let result = state.write(Some(commander.0), |doc| {
        let Some(event) = events
            .collection_list
            .iter()
            .find(|event| event.id == request.id)
        else {
            return Ok(1);
        };
        let running = events
            .collection_list
            .iter()
            .filter(|event| {
                event.finish_time > now && !doc.commission_cancellations.contains(&event.id)
            })
            .count()
            + doc
                .commission_starts
                .iter()
                .filter(|(id, start)| {
                    start.finish_time > now && !doc.commission_cancellations.contains(id)
                })
                .count();
        let occupied: BTreeSet<u32> = events
            .collection_list
            .iter()
            .filter(|event| {
                event.finish_time > now && !doc.commission_cancellations.contains(&event.id)
            })
            .flat_map(|event| event.ship_id_list.iter().copied())
            .chain(
                doc.commission_starts
                    .iter()
                    .filter(|(id, start)| {
                        start.finish_time > now && !doc.commission_cancellations.contains(id)
                    })
                    .flat_map(|(_, start)| start.ship_id_list.iter().copied()),
            )
            .collect();
        let leveled = request.ship_id_list.iter().any(|ship_id| {
            ships
                .shiplist
                .iter()
                .find(|ship| ship.id == *ship_id)
                .is_some_and(|ship| ship.level >= config.ship_lv)
        });
        if !valid_ships
            || !leveled
            || request
                .ship_id_list
                .iter()
                .any(|ship_id| occupied.contains(ship_id))
            || event.finish_time != 0
            || (event.over_time != 0 && event.over_time <= now)
            || doc.commission_starts.contains_key(&request.id)
            || running >= events.max_team as usize
            || doc.commission_starts.len() >= 1024
        {
            return Ok(1);
        }
        doc.commission_starts.insert(
            request.id,
            crate::player::commission_started::StartedCommission {
                finish_time: now.saturating_add(config.collect_time),
                ship_id_list: request.ship_id_list.clone(),
            },
        );
        Ok::<_, ()>(0)
    })?;
    Some(proto::Sc13004 {
        result: result.unwrap_or(1),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::Collectioninfo;

    #[test]
    fn projection_applies_started_commission_and_respects_cancel() {
        let response = proto::Sc13002 {
            max_team: 2,
            collection_list: vec![Collectioninfo {
                id: 10,
                finish_time: 0,
                over_time: 0,
                ship_id_list: vec![],
            }],
        };
        let starts = BTreeMap::from([(
            10,
            crate::player::commission_started::StartedCommission {
                finish_time: 100,
                ship_id_list: vec![5],
            },
        )]);
        let bytes = project(
            &response.encode_to_vec(),
            &starts,
            &BTreeSet::new(),
            &BTreeSet::new(),
            &BTreeMap::new(),
        )
        .unwrap();
        let projected = proto::Sc13002::decode(bytes.as_slice()).unwrap();
        assert_eq!(projected.collection_list[0].finish_time, 100);
        assert_eq!(projected.collection_list[0].ship_id_list, vec![5]);
        let bytes = project(
            &response.encode_to_vec(),
            &starts,
            &BTreeSet::from([10]),
            &BTreeSet::new(),
            &BTreeMap::new(),
        )
        .unwrap();
        let projected = proto::Sc13002::decode(bytes.as_slice()).unwrap();
        assert_eq!(projected.collection_list[0].finish_time, 0);
        assert!(projected.collection_list[0].ship_id_list.is_empty());
    }
}
