use crate::{
    player::{document::PlayerDocument, gamedata::GameData},
    wire::WireMessage,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Stats {
    level: u32,
    values: [u64; 6],
}
#[derive(Clone, Copy)]
pub(crate) struct Counters {
    gm: Option<u32>,
    values: [u64; 6],
}

impl Stats {
    pub(super) fn scalar(&self, tag: u32) -> Option<u64> {
        if tag == 3 {
            return Some(self.level.into());
        }
        [4, 6, 7, 14, 15, 24]
            .iter()
            .position(|t| *t == tag)
            .map(|i| self.values[i])
    }
}
impl PlayerDocument {
    pub(crate) fn commander_level_exp(&self, data: Option<&GameData>) -> Option<(u32, u32)> {
        let s = self.commander_stats.as_ref()?;
        let mut level = s.level;
        let mut xp = s.values[0];
        if self
            .battle_packets
            .as_ref()
            .is_some_and(|b| b.world_player_exp != 0 || b.cooperative_progress.counters().1 != 0)
        {
            while let Some(n) = data
                .and_then(|d| d.user_level_exp(level))
                .filter(|n| *n != 0 && *n <= xp)
            {
                xp -= n;
                let Some(next) = level.checked_add(1) else {
                    break;
                };
                level = next;
            }
        }
        Some((level, xp.min(u32::MAX.into()) as u32))
    }
    /// The commander level that battles and the GM console have reached, if
    /// either has moved it from the level in the login snapshot.
    pub fn commander_level(&self, data: Option<&GameData>) -> Option<u32> {
        self.commander_progress(data).map(|(level, _)| level)
    }

    pub(crate) fn commander_progress(&self, data: Option<&GameData>) -> Option<(u32, u32)> {
        self.commander_level_exp(data)
            .or_else(|| Some((self.gm.as_ref()?.commander_level?, 0)))
    }

    pub(crate) fn set_commander_level(&mut self, level: u32) {
        self.gm.get_or_insert_with(Default::default).commander_level = Some(level);
        if let Some(stats) = &mut self.commander_stats {
            stats.level = level;
            stats.values[0] = 0;
        }
    }

    pub(crate) fn counters(&self) -> Counters {
        let (mut xp, mut battles, mut wins) = (0, 0, 0);
        if let Some(b) = &self.battle_packets {
            let (gain, attempts, victories) = b.cooperative_progress.counters();
            xp = u64::from(gain) + u64::from(b.world_player_exp);
            battles = attempts.into();
            wins = victories.into();
        }
        let (pvp, pvp_wins) = self
            .exercise_npc
            .as_ref()
            .map(|s| s.counters())
            .unwrap_or_default();
        Counters {
            gm: self.gm.as_ref().and_then(|s| s.commander_level),
            values: [
                xp,
                battles,
                wins,
                pvp.into(),
                pvp_wins.into(),
                self.charge_state
                    .as_ref()
                    .map_or(0, |s| s.ming_shi_exp_added.into()),
            ],
        }
    }
    pub(crate) fn import_stats(&mut self, bytes: &[u8]) -> Option<()> {
        let p = WireMessage::parse(bytes)?;
        let counters = self.counters();
        let mut values = [0; 6];
        for (i, tag) in [4, 6, 7, 14, 15, 24].into_iter().enumerate() {
            let initial = if i == 0 && counters.gm.is_some() {
                0
            } else {
                p.last_varint(tag)?
            };
            values[i] = initial.saturating_add(counters.values[i]);
            if matches!(i, 1 | 2) {
                values[i] = values[i].min(u32::MAX.into());
            }
        }
        self.commander_stats = Some(Stats {
            level: counters.gm.or_else(|| p.last_varint(3)?.try_into().ok())?,
            values,
        });
        Some(())
    }
    pub(crate) fn update_stats(&mut self, before: Counters) {
        let after = self.counters();
        let Some(s) = &mut self.commander_stats else {
            return;
        };
        for i in 0..6 {
            if after.values[i] >= before.values[i] {
                s.values[i] = s.values[i].saturating_add(after.values[i] - before.values[i]);
            } else {
                s.values[i] = s.values[i].saturating_sub(before.values[i] - after.values[i]);
            }
            if matches!(i, 1 | 2) {
                s.values[i] = s.values[i].min(u32::MAX.into());
            }
        }
        if after.gm != before.gm
            && let Some(level) = after.gm
        {
            s.level = level;
            s.values[0] = after.values[0].saturating_sub(before.values[0]);
        }
    }
}
