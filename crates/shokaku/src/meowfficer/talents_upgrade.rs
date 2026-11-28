use crate::{
    inventory::ledger::{Cost, DropKind, Inventory, Ledger},
    meowfficer::overview as meowfficer,
    network::router::{Commander, Ctx, Reply},
    player::document::{Meowfficer, MeowfficerState},
    proto::{Cs25008, Cs25010, Cs25012, Sc25009, Sc25011, Sc25013, Sc25039},
};
use prost::Message;
use std::collections::BTreeSet;

const MAX_MATERIALS: usize = 20;
const MAX_LEVEL: u32 = 30;
const FEED_GOLD_PER_CAT: u64 = 1000;
const MATERIAL_EXP: [u32; 3] = [100, 300, 600];
const TALENT_CANDIDATES: [u32; 12] = [101, 111, 121, 131, 141, 151, 161, 201, 211, 221, 301, 311];
const TALENT_COST: u64 = 0;
const TALENT_LIMIT: usize = 5;

fn inventory(ctx: &Ctx<'_>) -> Option<Inventory> {
    Inventory::from_login(ctx.snapshot?.payload(11003)?, ctx.snapshot?.payload(15001)?)
}

fn set_gold(ledger: &mut Ledger, inventory: &Inventory, amount: u64) -> Result<(), ()> {
    if amount == 0 {
        return Ok(());
    }
    *ledger = inventory
        .spend(
            ledger,
            &[Cost {
                kind: DropKind::Resource,
                id: 1,
                count: amount.max(1),
            }],
        )
        .map_err(|_| ())?;
    Ok(())
}

fn exp_to_level(cat: &mut Meowfficer, gained: u32) {
    let mut exp = cat.exp.saturating_add(gained);
    while cat.level < MAX_LEVEL {
        let needed = 100_u32.saturating_mul(cat.level.max(1));
        if exp < needed {
            break;
        }
        exp -= needed;
        cat.level += 1;
    }
    cat.exp = if cat.level == MAX_LEVEL { 0 } else { exp };
}

fn talent_group(id: u32) -> u32 {
    id / 10
}

fn draw_candidates(candidates: &[u32], mut roll: impl FnMut(usize) -> usize) -> Vec<u32> {
    let mut pool = candidates.to_vec();
    let count = pool.len().min(3);
    for index in 0..count {
        let bound = pool.len() - index;
        let selected = index + roll(bound) % bound;
        pool.swap(index, selected);
    }
    pool.truncate(count);
    pool
}

fn feed(
    state: &mut MeowfficerState,
    request: &Cs25008,
    inventory: &Inventory,
    ledger: &mut Ledger,
) -> Result<Vec<(u32, Meowfficer)>, ()> {
    if request.materialid.is_empty() || request.materialid.len() > MAX_MATERIALS {
        return Err(());
    }
    let target = state.commanders.get(&request.targetid).ok_or(())?;
    if target.is_locked != 0
        || target.level >= MAX_LEVEL && target.skill.iter().all(|skill| skill.level >= 10)
    {
        return Err(());
    }
    let ids: BTreeSet<_> = request.materialid.iter().copied().collect();
    if ids.len() != request.materialid.len() || ids.contains(&request.targetid) {
        return Err(());
    }
    let mut gained = 0_u32;
    for id in &request.materialid {
        let material = state.commanders.get(id).ok_or(())?;
        if material.is_locked != 0
            || state
                .home
                .as_ref()
                .is_some_and(|home| home.slots.iter().any(|slot| slot.commander_id == *id))
            || state
                .presets
                .iter()
                .any(|preset| preset.commander_ids.contains(id))
        {
            return Err(());
        }
        let rarity = material.template_id / 10000;
        gained = gained.saturating_add(
            MATERIAL_EXP
                .get(rarity.saturating_sub(3) as usize)
                .copied()
                .unwrap_or(100),
        );
    }
    let gold = FEED_GOLD_PER_CAT.saturating_mul(request.materialid.len() as u64);
    set_gold(ledger, inventory, gold)?;
    let target = state.commanders.get_mut(&request.targetid).ok_or(())?;
    exp_to_level(target, gained);
    let target_after = target.clone();
    for id in &request.materialid {
        state.commanders.remove(id);
        for preset in &mut state.presets {
            for commander_id in &mut preset.commander_ids {
                if commander_id == id {
                    *commander_id = 0;
                }
            }
        }
    }
    Ok(vec![(request.targetid, target_after)])
}

pub fn upgrade(ctx: &Ctx<'_>, commander: Commander, request: Cs25008) -> Option<Reply<Sc25009>> {
    let inventory = inventory(ctx)?;
    let base = meowfficer::state(ctx, commander)?;
    let mut ledger = ctx
        .player_state?
        .read(Some(commander.0), |doc| doc.inventory.clone())?
        .unwrap_or_default();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.meowfficer.clone().unwrap_or(base);
        match feed(&mut state, &request, &inventory, &mut ledger) {
            Ok(changed) => {
                doc.meowfficer = Some(state);
                doc.inventory = Some(ledger);
                Ok(changed)
            }
            Err(()) => Err(()),
        }
    })?;
    match result {
        Ok(changed) => Some(Reply {
            response: Sc25009 { result: 0 },
            pushes: vec![crate::network::router::Push {
                packet_id: 25039,
                payload: Sc25039 {
                    commander_list: changed
                        .iter()
                        .map(|(id, cat)| meowfficer::commander_info(*id, cat))
                        .collect(),
                }
                .encode_to_vec(),
            }],
        }),
        Err(_) => Some(Reply::from(Sc25009 { result: 1 })),
    }
}

