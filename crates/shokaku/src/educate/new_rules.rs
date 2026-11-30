use crate::{player::gamedata::GameData, proto};
use serde_json::Value;

pub(super) fn u32_value(value: &Value) -> Option<u32> {
    value
        .as_u64()
        .and_then(|value| value.try_into().ok())
        .or_else(|| value.as_str()?.parse().ok())
}

pub(super) fn field(row: &Value, key: &str) -> Option<u32> {
    u32_value(row.get(key)?)
}

fn round_rows<'a>(data: &'a GameData, tb: &proto::Tbinfo) -> impl Iterator<Item = &'a Value> {
    let (id, difficulty) = (tb.id, tb.difficulty);
    data.child2_round.values().filter(move |row| {
        field(row, "character") == Some(id) && field(row, "is_hard_mode") == Some(difficulty)
    })
}

pub(super) fn last_round(data: Option<&GameData>, tb: &proto::Tbinfo) -> u32 {
    data.and_then(|data| {
        round_rows(data, tb)
            .filter(|row| field(row, "round_type") == Some(1))
            .filter_map(|row| field(row, "round"))
            .max()
    })
    .unwrap_or(20)
}

pub(super) fn has_endless(data: Option<&GameData>, tb: &proto::Tbinfo) -> bool {
    data.is_some_and(|data| round_rows(data, tb).any(|row| field(row, "round_type") == Some(2)))
}

pub(super) fn round<'a>(data: &'a GameData, tb: &proto::Tbinfo) -> Option<&'a Value> {
    let number = tb.round.round;
    let last = last_round(Some(data), tb);
    if number <= last {
        round_rows(data, tb)
            .find(|row| field(row, "round_type") == Some(1) && field(row, "round") == Some(number))
    } else {
        let mut cycles: Vec<_> = round_rows(data, tb)
            .filter(|row| field(row, "round_type") == Some(2))
            .collect();
        cycles.sort_unstable_by_key(|row| field(row, "id"));
        (!cycles.is_empty()).then(|| cycles[(number - last - 1) as usize % cycles.len()])
    }
}

pub(super) fn attr_sum(tb: &proto::Tbinfo) -> u64 {
    let ids = if tb.id == 1 { 101..=104 } else { 301..=304 };
    tb.res
        .attrs
        .iter()
        .filter(|v| ids.contains(&v.key))
        .map(|v| u64::from(v.value))
        .sum()
}

fn count(values: &[proto::Kvdata], id: u32) -> u64 {
    values
        .iter()
        .find(|v| v.key == id)
        .map_or(0, |v| u64::from(v.value))
}

pub(super) fn own(tb: &proto::Tbinfo, kind: u32, id: u32) -> u64 {
    match kind {
        1 => count(&tb.res.attrs, id),
        2 => count(&tb.res.resource, id),
        4 => u64::from(tb.benefit.actives.iter().any(|active| active.id == id)),
        _ => 0,
    }
}

