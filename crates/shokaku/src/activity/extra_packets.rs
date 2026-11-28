use crate::{
    network::router::{Commander, Ctx, Router},
    packet::Packet,
    proto::*,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const MAX_PAINT_GROUPS: usize = 512;
const MAX_CELLS_PER_GROUP: usize = 4096;
const MAX_CELL_COORDINATE: u32 = 256;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityExtraState {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub coloring: BTreeMap<u64, BTreeMap<u64, u32>>,
}

pub fn valid_state(state: &ActivityExtraState) -> bool {
    state.coloring.len() <= MAX_PAINT_GROUPS
        && state.coloring.values().map(BTreeMap::len).sum::<usize>() <= MAX_PAINT_GROUPS * 16
        && state.coloring.iter().all(|(group, cells)| {
            *group != 0
                && cells.len() <= MAX_CELLS_PER_GROUP
                && cells.iter().all(|(cell, color)| *cell != 0 && *color != 0)
        })
}

pub struct ColoringCell;
impl Packet for ColoringCell {
    const REQUEST: u16 = 26004;
    const RESPONSE: u16 = 26005;
    type Request = Cs26004;
    type Response = Sc26005;
}

pub struct ColoringClear;
impl Packet for ColoringClear {
    const REQUEST: u16 = 26006;
    const RESPONSE: u16 = 26007;
    type Request = Cs26006;
    type Response = Sc26007;
}

pub struct IslandNodes;
impl Packet for IslandNodes {
    const REQUEST: u16 = 26108;
    const RESPONSE: u16 = 26109;
    type Request = Cs26108;
    type Response = Sc26109;
}

pub struct MiniGameShop;
impl Packet for MiniGameShop {
    const REQUEST: u16 = 26150;
    const RESPONSE: u16 = 26151;
    type Request = Cs26150;
    type Response = Sc26151;
}

pub fn router(router: Router) -> Router {
    router
        .authed::<ColoringCell, _>(coloring_cell)
        .authed::<ColoringClear, _>(coloring_clear)
        .authed::<IslandNodes, _>(island_nodes)
        .authed::<MiniGameShop, _>(mini_game_shop)
}

fn group_key(act_id: u32, group_id: u32) -> u64 {
    (u64::from(act_id) << 32) | u64::from(group_id)
}

fn cell_key(row: u32, column: u32) -> u64 {
    (u64::from(row) << 32) | u64::from(column)
}

fn save_cells(state: &mut ActivityExtraState, request: &Cs26004) -> Result<(), ()> {
    let key = group_key(request.act_id, request.id);
    if !state.coloring.contains_key(&key) && state.coloring.len() >= MAX_PAINT_GROUPS {
        return Err(());
    }
    let group = state.coloring.entry(key).or_default();
    let additions = request
        .cell_list
        .iter()
        .filter(|cell| !group.contains_key(&cell_key(cell.row, cell.column)))
        .count();
    if group.len() + additions > MAX_CELLS_PER_GROUP {
        return Err(());
    }
    for cell in &request.cell_list {
        group.insert(cell_key(cell.row, cell.column), cell.color);
    }
    Ok(())
}

fn coloring_cell(ctx: &Ctx<'_>, commander: Commander, request: Cs26004) -> Option<Sc26005> {
    let valid = request.id != 0
        && request.act_id != 0
        && !request.cell_list.is_empty()
        && request.cell_list.iter().all(|cell| {
            cell.row <= MAX_CELL_COORDINATE && cell.column <= MAX_CELL_COORDINATE && cell.color != 0
        });
    let state = ctx.player_state?;
    let result = if valid {
        state.write(Some(commander.0), |doc| {
            let extra = doc
                .activity_extra
                .get_or_insert_with(ActivityExtraState::default);
            save_cells(extra, &request)
        })?
    } else {
        return Some(Sc26005 { result: 1 });
    };
    Some(Sc26005 {
        result: u32::from(result.is_err()),
    })
}

fn coloring_clear(ctx: &Ctx<'_>, commander: Commander, request: Cs26006) -> Option<Sc26007> {
    if request.id == 0 || request.act_id == 0 {
        return Some(Sc26007 { result: 1 });
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if let Some(extra) = doc.activity_extra.as_mut() {
            extra
                .coloring
                .remove(&group_key(request.act_id, request.id));
        }
        Ok::<_, ()>(())
    })?;
    Some(Sc26007 {
        result: u32::from(result.is_err()),
    })
}

