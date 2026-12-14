use std::collections::BTreeSet;

use prost::Message;
use shokaku_core::proto::{Cs13007, Sc13002, Sc13008};

pub struct Cancel;

impl crate::packet::Packet for Cancel {
    const REQUEST: u16 = 13007;
    const RESPONSE: u16 = 13008;
    type Request = Cs13007;
    type Response = Sc13008;
}

pub fn project(payload: &[u8], cancelled: &BTreeSet<u32>) -> Option<Vec<u8>> {
    let mut message = Sc13002::decode(payload).ok()?;
    for event in &mut message.collection_list {
        if cancelled.contains(&event.id) {
            event.finish_time = 0;
            event.ship_id_list.clear();
        }
    }
    Some(message.encode_to_vec())
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs13007,
) -> Option<Sc13008> {
    let snapshot = ctx.snapshot?;
    let state = ctx.player_state?;
    let payload = snapshot.payload(13002)?;
    let result = state
        .write(Some(commander.0), |doc| {
            let bytes = super::commission_run::projected_events(payload, doc).ok_or(())?;
            let events = Sc13002::decode(bytes.as_slice()).map_err(|_| ())?;
            if request.id == 0
                || !events.collection_list.iter().any(|event| {
                    event.id == request.id && event.finish_time > ctx.clock.unix_seconds()
                })
            {
                return Err(());
            }
            if let Some(run) = doc.commission_runs.get_mut(&request.id) {
                run.finish_time = 0;
                run.ship_ids.clear();
            } else if doc.commission_list.is_some() {
                let event = events
                    .collection_list
                    .iter()
                    .find(|row| row.id == request.id)
                    .ok_or(())?;
                doc.commission_runs.insert(
                    request.id,
                    super::commission_run::CommissionRun {
                        over_time: Some(event.over_time),
                        ..Default::default()
                    },
                );
            } else {
                if doc.commission_cancellations.len() >= 1024 {
                    return Err(());
                }
                doc.commission_cancellations.insert(request.id);
                doc.commission_starts.remove(&request.id);
            }
            Ok(0)
        })?
        .unwrap_or(1);
    Some(Sc13008 { result })
}

#[cfg(test)]
mod tests {
    use super::*;
    use shokaku_core::proto::Collectioninfo;

    #[test]
    fn cancellation_projects_snapshot_without_affecting_other_events() {
        let original = Sc13002 {
            max_team: 2,
            collection_list: vec![
                Collectioninfo {
                    id: 1,
                    finish_time: 100,
                    over_time: 200,
                    ship_id_list: vec![7],
                },
                Collectioninfo {
                    id: 2,
                    finish_time: 120,
                    over_time: 0,
                    ship_id_list: vec![8],
                },
            ],
        };
        let bytes = project(&original.encode_to_vec(), &BTreeSet::from([1])).unwrap();
        let projected = Sc13002::decode(bytes.as_slice()).unwrap();
        assert_eq!(projected.collection_list[0].finish_time, 0);
        assert_eq!(projected.collection_list[0].over_time, 200);
        assert!(projected.collection_list[0].ship_id_list.is_empty());
        assert_eq!(projected.collection_list[1], original.collection_list[1]);
    }
}