pub(super) fn matches(data: &GameData, tb: &proto::Tbinfo, value: &Value) -> bool {
    if let Some(id) = u32_value(value) {
        let Some(row) = data.child2_condition.get(&id) else {
            return false;
        };
        let p = &row["param"];
        let compare = |actual: u64, op: usize, expected: usize| {
            let Some(expected) = p[expected].as_u64() else {
                return false;
            };
            match p[op].as_str() {
                Some(">=") => actual >= expected,
                Some("<=") => actual <= expected,
                Some(">") => actual > expected,
                Some("<") => actual < expected,
                Some("=" | "==") => actual == expected,
                Some("!=" | "~=") => actual != expected,
                _ => false,
            }
        };
        let id = |i: usize| u32_value(&p[i]).unwrap_or_default();
        return match field(row, "type") {
            Some(1 | 17) => compare(own(tb, id(0), id(1)), 2, 3),
            Some(2) => compare(attr_sum(tb), 0, 1),
            Some(3) => compare(count(&tb.site.event_counter, id(0)), 1, 2),
            Some(4) => compare(u64::from(tb.round.round), 0, 1),
            Some(5) => compare(
                p[0].as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(u32_value)
                    .map(|id| count(&tb.site.work_counter, id))
                    .sum(),
                1,
                2,
            ),
            Some(6) => super::new_map_and_interactions::random_below(10_000) < id(0),
            Some(10) => tb.fsm.cache[0].cache_site.first().is_some_and(|site| {
                let kind = match site.state.key {
                    2 => 1,
                    3 => 2,
                    1 => 3,
                    _ => return false,
                };
                p.as_array().into_iter().flatten().any(|pair| {
                    u32_value(&pair[0]) == Some(kind)
                        && u32_value(&pair[1]) == Some(site.state.value)
                })
            }),
            Some(12) => true,
            Some(16) => id(0) != 0 && tb.round.round.is_multiple_of(id(0)),
            Some(21) => compare(
                p[0].as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(u32_value)
                    .map(|id| own(tb, 4, id))
                    .sum(),
                1,
                2,
            ),
            _ => false,
        };
    }
    let Some(list) = value.as_array() else {
        return false;
    };
    match list.first().and_then(Value::as_str) {
        Some("&&") => list
            .get(1)
            .and_then(Value::as_array)
            .is_some_and(|items| items.iter().all(|v| matches(data, tb, v))),
        Some("||") => list
            .get(1)
            .and_then(Value::as_array)
            .is_some_and(|items| items.iter().any(|v| matches(data, tb, v))),
        _ => list.iter().all(|v| matches(data, tb, v)),
    }
}

pub(super) type Reward = (u32, u32, i32);

pub(super) fn triggered(data: Option<&GameData>, tb: &proto::Tbinfo, trigger: u32) -> Vec<Reward> {
    let Some(data) = data else { return Vec::new() };
    let mut rewards = Vec::new();
    for active in tb.benefit.actives.iter().filter(|v| v.is_pending == 0) {
        for row in super::new_map_and_interactions::buff_effects(data, active.id).filter(|row| {
            field(row, "trigger") == Some(trigger) && matches(data, tb, &row["condition"])
        }) {
            for effect in row["effect"].as_array().into_iter().flatten() {
                let value = &effect[1];
                match u32_value(&effect[0]) {
                    Some(1 | 2 | 6) => {
                        let (Some(kind), Some(id)) = (u32_value(&value[0]), u32_value(&value[1]))
                        else {
                            continue;
                        };
                        let amount = value[2].as_i64().or_else(|| {
                            let min = value[2][0].as_i64()?;
                            let max = value[2][1].as_i64()?;
                            let range =
                                u32::try_from(max.checked_sub(min)?.checked_add(1)?).ok()?;
                            (range > 0).then(|| {
                                min + i64::from(super::new_map_and_interactions::random_below(
                                    range,
                                ))
                            })
                        });
                        let Some(mut amount) = amount else { continue };
                        if u32_value(&effect[0]) == Some(6) {
                            let (Some(source_kind), Some(source)) =
                                (u32_value(&effect[2][0]), u32_value(&effect[2][1]))
                            else {
                                continue;
                            };
                            amount = (own(tb, source_kind, source) as i64).saturating_mul(amount)
                                / 10_000;
                        }
                        if let Ok(amount) = i32::try_from(amount)
                            && amount != 0
                        {
                            rewards.push((kind, id, amount));
                        }
                    }
                    Some(14) => {
                        let Some(id) = u32_value(value) else { continue };
                        if trigger == 17 && matches!(id, 38111811 | 38211811) {
                            let attribute = 301 + super::new_map_and_interactions::random_below(4);
                            let amount = if id == 38111811 { 150 } else { 300 };
                            rewards.push((1, attribute, amount));
                            continue;
                        }
                        let next = if id == active.id {
                            data.child2_benefit_list
                                .get(&id)
                                .and_then(|row| field(row, "next_level"))
                                .unwrap_or(0)
                        } else {
                            id
                        };
                        if next != 0 && data.child2_benefit_list.contains_key(&next) {
                            if id == active.id {
                                rewards.push((4, id, -1));
                            }
                            rewards.push((4, next, 1));
                        }
                    }
                    _ => (),
                }
            }
        }
    }
    rewards
}
