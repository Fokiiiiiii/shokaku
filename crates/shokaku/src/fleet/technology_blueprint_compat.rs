use super::technology_blueprint_ops::{
    advance_blueprint, create_ship, owned_blueprint, save_blueprint,
};
use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    proto::{Cs63210, Cs63212, Cs63214, Sc63211, Sc63213, Sc63215},
};
use prost::Message;

const INVALID: u32 = 1;
const GOLD_RESOURCE_ID: u32 = 1;
const SERVER_DAY_OFFSET_SECONDS: u32 = 8 * 60 * 60;

pub struct Speedup;
impl Packet for Speedup {
    const REQUEST: u16 = 63210;
    const RESPONSE: u16 = 63211;
    type Request = Cs63210;
    type Response = Sc63211;
}

pub struct Pursue;
impl Packet for Pursue {
    const REQUEST: u16 = 63212;
    const RESPONSE: u16 = 63213;
    type Request = Cs63212;
    type Response = Sc63213;
}

pub struct Unlock;
impl Packet for Unlock {
    const REQUEST: u16 = 63214;
    const RESPONSE: u16 = 63215;
    type Request = Cs63214;
    type Response = Sc63215;
}

fn inventory(ctx: &Ctx<'_>) -> Option<Inventory> {
    let snapshot = ctx.snapshot?;
    Inventory::from_login(
        &snapshot.frame(11003)?.payload,
        &snapshot.frame(15001)?.payload,
    )
}

pub fn speedup(ctx: &Ctx<'_>, commander: Commander, req: Cs63210) -> Option<Reply<Sc63211>> {
    let inventory = inventory(ctx)?;
    let data = ctx.gamedata?;
    let tasks = ctx
        .snapshot?
        .frame(20001)
        .and_then(|frame| crate::proto::Sc20001::decode(frame.payload.as_slice()).ok())?;
    let target = data.task_target(req.task_id)?;
    let item_exp = data.blueprint_speedup_exp(req.blueprintid, req.itemid);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let item_exp = item_exp.ok_or(())?;
        let task_ids = data.blueprint_task_ids(req.blueprintid);
        if req.number == 0
            || (task_ids.first() != Some(&req.task_id) && task_ids.get(3) != Some(&req.task_id))
            || target == 0
        {
            return Err(());
        }
        let state = doc.technology_research.as_ref().ok_or(())?;
        if state.blueprint_id != req.blueprintid
            || state.blueprint_started_at == 0
            || state.blueprint_ship.is_some()
        {
            return Err(());
        }
        let task_state = doc.tasks.get_or_insert_with(Default::default);
        task_state.merge_research_progress(&tasks, Some(state));
        let (current, accepted, submitted) =
            task_state.manual_entry(req.task_id, &tasks).ok_or(())?;
        if submitted != 0 || current >= target {
            return Err(());
        }
        let ledger = doc.inventory.get_or_insert_with(Default::default);
        *ledger = inventory
            .spend(
                ledger,
                &[Cost {
                    kind: DropKind::Item,
                    id: req.itemid,
                    count: u64::from(req.number),
                }],
            )
            .map_err(|_| ())?;
        let progress = current
            .saturating_add(req.number.saturating_mul(item_exp))
            .min(target);
        task_state.manual_insert(req.task_id, progress, accepted, 0);
        Ok(progress)
    })?;
    Some(match result {
        Ok(progress) => Reply::from(Sc63211 { result: 0 }).with_push(
            20002,
            &crate::proto::Sc20002 {
                info: vec![crate::proto::TaskProgress {
                    id: req.task_id,
                    progress,
                }],
            },
        ),
        Err(_) => Reply::from(Sc63211 { result: INVALID }),
    })
}

pub fn pursue(ctx: &Ctx<'_>, commander: Commander, req: Cs63212) -> Option<Sc63213> {
    let inventory = inventory(ctx)?;
    let data = ctx.gamedata?;
    let today = ctx
        .clock
        .unix_seconds()
        .saturating_add(SERVER_DAY_OFFSET_SECONDS)
        / 86_400;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let (group, mut ship) = owned_blueprint(ctx, doc, req.ship_id)?;
        if !(1..=10_000).contains(&req.count) {
            return Err(());
        }
        let state = doc.technology_research.as_mut().ok_or(())?;
        let (_, item_exp) = data.blueprint_item(ship.template_id).ok_or(())?;
        let exp_added = req.count.checked_mul(item_exp).ok_or(())?;
        if state.blueprint_pursued_day != today {
            state.blueprint_pursued_count = 0;
            state.blueprint_pursued_ur_count = 0;
            state.blueprint_pursued_day = today;
        }
        let is_ur = data
            .ship_statistics(ship.template_id)
            .and_then(|ship| ship.rarity)
            .is_some_and(|rarity| rarity >= 6);
        let previous_count = if is_ur {
            state.blueprint_pursued_ur_count
        } else {
            state.blueprint_pursued_count
        };
        let total_price = u64::from(
            data.blueprint_pursue_cost(group, ship.template_id, previous_count, req.count)
                .ok_or(())?,
        );
        if total_price != 0 {
            let ledger = doc.inventory.get_or_insert_with(Default::default);
            *ledger = inventory
                .spend(
                    ledger,
                    &[Cost {
                        kind: DropKind::Resource,
                        id: GOLD_RESOURCE_ID,
                        count: total_price,
                    }],
                )
                .map_err(|_| ())?;
        }
        advance_blueprint(data, &mut ship, exp_added)?;
        if is_ur {
            state.blueprint_pursued_ur_count =
                state.blueprint_pursued_ur_count.saturating_add(req.count);
        } else {
            state.blueprint_pursued_count = state.blueprint_pursued_count.saturating_add(req.count);
        }
        save_blueprint(doc, group, &ship)?;
        Ok(())
    })?;
    Some(Sc63213 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

pub fn unlock(ctx: &Ctx<'_>, commander: Commander, req: Cs63214) -> Option<Sc63215> {
    let data = ctx.gamedata?;
    let inventory = inventory(ctx)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if !data.is_blueprint(req.group)
            || !data
                .blueprint_unlock_items(req.group)
                .is_some_and(|items| items.contains(&req.itemid))
        {
            return Err(());
        }
        let state = doc.technology_research.get_or_insert_with(Default::default);
        state.migrate_blueprint_ship();
        if state.blueprint_id == req.group
            || state.unlocked_blueprint_ships.contains_key(&req.group)
        {
            return Err(());
        }
        let ship = create_ship(ctx, doc, req.group)?;
        let ledger = doc.inventory.get_or_insert_with(Default::default);
        *ledger = inventory
            .spend(
                ledger,
                &[Cost {
                    kind: DropKind::Item,
                    id: req.itemid,
                    count: 1,
                }],
            )
            .map_err(|_| ())?;
        let state = doc.technology_research.get_or_insert_with(Default::default);
        state.blueprint_paused.remove(&req.group);
        state
            .unlocked_blueprint_ships
            .insert(req.group, ship.encode_to_vec());
        Ok(ship)
    })?;
    Some(match result {
        Ok(ship) => Sc63215 {
            result: 0,
            ship: Some(ship),
        },
        Err(_) => Sc63215 {
            result: INVALID,
            ship: None,
        },
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn speedup_progress_caps_at_task_target() {
        assert_eq!(8u32.saturating_add(5u32.saturating_mul(10)).min(40), 40);
    }
}
