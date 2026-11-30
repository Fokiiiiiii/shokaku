use super::active_activity::activity;
use crate::{
    network::router::{Commander, Ctx},
    proto,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

const TYPE_BOSS: u64 = 52;
const BOSS_HP_MAX: u32 = 10_000;
const BOSS_MILESTONES: [u32; 4] = [7500, 5000, 2500, 0];

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossMarks {
    marks: BTreeMap<u32, BossMark>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BossMark {
    boss_id: u32,
    times: [u32; 4],
}

impl BossMarks {
    pub fn valid(&self) -> bool {
        self.marks.len() <= 4096
            && self
                .marks
                .iter()
                .all(|(&id, mark)| id != 0 && mark.boss_id != 0)
    }

    fn update(&mut self, activity: u32, boss_id: u32, hp: u32, now: u32) -> (Vec<u32>, u32) {
        let mark = self.marks.entry(activity).or_insert(BossMark {
            boss_id,
            times: [0; 4],
        });
        if mark.boss_id != boss_id {
            *mark = BossMark {
                boss_id,
                times: [0; 4],
            };
        }
        for (index, threshold) in BOSS_MILESTONES.iter().enumerate() {
            if hp <= *threshold && mark.times[index] == 0 {
                mark.times[index] = now.max(1);
            }
        }
        (
            mark.times
                .iter()
                .copied()
                .take_while(|time| *time != 0)
                .collect(),
            mark.times[3],
        )
    }
}

fn boss_hp(hp: u32, damage: u64) -> u32 {
    if hp == 0 {
        return BOSS_HP_MAX;
    }
    ((u64::from(hp).saturating_sub(damage) * u64::from(BOSS_HP_MAX)) / u64::from(hp)) as u32
}

pub fn boss_page(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: proto::Cs26031,
) -> Option<proto::Sc26032> {
    let failure = || proto::Sc26032 {
        result: 1,
        boss_hp: 0,
        milestones: Vec::new(),
        death: 0,
    };
    let Some((TYPE_BOSS, _, template)) = activity(ctx, req.act_id) else {
        return Some(failure());
    };
    let data = ctx.gamedata?;
    let Some(config_id) = template
        .get("config_id")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
    else {
        return Some(failure());
    };
    let boss_id = data
        .world_config("activity_event_worldboss", config_id)
        .and_then(|v| v.get("boss_id"))
        .and_then(Value::as_array)
        .and_then(|v| v.first())
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok());
    let Some(boss_id) = boss_id else {
        return Some(failure());
    };
    let Some(hp) = data
        .world_config("extraenemy_template", boss_id)
        .and_then(|v| v.get("hp"))
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
    else {
        return Some(failure());
    };
    let infos = proto::Sc11200::decode(ctx.snapshot?.payload(11200)?).ok()?;
    let damage: u64 = infos
        .activity_list
        .iter()
        .filter(|info| {
            let Some(t) = data.world_config("activity_template", info.id) else {
                return false;
            };
            if !matches!(t.get("type").and_then(Value::as_u64), Some(74 | 174)) {
                return false;
            }
            t.get("config_id")
                .and_then(Value::as_u64)
                .and_then(|v| u32::try_from(v).ok())
                .and_then(|id| data.world_config("activity_event_pt", id))
                .and_then(|v| v.get("link_id"))
                .and_then(Value::as_u64)
                == Some(u64::from(req.act_id))
        })
        .map(|info| u64::from(info.data1.unwrap_or(0)))
        .sum();
    let rate = boss_hp(hp, damage);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        Ok::<_, ()>(
            doc.activity_boss_marks
                .get_or_insert_with(BossMarks::default)
                .update(req.act_id, boss_id, rate, ctx.clock.unix_seconds()),
        )
    })?;
    match result {
        Ok((milestones, death)) => Some(proto::Sc26032 {
            result: 0,
            boss_hp: rate,
            milestones,
            death,
        }),
        Err(_) => Some(failure()),
    }
}
#[cfg(test)]
mod boss_progress_tests {
    use super::*;

    #[test]
    fn boss_damage_and_milestones_persist_first_reached_time() {
        let mut marks = BossMarks::default();
        assert_eq!(boss_hp(100, 30), 7000);
        assert_eq!(marks.update(1, 2, 7000, 100), (vec![100], 0));
        assert_eq!(
            marks.update(1, 2, boss_hp(100, 100), 200),
            (vec![100, 200, 200, 200], 200)
        );
        let mut restored: BossMarks =
            serde_json::from_slice(&serde_json::to_vec(&marks).unwrap()).unwrap();
        assert_eq!(
            restored.update(1, 2, 0, 300),
            (vec![100, 200, 200, 200], 200)
        );
        assert_eq!(restored.update(1, 3, 10000, 400), (vec![], 0));
    }
}
