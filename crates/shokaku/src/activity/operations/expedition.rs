use super::{number, parse_drop};
use crate::proto::{Activityinfo, Cs11202, Sc11203};
use serde_json::Value;

const CHEST: u32 = 2;
const BOSS: u32 = 4;
const GOT: u32 = 8;

pub(super) fn operate<'a>(
    lookup: impl Fn(&str, u32) -> Option<&'a Value>,
    template: &Value,
    info: &mut Activityinfo,
    request: &Cs11202,
    reply: &mut Sc11203,
) -> Result<(), ()> {
    let stages = template["config_data"]
        .as_array()
        .filter(|rows| !rows.is_empty())
        .ok_or(())?;
    let stage = info.data1.unwrap_or(1);
    if stage == 0 && request.cmd == 0 {
        return Ok(());
    }
    if request.cmd == 4 {
        let unlocked = stages
            .iter()
            .map(|id| {
                let config = lookup("activity_event_chequer", number(id)?)?;
                Some(config["list_boss"].as_array()?.len() as u32)
            })
            .take(if stage == 0 {
                stages.len()
            } else {
                stage.saturating_sub(1) as usize
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(())?
            .into_iter()
            .sum::<u32>()
            + info
                .data1_list
                .iter()
                .filter(|&&cell| cell & (GOT | BOSS) == (GOT | BOSS))
                .count() as u32;
        let read = info.data2_list.first().copied().unwrap_or_default();
        if read >= unlocked {
            return Err(());
        }
        info.data2_list = vec![read + 1];
        return Ok(());
    }
    let id = stages
        .get(stage.checked_sub(1).ok_or(())? as usize)
        .and_then(number)
        .ok_or(())?;
    let board = Board::new(lookup("activity_event_chequer", id).ok_or(())?)?;
    if info.data1_list.is_empty() {
        info.data1 = Some(stage);
        info.data2 = Some(0);
        info.data1_list.resize(board.tiles.len(), 0);
    }
    if info.data2_list.is_empty() {
        info.data2_list.push(0);
    }
    if info.data1_list.len() != board.tiles.len() {
        return Err(());
    }
    if request.cmd == 0 {
        return Ok(());
    }

    if request.cmd == 3 {
        let position = request.arg2.ok_or(())?;
        let cell = position
            .checked_sub(1)
            .and_then(|i| info.data1_list.get(i as usize))
            .ok_or(())?;
        if cell & (GOT | BOSS) != BOSS {
            return Err(());
        }
        let score = request.arg1.filter(|&score| score <= 4).ok_or(())?;
        if score > 1 {
            info.data4 = Some(position);
        }
        return Ok(());
    }

    let position = request.arg1.unwrap_or_default();
    let index = position.checked_sub(1).ok_or(())? as usize;
    let tile = board.tiles.get(index).copied().flatten().ok_or(())?;
    let current = info.data1_list[index];
    let reward = match request.cmd {
        1 if current == 0 && board.reachable(info, index) => {
            info.data3 = Some(info.data3.unwrap_or_default().checked_sub(1).ok_or(())?);
            info.data2 = Some(position);
            info.data1_list[index] = tile;
            (tile == GOT).then_some("drop_normal")
        }
        2 if current == CHEST
            || (current & BOSS != 0 && current & GOT == 0 && info.data4 == Some(position)) =>
        {
            info.data1_list[index] |= GOT;
            if current == CHEST {
                Some("drop_box")
            } else {
                info.data4 = Some(0);
                Some("drop_boss")
            }
        }
        _ => return Err(()),
    };

    if let Some(field) = reward
        && let Some(pack) = board
            .config
            .get(field)
            .and_then(number)
            .and_then(|id| lookup("drop_packs", id))
    {
        reply.award_list = pack["drops"]
            .as_array()
            .ok_or(())?
            .iter()
            .map(|row| parse_drop(row).ok_or(()))
            .collect::<Result<_, _>>()?;
    }
    reply.number.push(info.data1_list[index]);
    if board
        .tiles
        .iter()
        .zip(&info.data1_list)
        .all(|(tile, &value)| tile.is_none() || value & GOT != 0)
    {
        let next = stage + 1;
        reply.number.push(next);
        info.data2 = Some(0);
        info.data4 = Some(0);
        if next as usize > stages.len() {
            info.data1 = Some(0);
            info.data1_list.clear();
        } else {
            info.data1 = Some(next);
            let id = stages.get(stage as usize).and_then(number).ok_or(())?;
            let next_board = Board::new(lookup("activity_event_chequer", id).ok_or(())?)?;
            info.data1_list = vec![0; next_board.tiles.len()];
        }
    }
    Ok(())
}

struct Board<'a> {
    config: &'a Value,
    width: usize,
    tiles: Vec<Option<u32>>,
}

impl<'a> Board<'a> {
    fn new(config: &'a Value) -> Result<Self, ()> {
        let height = number(&config["chequer_map"][0])
            .filter(|&n| n > 0)
            .ok_or(())? as usize;
        let width = number(&config["chequer_map"][1])
            .filter(|&n| n > 0)
            .ok_or(())? as usize;
        let len = height.checked_mul(width).filter(|&n| n <= 256).ok_or(())?;
        let mut tiles = vec![Some(GOT); len];
        for point in config["empty_grid"].as_array().ok_or(())? {
            let row = number(&point[0])
                .filter(|n| (1..=height as u32).contains(n))
                .ok_or(())? as usize
                - 1;
            let column = number(&point[1])
                .filter(|n| (1..=width as u32).contains(n))
                .ok_or(())? as usize
                - 1;
            tiles[row * width + column] = None;
        }
        let bosses = config["list_boss"].as_array().ok_or(())?;
        let boxes = number(&config["chequer_box"]).ok_or(())? as usize;
        let mut open = tiles.iter_mut().flatten().rev();
        for boss in bosses {
            let id = number(boss).filter(|&id| id <= u32::MAX >> 4).ok_or(())?;
            *open.next().ok_or(())? = BOSS | (id << 4);
        }
        for _ in 0..boxes {
            *open.next().ok_or(())? = CHEST;
        }
        Ok(Self {
            config,
            width,
            tiles,
        })
    }

    fn reachable(&self, info: &Activityinfo, to: usize) -> bool {
        if info.data2.unwrap_or_default() == 0 {
            return true;
        }
        let row = to / self.width;
        let col = to % self.width;
        info.data1_list.iter().enumerate().any(|(i, &value)| {
            if value & GOT == 0 || self.tiles[i].is_none() {
                return false;
            }
            let other_row = i / self.width;
            let other_col = i % self.width;
            let drow = other_row as i32 - row as i32;
            let dcol = other_col as i32 - col as i32;
            drow.abs() + dcol.abs() == 1
                || (drow.abs() == 1 && dcol == if col.is_multiple_of(2) { drow } else { -drow })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_uses_configured_dimensions_holes_chests_and_boss_ids() {
        let config = serde_json::json!({
            "chequer_map": [2, 3], "empty_grid": [[1, 3]], "list_boss": [23], "chequer_box": 1
        });
        let board = Board::new(&config).unwrap();
        assert_eq!(
            board.tiles,
            [
                Some(GOT),
                Some(GOT),
                None,
                Some(GOT),
                Some(CHEST),
                Some(BOSS | (23 << 4))
            ]
        );
        let info = Activityinfo {
            data2: Some(1),
            data1_list: vec![GOT, 0, 0, 0, 0, 0],
            ..Default::default()
        };
        assert!(board.reachable(&info, 1));
        assert!(!board.reachable(&info, 5));
    }

    #[test]
    fn initializes_moves_claims_and_advances_using_wire_arguments() {
        let config = serde_json::json!({
            "chequer_map": [1, 3], "empty_grid": [], "list_boss": [23], "chequer_box": 1,
            "drop_normal": 5,
        });
        let pack = serde_json::json!({"drops": [[1, 1, 50]]});
        let lookup = |table: &str, id| match (table, id) {
            ("activity_event_chequer", 1) => Some(&config),
            ("drop_packs", 5) => Some(&pack),
            _ => None,
        };
        let template = serde_json::json!({"config_data": [1, 1]});
        let mut info = Activityinfo {
            data3: Some(3),
            ..Default::default()
        };
        let command = |info: &mut Activityinfo, cmd, arg1, arg2| {
            let request = Cs11202 {
                cmd,
                arg1: Some(arg1),
                arg2: Some(arg2),
                ..Default::default()
            };
            let mut reply = Sc11203::default();
            operate(lookup, &template, info, &request, &mut reply).map(|()| reply)
        };
        assert!(command(&mut info, 0, 0, 0).is_ok());
        assert_eq!(info.data1_list, [0, 0, 0]);
        let normal = command(&mut info, 1, 1, 0).unwrap();
        assert_eq!(normal.number, [GOT]);
        assert_eq!(normal.award_list[0].number, 50);
        assert_eq!((info.data2, info.data3), (Some(1), Some(2)));
        assert!(command(&mut info, 1, 1, 0).is_err());
        assert_eq!(command(&mut info, 1, 2, 0).unwrap().number, [CHEST]);
        assert_eq!(command(&mut info, 2, 2, 0).unwrap().number, [GOT | CHEST]);
        assert_eq!(
            command(&mut info, 1, 3, 0).unwrap().number,
            [BOSS | (23 << 4)]
        );
        assert!(command(&mut info, 2, 3, 0).is_err());
        assert!(command(&mut info, 3, 4, 3).is_ok());
        assert_eq!(
            command(&mut info, 2, 3, 0).unwrap().number,
            [GOT | BOSS | (23 << 4), 2]
        );
        assert_eq!(
            (info.data1, info.data2, info.data3),
            (Some(2), Some(0), Some(0))
        );
        assert_eq!(info.data1_list, [0, 0, 0]);
    }
}
