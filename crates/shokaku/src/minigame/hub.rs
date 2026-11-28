use crate::{
    minigame::arcade::{HubProgress, MiniGameState},
    player::gamedata::GameData,
};

pub fn refresh(state: &mut MiniGameState, data: &GameData, day: u64) -> Result<(), ()> {
    let elapsed = state.hub_day.map_or(0, |old| day.saturating_sub(old));
    for (&id, config) in data.mini_game_hubs() {
        let reborn = config
            .get("reborn_times")
            .and_then(|v| v.as_u64())
            .and_then(|v| u32::try_from(v).ok())
            .ok_or(())?;
        let need = config
            .get("reward_need")
            .and_then(|v| v.as_u64())
            .and_then(|v| u32::try_from(v).ok())
            .ok_or(())?;
        if id == 0 || (state.hubs.len() >= 512 && !state.hubs.contains_key(&id)) {
            return Err(());
        }
        match state.hubs.entry(id) {
            std::collections::btree_map::Entry::Occupied(mut entry) => {
                replenish(entry.get_mut(), reborn, need, elapsed);
            }
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(HubProgress {
                    available_cnt: reborn.min(need),
                    ..Default::default()
                });
            }
        }
    }
    state.hub_day = Some(state.hub_day.unwrap_or(day).max(day));
    Ok(())
}

fn replenish(progress: &mut HubProgress, reborn: u32, need: u32, elapsed: u64) {
    if elapsed > 0 {
        let limit = need.saturating_sub(progress.used_cnt);
        let added = u64::from(reborn)
            .saturating_mul(elapsed)
            .min(u64::from(u32::MAX)) as u32;
        progress.available_cnt = progress.available_cnt.saturating_add(added).min(limit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replenishment_never_exceeds_remaining_reward_goal() {
        let mut progress = HubProgress {
            used_cnt: 1,
            ..Default::default()
        };
        replenish(&mut progress, 5, 2, 1);
        assert_eq!(progress.available_cnt, 1);
        progress.used_cnt = 2;
        replenish(&mut progress, 5, 2, 1);
        assert_eq!(progress.available_cnt, 0);
    }

    #[test]
    fn daily_replenishment_accumulates_to_remaining_reward_goal() {
        let mut progress = HubProgress {
            available_cnt: 1,
            used_cnt: 3,
            ..Default::default()
        };
        replenish(&mut progress, 2, 7, 0);
        assert_eq!(progress.available_cnt, 1);
        replenish(&mut progress, 2, 7, 1);
        assert_eq!(progress.available_cnt, 3);
        replenish(&mut progress, 2, 7, 100);
        assert_eq!(progress.available_cnt, 4);
    }
}
