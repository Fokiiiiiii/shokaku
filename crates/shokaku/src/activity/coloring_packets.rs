use super::{coloring_award, operations};
use crate::{
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::document::PlayerDocument,
    proto::*,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColoringState {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub activities: BTreeMap<u32, ColoringActivity>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColoringActivity {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pictures: BTreeMap<u32, ColoringPicture>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColoringPicture {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub cells: BTreeMap<u32, BTreeMap<u32, u32>>,
    #[serde(default)]
    pub achieved: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rewards: Option<Vec<[u32; 3]>>,
}

pub fn valid(state: &ColoringState) -> bool {
    state.activities.len() <= 64
        && state.activities.values().all(|activity| {
            activity.pictures.len() <= 256
                && activity.pictures.values().all(|picture| {
                    picture
                        .rewards
                        .as_ref()
                        .is_none_or(|rewards| picture.achieved && rewards.len() <= 100)
                        && picture.cells.len() <= 256
                        && picture.cells.values().all(|columns| columns.len() <= 256)
                })
        })
}

fn paint(doc: &mut PlayerDocument, activity: u32, id: u32, cells: &[Cellsinfo]) -> bool {
    if cells.is_empty() || cells.len() > 4096 || saved_award(doc, activity, id).is_some() {
        return false;
    }
    let picture = doc
        .coloring
        .get_or_insert_with(ColoringState::default)
        .activities
        .entry(activity)
        .or_default()
        .pictures
        .entry(id)
        .or_default();
    for cell in cells {
        picture
            .cells
            .entry(cell.row)
            .or_default()
            .insert(cell.column, cell.color);
    }
    true
}

fn award_picture(
    doc: &mut PlayerDocument,
    activity: u32,
    id: u32,
    cells: &[serde_json::Value],
    drops: &[Dropinfo],
) -> Result<(), ()> {
    if saved_award(doc, activity, id).is_some() {
        return Err(());
    }
    let picture = doc
        .coloring
        .as_mut()
        .and_then(|state| state.activities.get_mut(&activity))
        .and_then(|activity| activity.pictures.get_mut(&id))
        .ok_or(())?;
    if cells.is_empty()
        || !cells.iter().all(|cell| {
            let (Some(row), Some(column), Some(color)) = (
                cell.get(0).and_then(operations::number),
                cell.get(1).and_then(operations::number),
                cell.get(2).and_then(operations::number),
            ) else {
                return false;
            };
            picture
                .cells
                .get(&row)
                .and_then(|columns| columns.get(&column))
                == Some(&color)
        })
    {
        return Err(());
    }
    picture.achieved = true;
    picture.rewards = Some(
        drops
            .iter()
            .map(|drop| [drop.r#type, drop.id, drop.number])
            .collect(),
    );
    Ok(())
}

fn saved_award(doc: &PlayerDocument, activity: u32, id: u32) -> Option<Vec<Dropinfo>> {
    if let Some(drops) = doc
        .coloring
        .as_ref()
        .and_then(|state| state.activities.get(&activity))
        .and_then(|activity| activity.pictures.get(&id))
        .and_then(|picture| picture.rewards.as_ref())
    {
        return Some(
            drops
                .iter()
                .map(|&[kind, id, number]| Dropinfo {
                    r#type: kind,
                    id,
                    number,
                })
                .collect(),
        );
    }
    let legacy_key = (u64::from(activity) << 32) | u64::from(id);
    doc.coloring_awards.contains(&legacy_key).then(|| {
        vec![Dropinfo {
            r#type: 1,
            id: 1,
            number: 1000,
        }]
    })
}

pub struct Achieve;
impl Packet for Achieve {
    const REQUEST: u16 = 26002;
    const RESPONSE: u16 = 26003;
    type Request = Cs26002;
    type Response = Sc26003;
}

pub struct Cell;
impl Packet for Cell {
    const REQUEST: u16 = 26004;
    const RESPONSE: u16 = 26005;
    type Request = Cs26004;
    type Response = Sc26005;
}

pub struct Clear;
impl Packet for Clear {
    const REQUEST: u16 = 26006;
    const RESPONSE: u16 = 26007;
    type Request = Cs26006;
    type Response = Sc26007;
}

pub fn achieve(ctx: &Ctx<'_>, commander: Commander, req: Cs26002) -> Option<Reply<Sc26003>> {
    let failed = || {
        Sc26003 {
            result: 1,
            ..Default::default()
        }
        .into()
    };
    let data = ctx.gamedata?;
    let Some((_, award)) = coloring_award::pictures(data, req.act_id)
        .and_then(|mut pictures| pictures.find(|&(id, award)| id == req.id && award > 0))
    else {
        return Some(failed());
    };
    let Some(cells) = data
        .world_config("activity_coloring_template", req.id)
        .filter(|picture| picture.get("blank").and_then(operations::number) != Some(1))
        .and_then(|picture| picture["cells"].as_array())
    else {
        return Some(failed());
    };
    let mut seed = [0; 8];
    if getrandom::fill(&mut seed).is_err() {
        return Some(failed());
    }
    let Some(drops) = coloring_award::drops(data, award, u64::from_ne_bytes(seed)) else {
        return Some(failed());
    };
    let inventory = operations::snapshot_inventory(ctx);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        award_picture(doc, req.act_id, req.id, cells, &drops)?;
        let ships = operations::grant(ctx, doc, inventory.as_ref(), &drops)?;
        Ok::<_, ()>(operations::with_ships(
            Sc26003 {
                result: 0,
                drop_list: drops,
            }
            .into(),
            ships,
        ))
    })?;
    Some(result.unwrap_or_else(|_| failed()))
}

pub fn cell(ctx: &Ctx<'_>, commander: Commander, req: Cs26004) -> Option<Sc26005> {
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        paint(doc, req.act_id, req.id, &req.cell_list)
            .then_some(())
            .ok_or(())
    })?;
    Some(Sc26005 {
        result: u32::from(result.is_err()),
    })
}

pub fn clear(ctx: &Ctx<'_>, commander: Commander, req: Cs26006) -> Option<Sc26007> {
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        if saved_award(doc, req.act_id, req.id).is_some() {
            return Err(());
        }
        let Some(picture) = doc
            .coloring
            .as_mut()
            .and_then(|state| state.activities.get_mut(&req.act_id))
            .and_then(|activity| activity.pictures.get_mut(&req.id))
        else {
            return Err(());
        };
        picture.cells.clear();
        Ok(())
    })?;
    Some(Sc26007 {
        result: u32::from(result.is_err()),
    })
}

