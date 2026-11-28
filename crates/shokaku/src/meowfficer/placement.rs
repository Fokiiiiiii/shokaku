use crate::{
    meowfficer::overview::{self as meowfficer, COMMANDER_HOME_NUMBER},
    network::router::{Commander, Ctx},
    player::document::MeowfficerState,
    player::gamedata::CommanderTemplate,
    proto::{Cs25030, Sc25031},
};

const EXP_PER_HOUR: u32 = 60;
pub(crate) const LEVEL_EXP: [[u32; 30]; 3] = [
    [
        100, 200, 300, 400, 500, 600, 800, 1100, 1500, 2000, 2600, 3400, 4400, 5600, 7000, 8600,
        10500, 12700, 15200, 18000, 21100, 24600, 28500, 32800, 37500, 42600, 48300, 54600, 61500,
        0,
    ],
    [
        100, 200, 300, 400, 600, 900, 1300, 1800, 2400, 3200, 4200, 5400, 6800, 8400, 10300, 12500,
        15000, 17800, 20900, 24400, 28300, 32600, 37300, 42600, 48500, 55000, 62100, 70000, 78700,
        0,
    ],
    [
        100, 200, 400, 700, 1100, 1600, 2300, 3200, 4300, 5600, 7100, 8900, 11000, 13400, 16100,
        19100, 22500, 26300, 30500, 35100, 40100, 45700, 51900, 58700, 66100, 74100, 82900, 92500,
        102900, 0,
    ],
];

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
    let mut level = 0;
    let mut exp = 0;
    if old != 0 {
        let slot = &state.home.as_ref().ok_or(())?.slots[index];
        let elapsed = now.saturating_sub(slot.exp_time);
        let gained = u64::from(elapsed) * u64::from(EXP_PER_HOUR) / 3600;
        let cat = state.commanders.get_mut(&old).ok_or(())?;
        let rarity = templates
            .iter()
            .find(|t| t.id == cat.template_id)
            .ok_or(())?
            .rarity;
        let table = LEVEL_EXP
            .get(rarity.checked_sub(3).ok_or(())? as usize)
            .ok_or(())?;
        if !(1..=30).contains(&cat.level) {
            return Err(());
        }
        if cat.level < 30 {
            cat.exp = cat
                .exp
                .saturating_add(gained.min(u64::from(u32::MAX)) as u32);
            while cat.level < 30 && cat.exp >= table[(cat.level - 1) as usize] {
                cat.exp -= table[(cat.level - 1) as usize];
                cat.level += 1;
            }
        }
        level = cat.level;
        exp = cat.exp;
    }
    let slot = &mut state.home.as_mut().ok_or(())?.slots[index];
    slot.commander_id = request.commander_id;
    slot.exp_time = now;
    slot.commander_level = None;
    slot.commander_exp = None;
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
