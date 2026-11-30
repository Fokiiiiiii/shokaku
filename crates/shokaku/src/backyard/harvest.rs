use crate::{
    inventory::ledger::{Drop, DropKind, Inventory},
    login::roster::Roster,
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};
use prost::Message;

const RESULT_OK: u32 = 0;
const RESULT_FAILED: u32 = 1;
const DORM_MONEY_RESOURCE: u32 = 6;
const FALLBACK_MAX_INTIMACY: u32 = 20_000;

pub struct HarvestIntimacy;
impl Packet for HarvestIntimacy {
    const REQUEST: u16 = 19011;
    const RESPONSE: u16 = 19012;
    type Request = proto::Cs19011;
    type Response = proto::Sc19012;
}

pub struct HarvestMoney;
impl Packet for HarvestMoney {
    const REQUEST: u16 = 19013;
    const RESPONSE: u16 = 19014;
    type Request = proto::Cs19013;
    type Response = proto::Sc19014;
}

pub fn harvest_intimacy(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19011,
) -> Option<proto::Sc19012> {
    Some(proto::Sc19012 {
        result: harvest(ctx, commander, request.id, false),
    })
}

pub fn harvest_money(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19013,
) -> Option<proto::Sc19014> {
    Some(proto::Sc19014 {
        result: harvest(ctx, commander, request.id, true),
    })
}

fn harvest(ctx: &Ctx<'_>, commander: Commander, ship_id: u32, money_only: bool) -> u32 {
    if money_only && ship_id == 0 {
        return RESULT_FAILED;
    }
    let (Some(snapshot), Some(state)) = (ctx.snapshot, ctx.player_state) else {
        return RESULT_FAILED;
    };
    let max_intimacy = ctx
        .gamedata
        .and_then(crate::player::gamedata::GameData::max_intimacy)
        .unwrap_or(FALLBACK_MAX_INTIMACY);
    let result = state.write(Some(commander.0), |doc| {
        let Some(mut dorm) = crate::backyard::dorm_state::read_snapshot_for_harvest(ctx, doc)
        else {
            return Ok::<u32, ()>(RESULT_FAILED);
        };
        let candidates: Vec<_> = dorm
            .ship_list
            .iter()
            .enumerate()
            .filter(|(_, ship)| ship_id == 0 || ship.id == ship_id)
            .filter(|(_, ship)| ship_id != 0 || ship.pop_icon > 0 || ship.pop_intimacy > 0)
            .map(|(index, _)| index)
            .collect();
        if candidates.is_empty() {
            return Ok(RESULT_FAILED);
        }
        let roster = Roster::new(snapshot, ctx.grant, doc);
        if candidates
            .iter()
            .any(|index| roster.ship(dorm.ship_list[*index].id).is_none())
        {
            return Ok(RESULT_FAILED);
        }
        let intimacy = doc
            .backyard
            .as_ref()
            .map(|backyard| backyard.ship_intimacy.clone())
            .unwrap_or_default();
        let mut next_intimacy = intimacy;
        let mut money = 0u64;
        for index in &candidates {
            let ship = &mut dorm.ship_list[*index];
            if ship.pop_intimacy > 0 {
                let owned = roster.ship(ship.id).ok_or(())?;
                let current = owned.intimacy;
                let cap = if owned.proposed {
                    max_intimacy
                } else {
                    max_intimacy.min(10_000)
                };
                let updated = harvested_intimacy(current, ship.pop_intimacy, cap);
                if updated != current {
                    next_intimacy.insert(ship.id, updated);
                }
                ship.pop_intimacy = 0;
            }
            money = money.saturating_add(u64::from(ship.pop_icon));
            ship.pop_icon = 0;
        }
        let mut inventory_ledger = doc.inventory.clone().unwrap_or_default();
        if money > 0 {
            let base = Inventory::from_login(
                snapshot.payload(11003).ok_or(())?,
                snapshot.payload(15001).ok_or(())?,
            )
            .ok_or(())?;
            inventory_ledger = base
                .grant(
                    &inventory_ledger,
                    &[Drop {
                        kind: DropKind::Resource,
                        id: DORM_MONEY_RESOURCE,
                        count: money,
                    }],
                )
                .map_err(|_| ())?;
        }
        doc.inventory = (!inventory_ledger.deltas.is_empty()).then_some(inventory_ledger);
        doc.backyard = Some(crate::backyard::dorm_state::BackyardState {
            snapshot: dorm.encode_to_vec(),
            ship_intimacy: next_intimacy,
        });
        Ok(RESULT_OK)
    });
    result
        .map(|result| result.unwrap_or(RESULT_FAILED))
        .unwrap_or(RESULT_FAILED)
}

fn harvested_intimacy(current: u32, amount: u32, cap: u32) -> u32 {
    current.saturating_add(amount).min(cap)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intimacy_harvest_clamps_to_configured_upper_bound() {
        assert_eq!(harvested_intimacy(19_990, 50, 20_000), 20_000);
        assert_eq!(harvested_intimacy(20_000, 50, 20_000), 20_000);
        assert_eq!(harvested_intimacy(10, 50, 100), 60);
    }
}
