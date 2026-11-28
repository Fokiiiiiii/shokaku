use crate::{
    inventory::ledger::{Cost, DropKind, Inventory},
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{Cs63301, Cs70001, Sc12001, Sc12010, Sc63302, Sc70002, Shipinfo},
};
use prost::Message;
use std::collections::BTreeMap;

const INVALID: u32 = 1;

fn record_repair(repaired: &mut Vec<u32>, repair_id: u32) -> bool {
    if repaired.contains(&repair_id) {
        return false;
    }
    repaired.push(repair_id);
    true
}

pub struct Repair;
impl Packet for Repair {
    const REQUEST: u16 = 63301;
    const RESPONSE: u16 = 63302;
    type Request = Cs63301;
    type Response = Sc63302;
}

pub struct RepairLegacy;
impl Packet for RepairLegacy {
    const REQUEST: u16 = 4465;
    const RESPONSE: u16 = 4466;
    type Request = Cs70001;
    type Response = Sc70002;
}

fn owned_ship(ctx: &Ctx<'_>, commander: Commander, ship_id: u32) -> Option<Shipinfo> {
    let snapshot = ctx.snapshot?;
    for frame in snapshot.frames() {
        let ship = match frame.packet_id {
            12001 => {
                let ships = Sc12001::decode(frame.payload.as_slice()).ok()?.shiplist;
                ships.into_iter().find(|ship| ship.id == ship_id)
            }
            12010 => {
                let ships = Sc12010::decode(frame.payload.as_slice()).ok()?.ship_list;
                ships.into_iter().find(|ship| ship.id == ship_id)
            }
            _ => None,
        };
        if let Some(mut ship) = ship {
            if let Some(bytes) = ctx.player_state?.read(Some(commander.0), |doc| {
                doc.meta_ship_updates.get(&ship_id).cloned()
            })? {
                ship = Shipinfo::decode(bytes.as_slice()).ok()?;
            }
            return Some(ship);
        }
    }
    None
}

pub fn repair(ctx: &Ctx<'_>, commander: Commander, req: Cs63301) -> Option<Sc63302> {
    let data = ctx.gamedata?;
    let Some(row) = data.meta_repair(req.repair_id) else {
        return Some(Sc63302 { result: INVALID });
    };
    let Some(ship) = owned_ship(ctx, commander, req.ship_id) else {
        return Some(Sc63302 { result: INVALID });
    };
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(
        &snapshot.frame(11003)?.payload,
        &snapshot.frame(15001)?.payload,
    )?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let repaired = doc
            .meta_ship_repairs
            .entry(req.ship_id)
            .or_insert_with(|| ship.meta_repair_list.clone());
        if !data.meta_repair_is_next(ship.template_id, repaired, req.repair_id)
            || !record_repair(repaired, req.repair_id)
        {
            return Err(());
        }
        let ledger = doc.inventory.get_or_insert_with(Default::default);
        *ledger = inventory
            .spend(
                ledger,
                &[Cost {
                    kind: DropKind::Item,
                    id: row.item_id,
                    count: u64::from(row.item_num),
                }],
            )
            .map_err(|_| ())?;
        Ok(())
    })?;
    Some(Sc63302 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

pub fn repair_legacy(ctx: &Ctx<'_>, commander: Commander, req: Cs70001) -> Option<Sc70002> {
    let data = ctx.gamedata?;
    let Some(ship) = owned_ship(ctx, commander, req.id) else {
        return Some(Sc70002 { result: INVALID });
    };
    if !data.is_meta(ship.template_id) {
        return Some(Sc70002 { result: INVALID });
    }
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(
        &snapshot.frame(11003)?.payload,
        &snapshot.frame(15001)?.payload,
    )?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let repaired = doc
            .meta_ship_repairs
            .entry(ship.id)
            .or_insert_with(|| ship.meta_repair_list.clone());
        let mut next = repaired.clone();
        let mut item_costs = BTreeMap::<u32, u64>::new();
        for repair_id in &req.attr_list {
            let Some(row) = data.meta_repair(*repair_id) else {
                return Err(());
            };
            if !data.meta_repair_is_next(ship.template_id, &next, *repair_id)
                || !record_repair(&mut next, *repair_id)
            {
                return Err(());
            }
            let count = item_costs.entry(row.item_id).or_default();
            *count = count.checked_add(u64::from(row.item_num)).ok_or(())?;
        }
        let costs = item_costs
            .into_iter()
            .map(|(id, count)| Cost {
                kind: DropKind::Item,
                id,
                count,
            })
            .collect::<Vec<_>>();
        let ledger = doc.inventory.get_or_insert_with(Default::default);
        *ledger = inventory.spend(ledger, &costs).map_err(|_| ())?;
        *repaired = next;
        Ok(())
    })?;
    Some(Sc70002 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meta_repair_id_is_recorded_once_for_projection() {
        let mut repaired = vec![10101];
        assert!(record_repair(&mut repaired, 10102));
        assert!(!record_repair(&mut repaired, 10102));
        assert_eq!(repaired, vec![10101, 10102]);
    }
}