fn island_nodes(ctx: &Ctx<'_>, _commander: Commander, request: Cs26108) -> Option<Sc26109> {
    if request.act_id == 0 {
        return Some(Sc26109 {
            ret: 1,
            node_list: Vec::new(),
        });
    }
    let mut node_list = Vec::new();
    if let Some(data) = ctx.gamedata {
        for (id, row) in data.activity_map_event_rows() {
            let Some(event_id) = row
                .get("event_id")
                .and_then(serde_json::Value::as_u64)
                .and_then(|value| u32::try_from(value).ok())
            else {
                continue;
            };
            node_list.push(PbIslandNode {
                id,
                event_id,
                is_new: 1,
            });
        }
    }
    Some(Sc26109 { ret: 0, node_list })
}

fn mini_game_shop(ctx: &Ctx<'_>, commander: Commander, _request: Cs26150) -> Option<Sc26151> {
    let mut goods = Vec::new();
    if let Some(data) = ctx.gamedata {
        for (id, _) in data.game_room_shops() {
            goods.push(GoodsInfo {
                id,
                count: crate::minigame::shop::purchases(ctx, commander, id),
                index: id,
            });
        }
    }
    Some(Sc26151 {
        goods,
        next_flash_time: crate::shop::protocols::next_month(ctx.clock.unix_seconds()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_ids_match_client_protocol() {
        assert_eq!(
            (ColoringCell::REQUEST, ColoringCell::RESPONSE),
            (26004, 26005)
        );
        assert_eq!(
            (ColoringClear::REQUEST, ColoringClear::RESPONSE),
            (26006, 26007)
        );
        assert_eq!(
            (IslandNodes::REQUEST, IslandNodes::RESPONSE),
            (26108, 26109)
        );
        assert_eq!(
            (MiniGameShop::REQUEST, MiniGameShop::RESPONSE),
            (26150, 26151)
        );
    }

    #[test]
    fn cell_changes_persist_and_clear_by_picture() {
        let mut state = ActivityExtraState::default();
        let first = Cs26004 {
            id: 7,
            act_id: 9,
            cell_list: vec![Cellsinfo {
                row: 1,
                column: 2,
                color: 3,
            }],
        };
        save_cells(&mut state, &first).unwrap();
        assert_eq!(state.coloring[&group_key(9, 7)][&cell_key(1, 2)], 3);
        let duplicate = Cs26004 {
            cell_list: vec![Cellsinfo {
                row: 1,
                column: 2,
                color: 4,
            }],
            ..first
        };
        save_cells(&mut state, &duplicate).unwrap();
        assert_eq!(state.coloring[&group_key(9, 7)][&cell_key(1, 2)], 4);
        state.coloring.remove(&group_key(9, 7));
        assert!(state.coloring.is_empty());
        assert!(valid_state(&state));
    }

    #[test]
    fn island_nodes_and_shop_return_openable_empty_shapes() {
        let ctx = Ctx {
            player_state: None,
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &crate::network::router::FixedClock(1_800_000_000),
        };
        let nodes = island_nodes(&ctx, Commander(1), Cs26108 { act_id: 1 }).unwrap();
        assert_eq!(nodes.ret, 0);
        assert!(nodes.node_list.is_empty());
        let shop = mini_game_shop(&ctx, Commander(1), Cs26150 { r#type: 1 }).unwrap();
        assert!(shop.goods.is_empty());
        assert!(shop.next_flash_time > ctx.clock.unix_seconds());
    }
}
