use crate::{
    network::router::{Commander, Ctx, Reply},
    player::document::{Meowfficer, MeowfficerState},
    proto::{Cs25016, Sc25001, Sc25017},
};
use prost::Message;

fn set_lock(state: &mut MeowfficerState, id: u32, flag: u32) -> Result<Meowfficer, ()> {
    let cat = state.commanders.get_mut(&id).ok_or(())?;
    if flag > 1 || cat.is_locked == flag {
        return Err(());
    }
    cat.is_locked = flag;
    Ok(cat.clone())
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: Cs25016) -> Option<Reply<Sc25017>> {
    let base = ctx.snapshot.and_then(|snapshot| {
        Sc25001::decode(snapshot.payload(25001)?)
            .ok()
            .map(crate::meowfficer::build::initial_state)
    });
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = doc.meowfficer.clone().or(base).ok_or(())?;
        let cat = set_lock(&mut state, request.commanderid, request.flag)?;
        doc.meowfficer = Some(state);
        Ok::<_, ()>(cat)
    })?;
    Some(match result {
        Ok(_) => Reply::from(Sc25017 { result: 0 }),
        Err(_) => Reply::from(Sc25017 { result: 1 }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_checks_ownership_value_and_existing_state() {
        let mut state = MeowfficerState::default();
        state.commanders.insert(
            7,
            Meowfficer {
                template_id: 1,
                ..Default::default()
            },
        );
        for (id, flag, valid) in [
            (9, 1, false),
            (7, 2, false),
            (7, 0, false),
            (7, 1, true),
            (7, 1, false),
            (7, 0, true),
        ] {
            assert_eq!(set_lock(&mut state, id, flag).is_ok(), valid);
        }
        assert_eq!(state.commanders[&7].is_locked, 0);
    }
}
