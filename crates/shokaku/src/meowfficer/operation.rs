use crate::{
    inventory::ledger::{Drop, DropKind, Inventory, Ledger},
    meowfficer::overview as meowfficer,
    network::router::{Commander, Ctx},
    player::document::MeowfficerState,
    player::gamedata::CommanderTemplate,
    proto::{Cs25028, Dropinfo, Sc25029},
};

const HOME_EXP: [u32; 14] = [
    120, 300, 540, 900, 1260, 1800, 2280, 3000, 3600, 4500, 5220, 6300, 7140, 8400,
];
const ACTION_EXP: [u32; 3] = [30, 10, 20];
const PLAY_ITEM: u32 = 20010;
const PLAY_ITEM_COUNTS: [u32; 3] = [1, 2, 3];

pub(crate) fn refresh(state: &mut MeowfficerState, now: u32, region: &str) {
    let day = crate::meowfficer::economy::day(now, region) + 1;
    let home = crate::meowfficer::home::home(state);
    let new_clean_day = home.op_days[0] != 0 && home.op_days[0] < day;
    for index in 0..3 {
        if home.op_days[index] < day {
            for slot in &mut home.slots {
                slot.op_flag |= 1 << index;
            }
            home.op_days[index] = day;
        }
    }
    if new_clean_day
        && home
            .slots
            .iter()
            .any(|slot| slot.commander_id != 0 && slot.op_flag & 1 != 0)
    {
        home.clean = home.clean.saturating_sub(1);
    }
}