pub fn current_cells(doc: &PlayerDocument, activity: u32, picture: u32) -> Vec<Cellsinfo> {
    doc.coloring
        .as_ref()
        .and_then(|state| state.activities.get(&activity))
        .and_then(|activity| activity.pictures.get(&picture))
        .map(|picture| {
            picture
                .cells
                .iter()
                .flat_map(|(&row, columns)| {
                    columns
                        .iter()
                        .map(move |(&column, &color)| Cellsinfo { row, column, color })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn awarded(doc: &PlayerDocument, activity: u32) -> Vec<Awardinfo> {
    let mut ids = doc
        .coloring
        .as_ref()
        .and_then(|state| state.activities.get(&activity))
        .into_iter()
        .flat_map(|activity| activity.pictures.keys().copied())
        .collect::<BTreeSet<_>>();
    ids.extend(
        doc.coloring_awards
            .iter()
            .filter(|&&key| (key >> 32) == u64::from(activity))
            .map(|&key| key as u32),
    );
    ids.into_iter()
        .filter_map(|id| {
            Some(Awardinfo {
                id,
                award_list: saved_award(doc, activity, id)?,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paints_persists_and_allows_an_achieved_picture_once() {
        let mut doc = PlayerDocument::default();
        let cells = vec![
            Cellsinfo {
                row: 1,
                column: 2,
                color: 3,
            },
            Cellsinfo {
                row: 1,
                column: 4,
                color: 2,
            },
        ];
        assert!(paint(&mut doc, 9001, 71, &cells));
        assert_eq!(current_cells(&doc, 9001, 71), cells);
        let bytes = serde_json::to_vec(&doc).unwrap();
        let restored: PlayerDocument = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(current_cells(&restored, 9001, 71), cells);
        let mut required = vec![serde_json::json!([1, 2, 3]), serde_json::json!([1, 4, 1])];
        let reward = [Dropinfo {
            r#type: 2,
            id: 17013,
            number: 2,
        }];
        assert!(award_picture(&mut doc, 9001, 71, &required, &reward).is_err());
        required[1] = serde_json::json!([1, 4, 2]);
        assert!(award_picture(&mut doc, 9001, 71, &required, &reward).is_ok());
        assert!(!paint(&mut doc, 9001, 71, &cells));
        assert!(award_picture(&mut doc, 9001, 71, &required, &reward).is_err());
        let doc: PlayerDocument =
            serde_json::from_slice(&serde_json::to_vec(&doc).unwrap()).unwrap();
        assert_eq!(
            awarded(&doc, 9001),
            [Awardinfo {
                id: 71,
                award_list: reward.to_vec()
            }]
        );
        assert!(awarded(&doc, 9002).is_empty());
    }
}
