use crate::{
    inventory::ledger::{Cost, DropKind, Inventory, Ledger},
    meowfficer::overview::{self as meowfficer, COMMANDER_BOX_COUNT, MAX_COMMANDERS},
    network::router::{Commander, Ctx},
    player::document::{
        Meowfficer, MeowfficerBox, MeowfficerPreset, MeowfficerSkill, MeowfficerState,
    },
    player::gamedata::CommanderTemplate,
    proto::{Cs25002, Cs25004, Sc11003, Sc25001, Sc25003, Sc25005},
};
use prost::Message;

const WORKERS: usize = 4;
const DURATIONS: [(u32, u32); 3] = [(5940, 9120), (19800, 26760), (34500, 38700)];
const INITIAL_ABILITIES: &[u32] = &[
    101, 111, 121, 131, 141, 151, 161, 201, 211, 221, 301, 311, 321, 401, 411, 501, 511, 601, 611,
    621, 631, 641, 651, 701, 711, 721, 731, 741, 751, 761, 771, 801, 811, 821, 831, 901, 911, 921,
    931,
];

pub(crate) fn initial_state(message: Sc25001) -> MeowfficerState {
    MeowfficerState {
        commanders: message
            .commanders
            .into_iter()
            .map(|cat| {
                (
                    cat.id,
                    Meowfficer {
                        template_id: cat.template_id,
                        level: cat.level,
                        exp: cat.exp,
                        is_locked: cat.is_locked,
                        ability: cat.ability,
                        ability_origin: cat.ability_origin,
                        talent_choices: Vec::new(),
                        ability_choices: Vec::new(),
                        ability_time: cat.ability_time,
                        skill: cat
                            .skill
                            .into_iter()
                            .map(|s| MeowfficerSkill {
                                id: s.id,
                                exp: s.exp,
                                level: 0,
                            })
                            .collect(),
                        used_pt: cat.used_pt,
                        name: cat.name,
                        rename_time: cat.rename_time,
                        home_clean_time: cat.home_clean_time,
                        home_play_time: cat.home_play_time,
                        home_feed_time: cat.home_feed_time,
                    },
                )
            })
            .collect(),
        boxes: message
            .r#box
            .into_iter()
            .map(|b| MeowfficerBox {
                id: b.id,
                pool_id: b.pool_id,
                finish_time: b.finish_time,
                begin_time: b.begin_time,
                selected_template: None,
            })
            .collect(),
        usage_count: message.usage_count,
        presets: message
            .presets
            .into_iter()
            .map(|p| MeowfficerPreset {
                id: p.id,
                renamed_at: 0,
                name: p.name,
                commander_ids: {
                    let mut ids = vec![0; 2];
                    for c in p.commandersid {
                        if (1..=2).contains(&c.pos) {
                            ids[c.pos as usize - 1] = c.id;
                        }
                    }
                    ids
                },
            })
            .collect(),
        home: None,
    }
}

fn duration(pool: u32, template: u32) -> Option<u32> {
    let (min, max) = *DURATIONS.get(pool.checked_sub(1)? as usize)?;
    if let Some(seconds) = [(22021, 5940), (21021, 19800), (40011, 34500)]
        .into_iter()
        .find_map(|(id, seconds)| (id == template).then_some(seconds))
    {
        return Some(seconds);
    }
    Some(min + (template % ((max - min) / 60 + 1)) * 60)
}

fn choose(templates: &[CommanderTemplate], pool: u32, roll: u32) -> Option<&CommanderTemplate> {
    let rarity = pool.checked_add(2)?;
    let candidates: Vec<_> = templates
        .iter()
        .filter(|t| t.rarity == rarity && t.id % 10 == 1)
        .collect();
    candidates
        .get(roll as usize % candidates.len().max(1))
        .copied()
}

