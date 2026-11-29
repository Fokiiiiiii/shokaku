use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    network::router::{Commander, Ctx, Reply},
    proto::*,
};

pub struct Quick;
impl crate::packet::Packet for Quick {
    const REQUEST: u16 = 20207;
    const RESPONSE: u16 = 20208;
    type Request = Cs20207;
    type Response = Sc20208;
}

const QUICK_TICKET: u32 = 15013;

fn number(row: &serde_json::Value, key: &str) -> Option<u32> {
    row.get(key).and_then(|value| {
        value
            .as_u64()
            .or_else(|| value.as_str().and_then(|s| s.parse().ok()))
            .and_then(|value| u32::try_from(value).ok())
    })
}

fn awards(row: &serde_json::Value) -> Option<Vec<Dropinfo>> {
    let values = row.get("award_display")?.as_array()?;
    values
        .iter()
        .map(|entry| {
            let fields = entry.as_array()?;
            Some(Dropinfo {
                r#type: u32::try_from(fields.first()?.as_u64()?).ok()?,
                id: u32::try_from(fields.get(1)?.as_u64()?).ok()?,
                number: u32::try_from(fields.get(2)?.as_u64()?).ok()?,
            })
        })
        .collect()
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs20207) -> Option<Reply<Sc20208>> {
    let data = ctx.gamedata?;
    if !crate::activity::task_progress::task_open(ctx, request.act_id, request.task_id) {
        return Some(Reply::from(Sc20208 {
            result: 1,
            award_list: vec![],
        }));
    }
    let snapshot = ctx.snapshot?;
    let base = super::task_progress::base_tasks(snapshot, data, ctx.clock.unix_seconds())?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let row = data.tasks.get(&request.task_id)?;
    let cost = number(row, "quick_finish")?;
    let target = number(row, "target_num")?;
    let award_list = awards(row)?;
    let cruise = data
        .activity_template(request.act_id)
        .and_then(|row| number(row, "type"))
        == Some(54);
    let cruise_pt = cruise
        .then(|| data.world_config("battlepass_event_pt", request.act_id))
        .flatten()
        .and_then(|row| number(row, "pt"));
    let target_activity = base
        .info
        .iter()
        .find(|activity| activity.act_id == request.act_id)?;
    target_activity
        .tasks
        .iter()
        .find(|task| task.id == request.task_id)?;
    if target_activity.finish_ids.contains(&request.task_id)
        || cost == 0
        || cost != request.item_cost
    {
        return Some(Reply::from(Sc20208 {
            result: 1,
            award_list: vec![],
        }));
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut progress = doc.activity_task_progress.clone().unwrap_or_default();
        if !progress.complete(request.act_id, request.task_id) {
            return Err(());
        }
        let mut ledger = inventory
            .spend(
                &doc.inventory.clone().unwrap_or_default(),
                &[Cost {
                    kind: DropKind::Item,
                    id: QUICK_TICKET,
                    count: u64::from(cost),
                }],
            )
            .map_err(|_| ())?;
        let drops: Vec<_> = award_list
            .iter()
            .filter(|drop| matches!(drop.r#type, 1 | 2))
            .map(|drop| Drop {
                kind: DropKind::from_lua(drop.r#type),
                id: drop.id,
                count: u64::from(drop.number),
            })
            .collect();
        ledger = inventory.grant(&ledger, &drops).map_err(|_| ())?;
        if !progress.valid() {
            return Err(());
        }
        for drop in &award_list {
            if drop.r#type == 8 && cruise_pt == Some(drop.id) {
                let points = doc.shop_activity_points.entry(request.act_id).or_default();
                *points = points.checked_add(drop.number).ok_or(())?;
            }
        }
        doc.activity_task_progress = Some(progress);
        doc.inventory = Some(ledger);
        Ok::<_, ()>(())
    })?;
    if result.is_err() {
        return Some(Reply::from(Sc20208 {
            result: 1,
            award_list: vec![],
        }));
    }
    let reply = Reply::from(Sc20208 {
        result: 0,
        award_list,
    });
    if cruise {
        return Some(reply);
    }
    Some(reply.with_push(
        20204,
        &Sc20204 {
            info: vec![ActTaskList {
                act_id: request.act_id,
                tasks: vec![ActTask {
                    id: request.task_id,
                    progress: target,
                }],
            }],
        },
    ))
}