fn operate(
    state: &mut MeowfficerState,
    inventory: &Inventory,
    ledger: &Ledger,
    templates: &[CommanderTemplate],
    kind: u32,
    now: u32,
    region: &str,
) -> Result<(Sc25029, Ledger), ()> {
    let index = kind.checked_sub(1).filter(|n| *n < 3).ok_or(())? as usize;
    refresh(state, now, region);
    crate::meowfficer::placement::settle(state, templates, now);
    let home = state.home.as_ref().ok_or(())?;
    if !(1..=15).contains(&home.level) {
        return Err(());
    }
    let home_level = home.level;
    let mask = 1 << index;
    let unlocked = home.level.div_ceil(2);
    let eligible: Vec<_> = home
        .slots
        .iter()
        .filter(|slot| slot.id <= unlocked && slot.commander_id != 0 && slot.op_flag & mask != 0)
        .filter_map(|slot| {
            let cat = state.commanders.get(&slot.commander_id)?;
            let last = match kind {
                1 => cat.home_clean_time,
                2 => cat.home_feed_time,
                _ => cat.home_play_time,
            }
            .unwrap_or(0);
            (last == 0
                || crate::meowfficer::economy::day(last, region)
                    < crate::meowfficer::economy::day(now, region))
            .then_some((slot.id, slot.commander_id))
        })
        .collect();
    if eligible.is_empty() {
        return Err(());
    }
    for &(_, id) in &eligible {
        let cat = state.commanders.get_mut(&id).ok_or(())?;
        match kind {
            1 => cat.home_clean_time = Some(now),
            2 => {
                cat.home_feed_time = Some(now);
                let rarity = templates
                    .iter()
                    .find(|t| t.id == cat.template_id)
                    .ok_or(())?
                    .rarity;
                (cat.level, cat.exp) = crate::meowfficer::upgrade::add_exp(
                    cat,
                    rarity,
                    ((home_level / 4) + 1).min(4) * 250,
                );
            }
            _ => cat.home_play_time = Some(now),
        }
    }
    let count = eligible.len() as u32;
    let home = state.home.as_mut().ok_or(())?;
    for (slot_id, _) in eligible {
        home.slots
            .iter_mut()
            .find(|s| s.id == slot_id)
            .ok_or(())?
            .op_flag &= !mask;
    }
    if kind == 1 {
        home.clean = home.clean.saturating_add(2);
    }
    home.exp = home.exp.saturating_add(ACTION_EXP[index] * count);
    while home.level < 15 && home.exp >= HOME_EXP[(home.level - 1) as usize] {
        home.exp -= HOME_EXP[(home.level - 1) as usize];
        home.level += 1;
    }
    let awards = if kind == 3 {
        vec![Dropinfo {
            r#type: 2,
            id: PLAY_ITEM,
            number: PLAY_ITEM_COUNTS[if home_level >= 14 {
                2
            } else if home_level >= 6 {
                1
            } else {
                0
            }] * count,
        }]
    } else {
        vec![]
    };
    let drops: Vec<_> = awards
        .iter()
        .map(|a| Drop {
            kind: DropKind::Item,
            id: a.id,
            count: u64::from(a.number),
        })
        .collect();
    let ledger = inventory.grant(ledger, &drops).map_err(|_| ())?;
    Ok((
        Sc25029 {
            result: 0,
            level: home.level,
            exp: home.exp,
            awards,
            op_time: now,
        },
        ledger,
    ))
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs25028) -> Option<Sc25029> {
    let base = meowfficer::state(ctx, commander)?;
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(snapshot.payload(11003)?, snapshot.payload(15001)?)?;
    let templates: Vec<_> = ctx.gamedata?.commander_templates().cloned().collect();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.meowfficer.clone().unwrap_or(base);
        let (response, ledger) = operate(
            &mut state,
            &inventory,
            &doc.inventory.clone().unwrap_or_default(),
            &templates,
            request.r#type,
            ctx.clock.unix_seconds(),
            &doc.region,
        )?;
        doc.meowfficer = Some(state);
        doc.inventory = Some(ledger);
        Ok::<_, ()>(response)
    })?;
    Some(result.unwrap_or(Sc25029 {
        result: 1,
        level: 0,
        exp: 0,
        awards: vec![],
        op_time: 0,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        player::document::Meowfficer,
        proto::{Sc11003, Sc15001},
    };
    use prost::Message;

    #[test]
    fn dirty_home_loses_one_clean_point_at_jp_day_change() {
        let mut state = MeowfficerState::default();
        let home = crate::meowfficer::home::home(&mut state);
        home.clean = 4;
        home.slots[0].commander_id = 7;
        refresh(&mut state, 53_999, "JP");
        assert_eq!(state.home.as_ref().unwrap().clean, 4);
        refresh(&mut state, 54_000, "JP");
        let mut state: MeowfficerState =
            serde_json::from_value(serde_json::to_value(&state).unwrap()).unwrap();
        refresh(&mut state, 54_001, "JP");
        assert_eq!(state.home.as_ref().unwrap().clean, 3);
        state.home.as_mut().unwrap().slots[0].commander_id = 0;
        refresh(&mut state, 140_400, "JP");
        assert_eq!(state.home.as_ref().unwrap().clean, 3);
    }

    #[test]
    fn operations_apply_daily_flags_experience_and_rewards() {
        let inventory = Inventory::from_login(
            &Sc11003::default().encode_to_vec(),
            &Sc15001::default().encode_to_vec(),
        )
        .unwrap();
        let mut state = MeowfficerState::default();
        state.commanders.insert(
            7,
            Meowfficer {
                template_id: 10,
                level: 1,
                ..Default::default()
            },
        );
        crate::meowfficer::home::home(&mut state).slots[0].commander_id = 7;
        let templates = [CommanderTemplate {
            id: 10,
            rarity: 3,
            skill_id: 0,
        }];
        let (feed, ledger) = operate(
            &mut state,
            &inventory,
            &Ledger::default(),
            &templates,
            2,
            54_000,
            "JP",
        )
        .unwrap();
        assert_eq!((feed.level, feed.exp), (1, 10));
        assert_eq!(
            (state.commanders[&7].level, state.commanders[&7].exp),
            (2, 150)
        );
        assert!(operate(&mut state, &inventory, &ledger, &templates, 2, 54_001, "JP").is_err());
        let (play, ledger) =
            operate(&mut state, &inventory, &ledger, &templates, 3, 54_001, "JP").unwrap();
        assert_eq!(play.awards[0].id, PLAY_ITEM);
        assert_eq!(
            inventory
                .effective(&ledger)
                .balance(DropKind::Item, PLAY_ITEM),
            1
        );
        assert!(
            operate(
                &mut state, &inventory, &ledger, &templates, 2, 140_400, "JP"
            )
            .is_ok()
        );
    }
}