fn build(
    state: &mut MeowfficerState,
    inventory: &Inventory,
    ledger: &Ledger,
    material: (u32, u32, u32),
    templates: &[CommanderTemplate],
    now: u32,
    roll: u32,
) -> Result<(Ledger, MeowfficerBox), ()> {
    let (pool, item, count) = material;
    let template = choose(templates, pool, roll).ok_or(())?;
    let seconds = duration(pool, template.id).ok_or(())?;
    let id = (1..=COMMANDER_BOX_COUNT as u32)
        .find(|id| {
            state
                .boxes
                .iter()
                .all(|b| b.id != *id || b.finish_time == 0)
        })
        .ok_or(())?;
    let mut active: Vec<_> = state.boxes.iter().filter(|b| b.finish_time > now).collect();
    active.sort_by_key(|b| (b.begin_time, b.id));
    let mut free = [now; WORKERS];
    for b in active {
        let slot = free.iter_mut().min().ok_or(())?;
        *slot = (*slot).max(b.finish_time);
    }
    let begin = *free.iter().min().ok_or(())?;
    let finish = begin.checked_add(seconds).ok_or(())?;
    let spent = inventory
        .spend(
            ledger,
            &[Cost {
                kind: DropKind::Item,
                id: item,
                count: u64::from(count),
            }],
        )
        .map_err(|_| ())?;
    let result = MeowfficerBox {
        id,
        pool_id: pool,
        begin_time: begin,
        finish_time: finish,
        selected_template: Some(template.id),
    };
    state.boxes.retain(|b| b.id != id);
    state.boxes.push(result.clone());
    state.boxes.sort_by_key(|b| b.id);
    Ok((spent, result))
}

fn claim(
    state: &mut MeowfficerState,
    box_id: u32,
    capacity: usize,
    templates: &[CommanderTemplate],
    now: u32,
    roll: u32,
) -> Result<(u32, Meowfficer, u32), ()> {
    if state.commanders.len() >= capacity.min(MAX_COMMANDERS) {
        return Err(());
    }
    let b = state
        .boxes
        .iter()
        .find(|b| b.id == box_id && b.finish_time != 0 && b.finish_time <= now)
        .ok_or(())?;
    let template = match b.selected_template {
        Some(id) => templates
            .iter()
            .find(|t| t.id == id && b.pool_id.checked_add(2) == Some(t.rarity)),
        None => choose(templates, b.pool_id, roll),
    }
    .ok_or(())?;
    let id = (1..=u32::MAX)
        .find(|id| !state.commanders.contains_key(id))
        .ok_or(())?;
    let ability = INITIAL_ABILITIES[roll as usize % INITIAL_ABILITIES.len()];
    let cat = Meowfficer {
        template_id: template.id,
        level: 1,
        ability: vec![ability],
        ability_origin: vec![ability],
        skill: vec![MeowfficerSkill {
            id: template.skill_id,
            level: 0,
            exp: 0,
        }],
        ..Default::default()
    };
    let finish = b.finish_time;
    state.commanders.insert(id, cat.clone());
    let b = state.boxes.iter_mut().find(|b| b.id == box_id).ok_or(())?;
    b.begin_time = 0;
    b.finish_time = 0;
    b.selected_template = None;
    Ok((id, cat, finish))
}

fn random() -> Option<u32> {
    let mut bytes = [0; 4];
    getrandom::fill(&mut bytes).ok()?;
    Some(u32::from_le_bytes(bytes))
}

pub fn build_route(ctx: &Ctx<'_>, commander: Commander, request: Cs25002) -> Option<Sc25003> {
    let snapshot = ctx.snapshot?;
    let data = ctx.gamedata?;
    let material = data.commander_material(request.boxid);
    let templates: Vec<_> = data.commander_templates().cloned().collect();
    let inventory = Inventory::starting(snapshot)?;
    let base = initial_state(Sc25001::decode(snapshot.payload(25001)?).ok()?);
    let roll = random()?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.meowfficer.clone().unwrap_or(base);
        let material = material.ok_or(())?;
        let (ledger, b) = build(
            &mut state,
            &inventory,
            &doc.inventory.clone().unwrap_or_default(),
            (request.boxid, material.use_item, material.number_1),
            &templates,
            ctx.clock.unix_seconds(),
            roll,
        )?;
        doc.inventory = Some(ledger);
        doc.meowfficer = Some(state);
        Ok::<_, ()>(b)
    })?;
    Some(match result {
        Ok(b) => Sc25003 {
            result: 0,
            r#box: meowfficer::box_info(&b),
        },
        Err(_) => Sc25003 {
            result: 1,
            r#box: Default::default(),
        },
    })
}

