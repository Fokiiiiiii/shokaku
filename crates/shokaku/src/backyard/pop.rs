use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::PlayerDocument,
    proto,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const POP_TIME_SECONDS: u32 = 1800;
const POP_CHANCE_PER_MILLE: u32 = 500;
const COIN_MIN: u32 = 1;
const COIN_MAX: u32 = 3;
const INTIMACY_MIN: u32 = 1;
const INTIMACY_MAX: u32 = 2;
const MAX_CATCHUP_INTERVALS: u32 = 17_520;
const MAX_TRACKED_SHIPS: usize = 12;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackyardPopState {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub last_tick: BTreeMap<u32, u32>,
}

impl BackyardPopState {
    pub fn valid(&self) -> bool {
        self.last_tick.len() <= MAX_TRACKED_SHIPS
            && self
                .last_tick
                .iter()
                .all(|(ship_id, time)| *ship_id != 0 && *time != 0)
    }
}

pub struct PopEvents;
impl Packet for PopEvents {
    const REQUEST: u16 = 19009;
    const RESPONSE: u16 = 19010;
    type Request = proto::Cs19009;
    type Response = proto::Sc19010;
}

#[derive(Clone, Copy)]
struct Rules {
    interval: u32,
    coin_chance: u32,
    coin_min: u32,
    coin_max: u32,
    intimacy_chance: u32,
    intimacy_min: u32,
    intimacy_max: u32,
}

impl Rules {
    fn from_ctx(ctx: &Ctx<'_>) -> Self {
        let setting = |key: &str, fallback: u32| {
            ctx.gamedata
                .and_then(|data| data.gameset(key))
                .and_then(|entry| u32::try_from(entry.key_value).ok())
                .filter(|value| *value > 0)
                .unwrap_or(fallback)
        };
        Self {
            interval: setting("dorm_pop_time", POP_TIME_SECONDS),
            coin_chance: setting("dorm_dorm_pop_rant", POP_CHANCE_PER_MILLE).min(1000),
            coin_min: setting("dorm_dorm_pop_min", COIN_MIN),
            coin_max: setting("dorm_dorm_pop_max", COIN_MAX),
            intimacy_chance: setting("dorm_intimacy_pop_rant", POP_CHANCE_PER_MILLE).min(1000),
            intimacy_min: setting("dorm_intimacy_pop_min", INTIMACY_MIN),
            intimacy_max: setting("dorm_intimacy_pop_max", INTIMACY_MAX),
        }
    }
}

fn advance<R: FnMut(u32, u32, u32) -> u32>(
    dorm: &mut proto::Sc19001,
    state: &mut BackyardPopState,
    now: u32,
    rules: Rules,
    mut random: R,
) -> Vec<proto::PopInfo> {
    let mut result = Vec::new();
    let interval = rules.interval.max(1);
    for ship in &mut dorm.ship_list {
        let last = state.last_tick.entry(ship.id).or_insert(now);
        if now < *last {
            *last = now;
        }
        let intervals = now.saturating_sub(*last) / interval;
        let rolls = intervals.min(MAX_CATCHUP_INTERVALS);
        for tick in 0..rolls {
            let index = last.saturating_add((tick + 1).saturating_mul(interval));
            if random(ship.id, index, 0) % 1000 < rules.coin_chance {
                let width = rules
                    .coin_max
                    .saturating_sub(rules.coin_min)
                    .saturating_add(1)
                    .max(1);
                ship.pop_icon = ship.pop_icon.saturating_add(
                    rules
                        .coin_min
                        .saturating_add(random(ship.id, index, 1) % width),
                );
            }
            if random(ship.id, index, 2) % 1000 < rules.intimacy_chance {
                let width = rules
                    .intimacy_max
                    .saturating_sub(rules.intimacy_min)
                    .saturating_add(1)
                    .max(1);
                ship.pop_intimacy = ship.pop_intimacy.saturating_add(
                    rules
                        .intimacy_min
                        .saturating_add(random(ship.id, index, 3) % width),
                );
            }
        }
        *last = last.saturating_add(rolls.saturating_mul(interval));
        if ship.pop_icon > 0 || ship.pop_intimacy > 0 {
            result.push(proto::PopInfo {
                id: ship.id,
                intimacy: ship.pop_intimacy,
                dorm_icon: ship.pop_icon,
            });
        }
    }
    result
}

fn read_dorm(ctx: &Ctx<'_>, doc: &PlayerDocument) -> Option<proto::Sc19001> {
    if let Some(state) = &doc.backyard {
        if !state.valid() {
            return None;
        }
        proto::Sc19001::decode(state.snapshot.as_slice()).ok()
    } else {
        proto::Sc19001::decode(ctx.snapshot?.payload(19001)?).ok()
    }
}

pub(super) fn seed_ticks(doc: &mut PlayerDocument, dorm: &proto::Sc19001, now: u32) {
    if dorm.ship_list.len() > MAX_TRACKED_SHIPS {
        return;
    }
    if dorm.ship_list.is_empty() && doc.backyard_pop.is_none() {
        return;
    }
    let progress = doc.backyard_pop.get_or_insert_with(Default::default);
    progress
        .last_tick
        .retain(|id, _| dorm.ship_list.iter().any(|ship| ship.id == *id));
    for ship in &dorm.ship_list {
        progress.last_tick.entry(ship.id).or_insert(now);
    }
}

