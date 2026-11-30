use crate::proto;
use prost::Message;
use std::collections::{BTreeMap, BTreeSet};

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
