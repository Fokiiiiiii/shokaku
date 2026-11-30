use crate::{
    meowfficer::build::initial_state,
    meowfficer::overview::COMMANDER_HOME_NUMBER,
    network::router::{Commander, Ctx},
    player::document::{MeowfficerHome, MeowfficerHomeSlot, MeowfficerState},
    proto::{Cs25032, Cs25036, Sc25001, Sc25033},
};
use prost::Message;

pub(crate) fn home(state: &mut MeowfficerState) -> &mut MeowfficerHome {
    state.home.get_or_insert_with(|| MeowfficerHome {
        level: 1,
        slots: (1..=COMMANDER_HOME_NUMBER as u32)
            .map(|id| MeowfficerHomeSlot {
                id,
                style: 1,
                op_flag: 7,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    })
}

fn change_style(state: &mut MeowfficerState, slot: u32, style: u32) -> bool {
    let home = home(state);
    let max_style = if home.level >= 10 {
        3
    } else if home.level >= 2 {
        2
    } else {
        1
    };
    if style == 0 || style > max_style {
        return false;
    }
    let Some(target) = home.slots.iter_mut().find(|s| s.id == slot) else {
        return false;
    };
    if target.style == style {
        return false;
    }
    target.style = style;
    true
}

pub fn style_route(ctx: &Ctx<'_>, commander: Commander, request: Cs25032) -> Option<Sc25033> {
    let base = initial_state(Sc25001::decode(ctx.snapshot?.payload(25001)?).ok()?);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.meowfficer.clone().unwrap_or(base);
        if !change_style(&mut state, request.slotidx, request.styleidx) {
            return Err(());
        }
        doc.meowfficer = Some(state);
        Ok::<_, ()>(())
    })?;
    Some(Sc25033 {
        result: u32::from(result.is_err()),
    })
}

pub fn scene_route(ctx: &Ctx<'_>, commander: Commander, request: Option<Cs25036>) {
    let Some(request) = request else {
        return;
    };
    if request.is_open > 1 {
        return;
    }
    let Some(snapshot) = ctx.snapshot else {
        return;
    };
    let Some(base) = snapshot
        .payload(25001)
        .and_then(|p| Sc25001::decode(p).ok())
        .map(initial_state)
    else {
        return;
    };
    let Some(store) = ctx.player_state else {
        return;
    };
    let templates: Vec<_> = ctx
        .gamedata
        .into_iter()
        .flat_map(|data| data.commander_templates())
        .cloned()
        .collect();
    let now = ctx.clock.unix_seconds();
    let _ = store.write(Some(commander.0), |doc| {
        let mut state = doc.meowfficer.clone().unwrap_or(base);
        if request.is_open == 0
            && let Some(home) = state.home.as_mut()
        {
            home.scene_open = false;
        }
        crate::meowfficer::placement::settle(&mut state, &templates, now);
        let home = home(&mut state);
        home.scene_open = request.is_open == 0;
        if home.scene_open {
            for slot in &mut home.slots {
                slot.cache_exp = 0;
            }
        }
        doc.meowfficer = Some(state);
        Ok::<_, ()>(())
    });
}

pub fn disconnect_scene(
    state: &crate::player::state::PlayerState,
    commander: u32,
    data: Option<&crate::player::gamedata::GameData>,
    now: u32,
) {
    let templates: Vec<_> = data
        .into_iter()
        .flat_map(|data| data.commander_templates())
        .cloned()
        .collect();
    let _ = state.write(Some(commander), |document| {
        let Some(mut meowfficer) = document.meowfficer.clone() else {
            return Err(());
        };
        if !settle_and_close(&mut meowfficer, &templates, now) {
            return Err(());
        }
        document.meowfficer = Some(meowfficer);
        Ok::<_, ()>(())
    });
}

fn settle_and_close(
    meowfficer: &mut MeowfficerState,
    templates: &[crate::player::gamedata::CommanderTemplate],
    now: u32,
) -> bool {
    if !meowfficer.home.as_ref().is_some_and(|home| home.scene_open) {
        return false;
    }
    crate::meowfficer::placement::settle(meowfficer, templates, now);
    if let Some(home) = meowfficer.home.as_mut() {
        home.scene_open = false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn style_unlocks_follow_home_level() {
        let mut state = MeowfficerState::default();
        assert!(!change_style(&mut state, 1, 2));
        home(&mut state).level = 2;
        assert!(change_style(&mut state, 1, 2));
        assert!(!change_style(&mut state, 1, 2));
        assert!(!change_style(&mut state, 9, 1));
        assert!(!change_style(&mut state, 1, 3));
        home(&mut state).level = 10;
        assert!(change_style(&mut state, 1, 3));
    }
}