pub fn seed_for_login(ctx: &Ctx<'_>, account: u32) -> Option<()> {
    let store = ctx.player_state?;
    let now = ctx.clock.unix_seconds().max(1);
    let needs_seed = store.read(Some(account), |doc| {
        read_dorm(ctx, doc).is_some_and(|dorm| {
            dorm.ship_list.iter().any(|ship| {
                doc.backyard_pop
                    .as_ref()
                    .is_none_or(|progress| !progress.last_tick.contains_key(&ship.id))
            })
        })
    })?;
    if needs_seed {
        store
            .write(Some(account), |doc| {
                let dorm = read_dorm(ctx, doc).ok_or(())?;
                seed_ticks(doc, &dorm, now);
                Ok::<_, ()>(())
            })?
            .ok()?;
    }
    Some(())
}

fn random_value(ship_id: u32, tick: u32, lane: u32) -> u32 {
    let mut bytes = [0; 4];
    if getrandom::fill(&mut bytes).is_ok() {
        return u32::from_le_bytes(bytes);
    }
    let mut value = u64::from(ship_id) << 32 | u64::from(tick);
    value ^= u64::from(lane).wrapping_mul(0x9e3779b97f4a7c15);
    value = value.wrapping_add(0x9e3779b97f4a7c15);
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
    (value ^ (value >> 31)) as u32
}

pub fn route(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19009,
) -> Option<proto::Sc19010> {
    if request.r#type != 0 {
        return None;
    }
    let now = ctx.clock.unix_seconds().max(1);
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        let Some(mut dorm) = read_dorm(ctx, doc) else {
            return Err(());
        };
        if dorm.ship_list.len() > MAX_TRACKED_SHIPS {
            return Err(());
        }
        let mut progress = doc.backyard_pop.take().unwrap_or_default();
        if !progress.valid() {
            return Err(());
        }
        progress
            .last_tick
            .retain(|ship_id, _| dorm.ship_list.iter().any(|ship| ship.id == *ship_id));
        let pops = advance(
            &mut dorm,
            &mut progress,
            now,
            Rules::from_ctx(ctx),
            random_value,
        );
        doc.backyard = Some(crate::backyard::dorm_state::BackyardState {
            snapshot: dorm.encode_to_vec(),
            ship_intimacy: doc
                .backyard
                .as_ref()
                .map(|state| state.ship_intimacy.clone())
                .unwrap_or_default(),
        });
        doc.backyard_pop = Some(progress);
        Ok(pops)
    });
    Some(proto::Sc19010 {
        pop_list: result?.ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dorm() -> proto::Sc19001 {
        proto::Sc19001 {
            lv: 1,
            food: 0,
            food_max_increase: 0,
            food_max_increase_count: 0,
            ship_list: vec![proto::ShipinfoInDorm {
                id: 7,
                floor: 1,
                pop_icon: 0,
                pop_intimacy: 0,
                tid: 7,
                skin_id: 0,
            }],
            furniture_id_list: Vec::new(),
            floor_num: 1,
            exp_pos: 1,
            furniture_put_list: Vec::new(),
            next_timestamp: 0,
            load_exp: 0,
            load_food: 0,
            load_time: 0,
            name: String::new(),
        }
    }

    #[test]
    fn elapsed_pop_intervals_are_randomized_and_persisted() {
        let mut dorm = dorm();
        let mut state = BackyardPopState {
            last_tick: BTreeMap::from([(7, 1)]),
        };
        let rules = Rules {
            interval: 10,
            coin_chance: 1000,
            coin_min: 2,
            coin_max: 2,
            intimacy_chance: 0,
            intimacy_min: 1,
            intimacy_max: 1,
        };
        let pops = advance(&mut dorm, &mut state, 31, rules, |_, _, _| 0);
        assert_eq!(
            pops,
            vec![proto::PopInfo {
                id: 7,
                intimacy: 0,
                dorm_icon: 6
            }]
        );
        assert_eq!(state.last_tick.get(&7), Some(&31));
        let repeated = advance(&mut dorm, &mut state, 31, rules, |_, _, _| u32::MAX);
        assert_eq!(repeated, pops);
        assert_eq!(dorm.ship_list[0].pop_icon, 6);
    }

    #[test]
    fn random_rolls_respect_probability_and_configured_range() {
        let mut dorm = dorm();
        let mut state = BackyardPopState {
            last_tick: BTreeMap::from([(7, 1)]),
        };
        let rules = Rules {
            interval: 10,
            coin_chance: 500,
            coin_min: 1,
            coin_max: 3,
            intimacy_chance: 0,
            intimacy_min: 1,
            intimacy_max: 1,
        };
        let pops = advance(&mut dorm, &mut state, 11, rules, |_, _, lane| {
            if lane == 0 { 999 } else { 0 }
        });
        assert!(pops.is_empty());
    }
}
