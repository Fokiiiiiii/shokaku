use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    player::document::PlayerDocument,
    proto::*,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const COLORING_MINIATURE_AWARD: &[Dropinfo] = &[];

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
}

pub fn valid(state: &ColoringState) -> bool {
    state.activities.len() <= 64
        && state.activities.values().all(|activity| {
            activity.pictures.len() <= 256
                && activity.pictures.values().all(|picture| {
                    picture.cells.len() <= 256
                        && picture.cells.values().all(|columns| columns.len() <= 256)
                })
        })
}

fn paint(doc: &mut PlayerDocument, activity: u32, id: u32, cells: &[Cellsinfo]) -> bool {
    if cells.is_empty() || cells.len() > 4096 {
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
    if picture.achieved {
        return false;
    }
    for cell in cells {
        picture
            .cells
            .entry(cell.row)
            .or_default()
            .insert(cell.column, cell.color);
    }
    true
}

fn mark_achieved(doc: &mut PlayerDocument, activity: u32, id: u32) -> bool {
    let picture = doc
        .coloring
        .get_or_insert_with(ColoringState::default)
        .activities
        .entry(activity)
        .or_default()
        .pictures
        .entry(id)
        .or_default();
    if picture.cells.is_empty() || picture.achieved {
        return false;
    }
    picture.achieved = true;
    true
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

pub fn achieve(ctx: &Ctx<'_>, commander: Commander, req: Cs26002) -> Option<Sc26003> {
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        mark_achieved(doc, req.act_id, req.id)
            .then_some(())
            .ok_or(())
    })?;
    Some(Sc26003 {
        result: u32::from(result.is_err()),
        drop_list: COLORING_MINIATURE_AWARD.to_vec(),
    })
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
        let Some(picture) = doc
            .coloring
            .as_mut()
            .and_then(|state| state.activities.get_mut(&req.act_id))
            .and_then(|activity| activity.pictures.get_mut(&req.id))
        else {
            return Err(());
        };
        if picture.achieved {
            return Err(());
        }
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

pub fn awarded(doc: &PlayerDocument, activity: u32) -> BTreeSet<u32> {
    doc.coloring
        .as_ref()
        .and_then(|state| state.activities.get(&activity))
        .map(|activity| {
            activity
                .pictures
                .iter()
                .filter_map(|(&id, picture)| picture.achieved.then_some(id))
                .collect()
        })
        .unwrap_or_default()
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
        assert!(mark_achieved(&mut doc, 9001, 71));
        assert!(!paint(&mut doc, 9001, 71, &cells));
        assert!(!mark_achieved(&mut doc, 9001, 71));
        assert_eq!(awarded(&doc, 9001), BTreeSet::from([71]));
    }
}
