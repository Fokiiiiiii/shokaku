use prost::Message;
use shokaku_core::proto::{Cs13005, Sc13002, Sc13006};

pub struct Finish;
impl crate::packet::Packet for Finish {
    const REQUEST: u16 = 13005;
    const RESPONSE: u16 = 13006;
    type Request = Cs13005;
    type Response = Sc13006;
}

const GREAT_SUCCESS_PERCENT: u32 = 10;

fn count(value: &str) -> u32 {
    value
        .split(['~', '+'])
        .next()
        .and_then(|part| part.parse().ok())
        .unwrap_or_default()
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs13005,
) -> Option<Sc13006> {
    let snapshot = ctx.snapshot?;
    let events = Sc13002::decode(snapshot.payload(13002)?).ok()?;
    let data = ctx.gamedata?;
    let Some(config) = data.commission(request.id) else {
        return Some(failed());
    };
    if config.r#type == 0 {
        return Some(failed());
    }
    let now = ctx.clock.unix_seconds();
    let (starts, finished, offered): (_, _, std::collections::BTreeSet<u32>) =
        ctx.player_state?.read(Some(commander.0), |doc| {
            (
                doc.commission_starts.clone(),
                doc.commission_finished.clone(),
                doc.commission_offers.keys().copied().collect(),
            )
        })?;
    let Some(event) = events
        .collection_list
        .iter()
        .find(|event| event.id == request.id)
    else {
        return Some(failed());
    };
    let finish_time = starts
        .get(&request.id)
        .map_or(event.finish_time, |start| start.finish_time);
    if finish_time == 0 || finish_time > now {
        return Some(failed());
    }
    let great = request.id % 100 < GREAT_SUCCESS_PERCENT;
    let mut drops: Vec<_> = config
        .drop_display
        .iter()
        .filter(|row| row.id != 59000 && (row.r#type == 1 || row.r#type == 2))
        .filter_map(|row| {
            let number = count(&row.nums);
            (number > 0).then_some(crate::proto::Dropinfo {
                r#type: row.r#type,
                id: row.id,
                number,
            })
        })
        .collect();
    if great
        && let Some(special) = config
            .special_drop
            .as_ref()
            .and_then(serde_json::Value::as_object)
        && let (Some(kind), Some(id)) = (
            special.get("type").and_then(serde_json::Value::as_u64),
            special.get("id").and_then(serde_json::Value::as_u64),
        )
        && (kind == 1 || kind == 2)
        && let (Ok(kind), Ok(id)) = (u32::try_from(kind), u32::try_from(id))
    {
        drops.push(crate::proto::Dropinfo {
            r#type: kind,
            id,
            number: 1,
        });
    }
    let inventory_drops: Vec<_> = drops
        .iter()
        .map(|drop| crate::inventory::ledger::Drop {
            kind: crate::inventory::ledger::DropKind::from_lua(drop.r#type),
            id: drop.id,
            count: u64::from(drop.number),
        })
        .collect();
    let existing: std::collections::BTreeSet<u32> = events
        .collection_list
        .iter()
        .map(|event| event.id)
        .collect();
    let offer = data.collection_templates.keys().find_map(|id| {
        if *id == request.id
            || existing.contains(id)
            || finished.contains(id)
            || offered.contains(id)
        {
            return None;
        }
        let candidate = data.commission(*id)?;
        (candidate.r#type == config.r#type && candidate.time == 0).then_some(
            crate::proto::Collectioninfo {
                id: *id,
                finish_time: 0,
                over_time: 0,
                ship_id_list: Vec::new(),
            },
        )
    });
    let resources = ctx.snapshot?.payload(11003)?;
    let items = ctx.snapshot?.payload(15001)?;
    let state = ctx.player_state?;
    let committed = state.write(Some(commander.0), |doc| {
        let Some(base) = crate::inventory::ledger::Inventory::from_login(resources, items) else {
            return Ok::<_, ()>(false);
        };
        let ledger = doc.inventory.clone().unwrap_or_default();
        let Ok(updated) = base.grant(&ledger, &inventory_drops) else {
            return Ok(false);
        };
        doc.inventory = Some(updated);
        doc.commission_starts.remove(&request.id);
        doc.commission_cancellations.remove(&request.id);
        doc.commission_finished.insert(request.id);
        if let Some(offer) = &offer {
            doc.commission_offers
                .insert(offer.id, offer.encode_to_vec());
        }
        Ok(true)
    })?;
    if !committed.unwrap_or(false) {
        return Some(failed());
    }
    Some(Sc13006 {
        result: 0,
        exp: config.exp,
        drop_list: drops,
        new_collection: offer.into_iter().collect(),
        is_cri: u32::from(great),
    })
}

fn failed() -> Sc13006 {
    Sc13006 {
        result: 1,
        exp: 0,
        drop_list: Vec::new(),
        new_collection: Vec::new(),
        is_cri: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_ranges_choose_the_lowest_configured_count() {
        assert_eq!(count("100~170"), 100);
        assert_eq!(count("3000+"), 3000);
        assert_eq!(count("0"), 0);
    }
}
