use super::operations::{number, parse_drop};
use crate::{player::gamedata::GameData, proto::Dropinfo};
use serde_json::Value;
use std::collections::BTreeMap;

const SKILL_BOOKS: [[u32; 2]; 3] = [[2, 16003], [2, 16013], [2, 16023]];
const CYCLE_2024: [&[[u32; 3]]; 7] = [
    &[],
    &[[8, 60025, 2]],
    &[[2, 17013, 2]],
    &[[8, 60025, 2]],
    &[[3, 3800, 1]],
    &[[8, 60025, 2]],
    &[[4, 501011, 1], [8, 60025, 1]],
];
const CYCLE_2025: [&[[u32; 3]]; 7] = [
    &[],
    &[[8, 60026, 2]],
    &[[2, 17013, 2]],
    &[[8, 60026, 2]],
    &[[3, 3800, 1]],
    &[[8, 60026, 2]],
    &[[4, 501011, 1], [8, 60026, 1]],
];
const CYCLE_2026: [&[[u32; 3]]; 7] = [
    &[],
    &[[8, 60027, 1]],
    &[[4, 502041, 1]],
    &[[8, 60027, 1]],
    &[[8, 60027, 2]],
    &[[8, 60027, 1]],
    &[[4, 502051, 1], [8, 60027, 2]],
];

pub(super) fn pictures(
    data: &GameData,
    activity: u32,
) -> Option<impl Iterator<Item = (u32, u32)> + '_> {
    let template = data.activity_template(activity)?;
    if template.get("type").and_then(number) != Some(43) {
        return None;
    }
    Some(
        template["config_data"]
            .as_array()?
            .iter()
            .filter_map(|row| Some((number(row.get(0)?)?, number(row.get(1)?)?))),
    )
}

pub(super) fn drops(data: &GameData, id: u32, seed: u64) -> Option<Vec<Dropinfo>> {
    if let Some(row) = data.world_config("coloring_awards", id) {
        return configured_drops(row, seed);
    }
    let (rows, first) = match id {
        901522..=901528 => (CYCLE_2024, 901522),
        904818..=904824 => (CYCLE_2025, 904818),
        908644..=908650 => (CYCLE_2026, 908644),
        _ => return None,
    };
    let mut drops = BTreeMap::new();
    for &[kind, id, count] in rows[(id - first) as usize] {
        add_drop(&mut drops, kind, id, count)?;
    }
    if id == first {
        draw(&mut drops, &SKILL_BOOKS, 2, seed)?;
    }
    Some(to_wire(drops))
}

fn configured_drops(row: &Value, seed: u64) -> Option<Vec<Dropinfo>> {
    let mut drops = BTreeMap::new();
    if let Some(fixed) = row.get("drops") {
        for entry in fixed.as_array()? {
            let drop = parse_drop(entry)?;
            add_drop(&mut drops, drop.r#type, drop.id, drop.number)?;
        }
    }
    if let Some(random) = row.get("random") {
        for (index, entry) in random.as_array()?.iter().enumerate() {
            let pool = entry["pool"]
                .as_array()?
                .iter()
                .map(|pair| Some([number(pair.get(0)?)?, number(pair.get(1)?)?]))
                .collect::<Option<Vec<_>>>()?;
            draw(
                &mut drops,
                &pool,
                number(&entry["count"])?,
                seed.wrapping_add(index as u64),
            )?;
        }
    }
    (!drops.is_empty()).then(|| to_wire(drops))
}

fn add_drop(drops: &mut BTreeMap<(u32, u32), u32>, kind: u32, id: u32, count: u32) -> Option<()> {
    let value = drops.entry((kind, id)).or_default();
    *value = value.checked_add(count)?;
    Some(())
}

fn draw(
    drops: &mut BTreeMap<(u32, u32), u32>,
    pool: &[[u32; 2]],
    count: u32,
    mut seed: u64,
) -> Option<()> {
    if count > 100 || pool.is_empty() {
        return None;
    }
    for _ in 0..count {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let [kind, id] = pool[((seed >> 32) % pool.len() as u64) as usize];
        add_drop(drops, kind, id, 1)?;
    }
    Some(())
}

fn to_wire(drops: BTreeMap<(u32, u32), u32>) -> Vec<Dropinfo> {
    drops
        .into_iter()
        .map(|((kind, id), number)| Dropinfo {
            r#type: kind,
            id,
            number,
        })
        .collect()
}
