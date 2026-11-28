use crate::{
    meowfficer::overview::{self as meowfficer, COMMANDER_HOME_NUMBER},
    meowfficer::upgrade::{MAX_LEVEL, add_exp},
    network::router::{Commander, Ctx},
    player::document::MeowfficerState,
    player::gamedata::CommanderTemplate,
    proto::{Cs25030, Sc25031},
};

const SECONDS_PER_EXP: u32 = 60;

pub(crate) fn settle(state: &mut MeowfficerState, templates: &[CommanderTemplate], now: u32) {
    let Some(home) = &mut state.home else {
        return;
    };
    for slot in &mut home.slots {
        let Some(cat) = state.commanders.get_mut(&slot.commander_id) else {
            continue;
        };
        let Some(template) = templates.iter().find(|t| t.id == cat.template_id) else {
            continue;
        };
        if slot.exp_time == 0 {
            slot.exp_time = now;
        }
        let gained = now.saturating_sub(slot.exp_time) / SECONDS_PER_EXP;
        if gained != 0 {
            slot.exp_time += gained * SECONDS_PER_EXP;
            let old_level = cat.level;
            (cat.level, cat.exp) = add_exp(cat, template.rarity, gained);
            if !home.scene_open && old_level < MAX_LEVEL {
                let credited = if cat.level == MAX_LEVEL {
                    gained.saturating_sub(cat.exp)
                } else {
                    gained
                };
                slot.cache_exp = slot.cache_exp.saturating_add(credited);
            }
        }
        slot.commander_level = Some(cat.level);
        slot.commander_exp = Some(cat.exp);
    }
}

fn place(
    state: &mut MeowfficerState,
    request: &Cs25030,
    templates: &[CommanderTemplate],
    now: u32,
) -> Result<Sc25031, ()> {
    let home = crate::meowfficer::home::home(state);
    let unlocked = (home.level.saturating_add(1) / 2).min(COMMANDER_HOME_NUMBER as u32);
    if request.slotidx == 0 || request.slotidx > unlocked || home.level == 0 || home.level > 15 {
        return Err(());
    }
    let index = home
        .slots
        .iter()
        .position(|slot| slot.id == request.slotidx)
        .ok_or(())?;
    let old = home.slots[index].commander_id;
    if old == request.commander_id
        || (request.commander_id != 0
            && home
                .slots
                .iter()
                .any(|slot| slot.commander_id == request.commander_id))
    {
        return Err(());
    }
    if request.commander_id != 0 && !state.commanders.contains_key(&request.commander_id) {
        return Err(());
    }
    settle(state, templates, now);
    let (level, exp) = state
        .commanders
        .get(&old)
        .map_or((0, 0), |cat| (cat.level, cat.exp));
    let slot = &mut state.home.as_mut().ok_or(())?.slots[index];
    slot.commander_id = request.commander_id;
    slot.exp_time = now;
    let new = state.commanders.get(&request.commander_id);
    slot.commander_level = new.map(|cat| cat.level);
    slot.commander_exp = new.map(|cat| cat.exp);
    slot.cache_exp = 0;
    Ok(Sc25031 {
        result: 0,
        time: now,
        commander_level: level,
        commander_exp: exp,
    })
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs25030) -> Option<Sc25031> {
    let base = meowfficer::state(ctx, commander)?;
    let templates: Vec<_> = ctx.gamedata?.commander_templates().cloned().collect();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.meowfficer.clone().unwrap_or(base);
        let response = place(&mut state, &request, &templates, ctx.clock.unix_seconds())?;
        doc.meowfficer = Some(state);
        Ok::<_, ()>(response)
    })?;
    Some(result.unwrap_or(Sc25031 {
        result: 1,
        time: 0,
        commander_level: 0,
        commander_exp: 0,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::document::Meowfficer;

    #[test]
    fn placement_validates_and_settles_experience() {
        let mut state = MeowfficerState::default();
        state.commanders.insert(
            1,
            Meowfficer {
                template_id: 10,
                level: 1,
                ..Default::default()
            },
        );
        let templates = [CommanderTemplate {
            id: 10,
            rarity: 3,
            skill_id: 0,
        }];
        let request = Cs25030 {
            slotidx: 1,
            commander_id: 1,
        };
        assert!(
            place(
                &mut state,
                &Cs25030 {
                    slotidx: 2,
                    ..request.clone()
                },
                &templates,
                100,
            )
            .is_err()
        );
        assert_eq!(
            place(&mut state, &request, &templates, 100).unwrap().time,
            100
        );
        assert!(place(&mut state, &request, &templates, 100).is_err());
        settle(&mut state, &templates, 6129);
        let response = meowfficer::home_response(0, state.home.as_ref());
        let slot = &response.slots[0];
        assert_eq!(
            (
                slot.commander_level,
                slot.commander_exp,
                slot.cache_exp,
                slot.exp_time
            ),
            (Some(2), Some(0), 100, 6100)
        );
        let mut state: MeowfficerState =
            serde_json::from_value(serde_json::to_value(&state).unwrap()).unwrap();
        settle(&mut state, &templates, 6160);
        assert_eq!(state.commanders[&1].exp, 1);
        assert_eq!(state.home.as_ref().unwrap().slots[0].cache_exp, 101);
        let removed = place(
            &mut state,
            &Cs25030 {
                slotidx: 1,
                commander_id: 0,
            },
            &templates,
            7300,
        )
        .unwrap();
        assert_eq!((removed.commander_level, removed.commander_exp), (2, 20));
        assert_eq!(state.home.unwrap().slots[0].commander_id, 0);
    }
}
