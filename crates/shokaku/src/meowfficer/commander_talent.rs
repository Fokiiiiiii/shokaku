use crate::{
    inventory::ledger::{Cost, DropKind, Inventory, Ledger},
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::MeowfficerState,
    proto::{Cs25012, Sc11003, Sc15001, Sc25013},
};
use prost::Message;

const TALENT_LIMIT: usize = 5;

pub struct Learn;
impl Packet for Learn {
    const REQUEST: u16 = 25012;
    const RESPONSE: u16 = 25013;
    type Request = Cs25012;
    type Response = Sc25013;
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, req: Cs25012) -> Option<Sc25013> {
    let state = ctx.player_state?;
    let data = ctx.gamedata?;
    let Some(talent) = data.commander_ability(req.targetid) else {
        return Some(Sc25013 { result: 1 });
    };
    let snapshot = ctx.snapshot?;
    if req.commanderid == 0 || req.targetid == 0 {
        return Some(Sc25013 { result: 1 });
    }
    let resource_payload = snapshot.payload(11003)?;
    let item_payload = snapshot.payload(15001)?;
    Sc11003::decode(resource_payload).ok()?;
    Sc15001::decode(item_payload).ok()?;
    let inventory = Inventory::from_login(resource_payload, item_payload)?;
    let mut result = 1;
    let written = state.write(Some(commander.0), |doc| {
        let Some(cats) = doc.meowfficer.as_mut() else {
            return Err(());
        };
        let Some(cat) = cats.commanders.get_mut(&req.commanderid) else {
            return Err(());
        };
        let points = cat.level / 5;
        if points <= cat.used_pt
            || !cat.talent_choices.contains(&req.targetid)
            || cat.ability.contains(&req.targetid)
        {
            return Err(());
        }
        if req.replaceid != 0 && !cat.ability.contains(&req.replaceid) {
            return Err(());
        }
        let upgrade = cat.ability.iter().any(|id| {
            data.commander_ability(*id)
                .is_some_and(|old| old.group_id == talent.group_id)
        });
        if cat.ability.len() >= TALENT_LIMIT && req.replaceid == 0 && !upgrade {
            return Err(());
        }
        let ledger = doc.inventory.get_or_insert_with(Ledger::default);
        let updated = if talent.cost == 0 {
            ledger.clone()
        } else {
            inventory
                .spend(
                    ledger,
                    &[Cost {
                        kind: DropKind::Resource,
                        id: 1,
                        count: u64::from(talent.cost),
                    }],
                )
                .map_err(|_| ())?
        };
        cat.ability.retain(|id| {
            *id != req.replaceid
                && !data
                    .commander_ability(*id)
                    .is_some_and(|old| old.group_id == talent.group_id)
        });
        cat.ability.push(req.targetid);
        cat.used_pt = cat.used_pt.saturating_add(1);
        cat.talent_choices.clear();
        *ledger = updated;
        Ok(())
    });
    if let Some(Ok(())) = written {
        result = 0;
    }
    Some(Sc25013 { result })
}

pub fn empty_state() -> MeowfficerState {
    MeowfficerState::default()
}
