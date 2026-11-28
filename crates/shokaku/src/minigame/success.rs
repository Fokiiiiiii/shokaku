use crate::{
    minigame::arcade::MiniGameState,
    network::router::{Commander, Ctx},
    proto::{Cs26103, Sc26104},
};

const MAX_HUBS: usize = 512;
pub const BOAT_AD_HUB: u32 = 58;

fn record(state: &mut MiniGameState, hub_id: u32, args: &[u32]) -> Result<(), ()> {
    let [score, plays, seconds] = args else {
        return Err(());
    };
    if hub_id == 0
        || *plays == 0
        || (state.success_data.len() >= MAX_HUBS && !state.success_data.contains_key(&hub_id))
    {
        return Err(());
    }
    state
        .success_data
        .insert(hub_id, [*score, *plays, *seconds]);
    Ok(())
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, request: &Cs26103) -> Option<Sc26104> {
    if !ctx
        .gamedata
        .is_some_and(|data| data.mini_game_hub(request.hubid).is_some())
    {
        return Some(Sc26104 {
            result: 1,
            ..Default::default()
        });
    }
    if request.hubid != BOAT_AD_HUB {
        return Some(Sc26104 {
            result: 0,
            ..Default::default()
        });
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        record(
            doc.mini_games.get_or_insert_with(MiniGameState::default),
            request.hubid,
            &request.args1,
        )
    })?;
    Some(Sc26104 {
        result: u32::from(result.is_err()),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn success_data_retains_zero_score_and_round_trips() {
        let mut state = MiniGameState::default();
        record(&mut state, BOAT_AD_HUB, &[0, 1, 30]).unwrap();
        assert!(record(&mut state, BOAT_AD_HUB, &[2, 0, 30]).is_err());
        assert!(record(&mut state, 0, &[2, 1, 30]).is_err());
        assert!(record(&mut state, BOAT_AD_HUB, &[2, 1]).is_err());
        let restored: MiniGameState =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        assert!(crate::minigame::arcade::valid_state(&restored));
        assert_eq!(restored.success_data[&BOAT_AD_HUB], [0, 1, 30]);
    }
}