pub fn claim_route(ctx: &Ctx<'_>, commander: Commander, request: Cs25004) -> Option<Sc25005> {
    let snapshot = ctx.snapshot?;
    let player = Sc11003::decode(snapshot.payload(11003)?).ok()?;
    let base = initial_state(Sc25001::decode(snapshot.payload(25001)?).ok()?);
    let templates: Vec<_> = ctx.gamedata?.commander_templates().cloned().collect();
    let roll = random()?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.meowfficer.clone().unwrap_or(base);
        let result = claim(
            &mut state,
            request.boxid,
            doc.capacities
                .get(&30)
                .copied()
                .unwrap_or(player.commander_bag_max)
                .saturating_add(
                    doc.normal_shop
                        .as_ref()
                        .map_or(0, |shop| crate::shop::normal::capacity(shop, 30)),
                ) as usize,
            &templates,
            ctx.clock.unix_seconds(),
            roll,
        )?;
        doc.meowfficer = Some(state);
        Ok::<_, ()>(result)
    })?;
    Some(match result {
        Ok((id, cat, finish_time)) => Sc25005 {
            result: 0,
            commander: meowfficer::commander_info(id, &cat),
            finish_time,
        },
        Err(_) => Sc25005 {
            result: 1,
            commander: Default::default(),
            finish_time: 0,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::{Iteminfo, Sc15001};

    fn fixture() -> (Inventory, Vec<CommanderTemplate>) {
        let player = Sc11003::default().encode_to_vec();
        let bag = Sc15001 {
            item_list: vec![Iteminfo {
                id: 20011,
                count: 10,
            }],
            ..Default::default()
        }
        .encode_to_vec();
        (
            Inventory::import_packets(&player, &bag).unwrap(),
            vec![CommanderTemplate {
                id: 22021,
                rarity: 3,
                skill_id: 22021,
            }],
        )
    }

    #[test]
    fn build_consumes_item_schedules_four_workers_and_preserves_selection() {
        let (inventory, templates) = fixture();
        let mut state = MeowfficerState::default();
        let mut ledger = Ledger::default();
        for n in 0..5 {
            let (new_ledger, b) = build(
                &mut state,
                &inventory,
                &ledger,
                (1, 20011, 1),
                &templates,
                100,
                0,
            )
            .unwrap();
            ledger = new_ledger;
            assert_eq!(b.begin_time, if n < 4 { 100 } else { 6040 });
            assert_eq!(b.selected_template, Some(22021));
        }
        assert_eq!(
            inventory.effective(&ledger).balance(DropKind::Item, 20011),
            5
        );
        let before = state.boxes.len();
        assert!(
            build(
                &mut state,
                &inventory,
                &ledger,
                (1, 20012, 1),
                &templates,
                100,
                0
            )
            .is_err()
        );
        assert_eq!(state.boxes.len(), before);
    }

    #[test]
    fn claim_checks_completion_capacity_and_prevents_duplicate_claims() {
        let (inventory, templates) = fixture();
        let mut state = MeowfficerState::default();
        build(
            &mut state,
            &inventory,
            &Ledger::default(),
            (1, 20011, 1),
            &templates,
            100,
            0,
        )
        .unwrap();
        assert!(claim(&mut state, 1, 10, &templates, 6039, 0).is_err());
        assert!(claim(&mut state, 1, 0, &templates, 6040, 0).is_err());
        let (id, cat, finish) = claim(&mut state, 1, 10, &templates, 6040, 0).unwrap();
        assert_eq!(
            (id, cat.template_id, cat.level, finish),
            (1, 22021, 1, 6040)
        );
        assert_eq!(cat.ability, cat.ability_origin);
        assert_eq!(cat.skill[0].id, 22021);
        assert!(claim(&mut state, 1, 10, &templates, 6040, 0).is_err());
        assert_eq!(state.boxes[0].finish_time, 0);
    }

    #[test]
    fn expanded_bag_can_claim_up_to_four_hundred_commanders() {
        let (_, templates) = fixture();
        let mut state = MeowfficerState {
            boxes: vec![MeowfficerBox {
                id: 1,
                pool_id: 1,
                finish_time: 100,
                ..Default::default()
            }],
            ..Default::default()
        };
        for id in 1..=399 {
            state.commanders.insert(
                id,
                Meowfficer {
                    template_id: 22021,
                    level: 1,
                    ..Default::default()
                },
            );
        }
        state.boxes.push(MeowfficerBox {
            id: 2,
            pool_id: 1,
            finish_time: 100,
            ..Default::default()
        });
        assert!(claim(&mut state, 1, 399, &templates, 100, 0).is_err());
        assert_eq!(
            claim(&mut state, 1, 400, &templates, 100, 0).unwrap().0,
            400
        );
        assert!(claim(&mut state, 2, 500, &templates, 100, 0).is_err());
        assert!(meowfficer::validate(&state));
    }
}