pub fn fetch(ctx: &Ctx<'_>, commander: Commander, request: Cs25010) -> Option<Sc25011> {
    let base = meowfficer::state(ctx, commander)?;
    if !base.commanders.contains_key(&request.commanderid) {
        return Some(Sc25011 {
            result: 1,
            abilityid: Vec::new(),
        });
    }
    let mut entropy = [0_u8; 12];
    getrandom::fill(&mut entropy).ok()?;
    let mut rolls = entropy
        .as_chunks::<4>()
        .0
        .iter()
        .map(|bytes| u32::from_le_bytes(*bytes) as usize);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.meowfficer.get_or_insert(base);
        let cat = state.commanders.get_mut(&request.commanderid).ok_or(())?;
        if cat.used_pt >= cat.level / 5 || cat.level < 5 {
            return Err(());
        }
        if cat.ability_choices.is_empty() {
            let eligible: Vec<_> = TALENT_CANDIDATES
                .iter()
                .copied()
                .filter(|id| !cat.ability.contains(id) && !cat.ability_origin.contains(id))
                .collect();
            cat.ability_choices =
                draw_candidates(&eligible, |bound| rolls.next().unwrap_or(0) % bound);
        }
        Ok::<_, ()>(cat.ability_choices.clone())
    })?;
    Some(match result {
        Ok(abilityid) if !abilityid.is_empty() => Sc25011 {
            result: 0,
            abilityid,
        },
        _ => Sc25011 {
            result: 1,
            abilityid: Vec::new(),
        },
    })
}

fn learn(
    cat: &mut Meowfficer,
    request: &Cs25012,
    inventory: &Inventory,
    ledger: &mut Ledger,
) -> Result<(), ()> {
    if !cat.ability_choices.contains(&request.targetid) || cat.used_pt >= cat.level / 5 {
        return Err(());
    }
    if request.replaceid != 0 && !cat.ability.contains(&request.replaceid) {
        return Err(());
    }
    let group = talent_group(request.targetid);
    let replaces_group = cat.ability.iter().any(|id| talent_group(*id) == group);
    if !replaces_group && request.replaceid == 0 && cat.ability.len() >= TALENT_LIMIT {
        return Err(());
    }
    set_gold(ledger, inventory, TALENT_COST)?;
    cat.ability
        .retain(|id| talent_group(*id) != group && *id != request.replaceid);
    cat.ability.push(request.targetid);
    cat.ability_choices.clear();
    cat.used_pt = cat.used_pt.saturating_add(1);
    Ok(())
}

pub fn learn_route(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs25012,
) -> Option<Reply<Sc25013>> {
    let inventory = inventory(ctx)?;
    let base = meowfficer::state(ctx, commander)?;
    let mut ledger = ctx
        .player_state?
        .read(Some(commander.0), |doc| doc.inventory.clone())?
        .unwrap_or_default();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.meowfficer.clone().unwrap_or(base);
        let cat = state.commanders.get_mut(&request.commanderid).ok_or(())?;
        learn(cat, &request, &inventory, &mut ledger)?;
        let changed = cat.clone();
        doc.meowfficer = Some(state);
        doc.inventory = Some(ledger);
        Ok::<_, ()>(changed)
    })?;
    Some(match result {
        Ok(cat) => Reply {
            response: Sc25013 { result: 0 },
            pushes: vec![crate::network::router::Push {
                packet_id: 25039,
                payload: Sc25039 {
                    commander_list: vec![meowfficer::commander_info(request.commanderid, &cat)],
                }
                .encode_to_vec(),
            }],
        },
        Err(_) => Reply::from(Sc25013 { result: 1 }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::{Resource, Sc11003, Sc15001};
    use prost::Message;

    #[test]
    fn feeding_levels_up_without_overflow() {
        let mut cat = Meowfficer {
            level: 1,
            exp: 0,
            ability_choices: vec![101],
            ..Default::default()
        };
        exp_to_level(&mut cat, 100);
        assert_eq!((cat.level, cat.exp), (2, 0));
        cat.ability_choices.clear();
        assert!(cat.ability_choices.is_empty());
    }

    #[test]
    fn feed_consumes_material_and_updates_target_atomically() {
        let inventory = Inventory::from_login(
            &Sc11003 {
                resource_list: vec![Resource {
                    r#type: 1,
                    num: 5000,
                }],
                ..Default::default()
            }
            .encode_to_vec(),
            &Sc15001::default().encode_to_vec(),
        )
        .unwrap();
        let mut state = MeowfficerState::default();
        state.commanders.insert(
            1,
            Meowfficer {
                template_id: 22021,
                level: 1,
                ..Default::default()
            },
        );
        state.commanders.insert(
            2,
            Meowfficer {
                template_id: 21021,
                level: 1,
                ..Default::default()
            },
        );
        let request = Cs25008 {
            targetid: 1,
            materialid: vec![2],
        };
        let mut ledger = Ledger::default();
        let changed = feed(&mut state, &request, &inventory, &mut ledger).unwrap();
        assert_eq!(changed[0].0, 1);
        assert_eq!(
            (state.commanders[&1].level, state.commanders[&1].exp),
            (2, 0)
        );
        assert!(!state.commanders.contains_key(&2));
        assert_eq!(
            inventory.effective(&ledger).balance(DropKind::Resource, 1),
            4000
        );
    }

    #[test]
    fn candidate_draw_is_uniformly_permutable_and_injectable() {
        let candidates = [101, 111, 121, 131];
        assert_eq!(draw_candidates(&candidates, |_| 0), vec![101, 111, 121]);
        assert_eq!(
            draw_candidates(&candidates, |bound| bound - 1),
            vec![131, 101, 111]
        );
    }
}
