use crate::{
    inventory::ledger::{Drop, DropKind, Inventory},
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    proto::*,
};
use prost::Message;
use std::collections::BTreeSet;

pub struct Submit;
impl Packet for Submit {
    const REQUEST: u16 = 20205;
    const RESPONSE: u16 = 20206;
    type Request = Cs20205;
    type Response = Sc20206;
    fn valid_payload(payload: &[u8]) -> bool {
        use crate::packet::Required;
        crate::wire::WireMessage::parse(payload)
            .is_some_and(|_| crate::wire::has_fields(payload, Cs20205::REQUIRED))
    }
}

fn number(row: &serde_json::Value, field: &str) -> Option<u32> {
    row.get(field)
        .and_then(|value| value.as_u64().or_else(|| value.as_str()?.parse().ok()))
        .and_then(|value| u32::try_from(value).ok())
}

fn drops(row: &serde_json::Value) -> Vec<Dropinfo> {
    row.get("award_display")
        .cloned()
        .and_then(|value| crate::player::gamedata::value_entries_from(value).ok())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|entry| {
            let fields = crate::player::gamedata::value_entries_from(entry).ok()?;
            Some(Dropinfo {
                r#type: u32::try_from(fields.first()?.as_u64()?).ok()?,
                id: u32::try_from(fields.get(1)?.as_u64()?).ok()?,
                number: u32::try_from(fields.get(2)?.as_u64()?).ok()?,
            })
        })
        .collect()
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs20205) -> Option<Reply<Sc20206>> {
    let base = Sc20201::decode(ctx.snapshot?.payload(20201)?).ok()?;
    let activity = base
        .info
        .iter()
        .find(|entry| entry.act_id == request.act_id)?;
    let inventory =
        Inventory::from_login(ctx.snapshot?.payload(11003)?, ctx.snapshot?.payload(15001)?)?;
    let mut unique = BTreeSet::new();
    let mut claimed = Vec::new();
    for id in &request.task_ids {
        if !unique.insert(*id) {
            return Some(Reply::from(Sc20206 {
                result: 1,
                award_list: vec![],
            }));
        }
        let Some(task) = activity.tasks.iter().find(|task| task.id == *id) else {
            return Some(Reply::from(Sc20206 {
                result: 1,
                award_list: vec![],
            }));
        };
        let row = ctx.gamedata?.tasks.get(id)?;
        if activity.finish_ids.contains(id) || task.progress < number(row, "target_num")? {
            return Some(Reply::from(Sc20206 {
                result: 1,
                award_list: vec![],
            }));
        }
        claimed.push((*id, task.progress, drops(row)));
    }
    if claimed.is_empty() {
        return Some(Reply::from(Sc20206 {
            result: 1,
            award_list: vec![],
        }));
    }
    let award_list: Vec<_> = claimed
        .iter()
        .flat_map(|(_, _, awards)| awards.clone())
        .collect();
    let grants = award_list
        .iter()
        .filter(|drop| matches!(drop.r#type, 1 | 2))
        .map(|drop| Drop {
            kind: DropKind::from_lua(drop.r#type),
            id: drop.id,
            count: u64::from(drop.number),
        })
        .collect::<Vec<_>>();
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let mut progress = document.activity_task_progress.clone().unwrap_or_default();
        for (id, _, _) in &claimed {
            if !progress.complete(request.act_id, *id) {
                return Err(());
            }
        }
        let ledger = inventory
            .grant(&document.inventory.clone().unwrap_or_default(), &grants)
            .map_err(|_| ())?;
        if !progress.valid() {
            return Err(());
        }
        document.activity_task_progress = Some(progress);
        document.inventory = Some(ledger);
        Ok::<_, ()>(())
    })?;
    if result.is_err() {
        return Some(Reply::from(Sc20206 {
            result: 1,
            award_list: vec![],
        }));
    }
    let mut reply = Reply::from(Sc20206 {
        result: 0,
        award_list,
    });
    reply = reply.with_push(
        20204,
        &Sc20204 {
            info: vec![ActTaskList {
                act_id: request.act_id,
                tasks: claimed
                    .iter()
                    .map(|(id, progress, _)| ActTask {
                        id: *id,
                        progress: *progress,
                    })
                    .collect(),
            }],
        },
    );
    Some(reply)
}
