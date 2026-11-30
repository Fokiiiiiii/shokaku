use serde_json::Value;
use shokaku_core::proto;

use super::session::{
    CellFlag, ChapterCell, ChapterGroup, ChapterPos, ChapterShip, CurrentChapter, ELITE, ENEMY,
    FULL_HP, NONE, num, pos, set_attachment, values,
};

pub(super) fn build_chapter(
    id: u32,
    row: &Value,
    fleet: proto::FleetInfo,
    now: u32,
) -> Option<CurrentChapter> {
    let grids = row.get("grids")?.as_array()?;
    let SortieGrid {
        mut cells,
        born,
        sub_born,
        enemy_cells,
        boss_cells,
    } = build_grid(row, grids)?;
    place_initial_enemies(row, grids, &mut cells, &enemy_cells);
    let SortieGroups {
        main_group_list,
        submarine_group_list,
        support_group_list,
        ship_count,
    } = build_groups(row, fleet, &born, &sub_born)?;
    Some(CurrentChapter {
        id,
        time: now.saturating_add(num(row, "time", 86_400)),
        cell_list: cells,
        main_group_list,
        round: 0,
        submarine_auto: Some(1),
        operation_buff: Vec::new(),
        model_act_count: Some(0),
        buff_list: Vec::new(),
        loop_flag: Some(0),
        cell_flag_list: boss_cells
            .into_iter()
            .map(|(r, c)| CellFlag {
                pos: pos(r, c),
                flag_list: vec![1],
            })
            .collect(),
        chapter_hp: 0,
        kill_count: 0,
        init_ship_count: ship_count,
        continuous_kill_count: 0,
        fleet_duties: Vec::new(),
        move_step_count: 0,
        submarine_group_list,
        support_group_list,
        start_time: now,
        last_group: None,
        sub_strike_score: None,
    })
}

struct SortieGrid {
    cells: Vec<ChapterCell>,
    born: Vec<ChapterPos>,
    sub_born: Vec<ChapterPos>,
    enemy_cells: Vec<(u32, u32)>,
    boss_cells: Vec<(u32, u32)>,
}

fn build_grid(row: &Value, grids: &[Value]) -> Option<SortieGrid> {
    let mut cells = Vec::new();
    let mut born = Vec::new();
    let mut sub_born = Vec::new();
    let mut enemy_cells = Vec::new();
    let mut boss_cells = Vec::new();
    for grid in grids {
        let fields = grid.as_array()?;
        let r = u32::try_from(fields.first()?.as_u64()?).ok()?;
        let c = u32::try_from(fields.get(1)?.as_u64()?).ok()?;
        let kind = u32::try_from(fields.get(3)?.as_u64()?).ok()?;
        let mut cell = ChapterCell {
            pos: pos(r, c),
            item_type: Some(NONE),
            item_id: Some(0),
            item_flag: Some(0),
            item_data: Some(0),
            extra_id: Some(0),
        };
        match kind {
            1 => born.push(pos(r, c)),
            3 => set_attachment(&mut cell, 3, num(row, "ammo_total", 5)),
            6 => enemy_cells.push((r, c)),
            8 => boss_cells.push((r, c)),
            16 => sub_born.push(pos(r, c)),
            _ => {}
        }
        cells.push(cell);
    }
    Some(SortieGrid {
        cells,
        born,
        sub_born,
        enemy_cells,
        boss_cells,
    })
}

fn place_initial_enemies(
    row: &Value,
    grids: &[Value],
    cells: &mut [ChapterCell],
    enemy_cells: &[(u32, u32)],
) {
    let enemy_ids = row
        .get("expedition_id_weight_list")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|e| e.as_array()?.first()?.as_u64())
        .filter_map(|v| u32::try_from(v).ok())
        .collect::<Vec<_>>();
    let enemy_count = values(row, "enemy_refresh").first().copied().unwrap_or(1) as usize;
    for (index, (r, c)) in enemy_cells.iter().copied().take(enemy_count).enumerate() {
        if let Some(cell) = cells
            .iter_mut()
            .find(|cell| cell.pos.row == r && cell.pos.column == c)
        {
            set_attachment(
                cell,
                ENEMY,
                enemy_ids
                    .get(index % enemy_ids.len().max(1))
                    .copied()
                    .unwrap_or(0),
            );
        }
    }
    let elite_count = values(row, "elite_refresh").first().copied().unwrap_or(0) as usize;
    let elite_ids = values(row, "elite_expedition_list");
    for (index, (r, c)) in grids
        .iter()
        .filter_map(|grid| {
            let fields = grid.as_array()?;
            (fields.get(3)?.as_u64()? == u64::from(ELITE))
                .then(|| {
                    Some((
                        u32::try_from(fields[0].as_u64()?).ok()?,
                        u32::try_from(fields[1].as_u64()?).ok()?,
                    ))
                })
                .flatten()
        })
        .take(elite_count)
        .enumerate()
    {
        if let Some(cell) = cells
            .iter_mut()
            .find(|cell| cell.pos.row == r && cell.pos.column == c)
        {
            set_attachment(
                cell,
                ELITE,
                elite_ids
                    .get(index % elite_ids.len().max(1))
                    .copied()
                    .unwrap_or(0),
            );
        }
    }
}

struct SortieGroups {
    main_group_list: Vec<ChapterGroup>,
    submarine_group_list: Vec<ChapterGroup>,
    support_group_list: Vec<ChapterGroup>,
    ship_count: u32,
}

fn build_groups(
    row: &Value,
    fleet: proto::FleetInfo,
    born: &[ChapterPos],
    sub_born: &[ChapterPos],
) -> Option<SortieGroups> {
    let teams = fleet
        .main_team
        .into_iter()
        .filter(|team| !team.ship_list.is_empty())
        .collect::<Vec<_>>();
    if teams.is_empty() {
        return None;
    }
    let mut groups = Vec::new();
    let main_count = teams.len();
    let sub_count = fleet
        .submarine_team
        .iter()
        .filter(|team| !team.ship_list.is_empty())
        .count();
    let mut ship_count = 0;
    for (index, team) in teams
        .into_iter()
        .chain(
            fleet
                .submarine_team
                .into_iter()
                .filter(|t| !t.ship_list.is_empty()),
        )
        .chain(
            fleet
                .support_team
                .into_iter()
                .filter(|t| !t.ship_list.is_empty()),
        )
        .enumerate()
    {
        let start = if index < main_count {
            born.get(index)
        } else if index < main_count + sub_count {
            sub_born.get(index - main_count)
        } else {
            born.first()
        }
        .or_else(|| born.first())
        .cloned()
        .unwrap_or_else(|| pos(0, 0));
        let ships = team
            .ship_list
            .iter()
            .map(|id| ChapterShip {
                id: *id,
                hp_rant: FULL_HP,
            })
            .collect::<Vec<_>>();
        ship_count += ships.len() as u32;
        let commanders = [team.commander_main, team.commander_sub]
            .into_iter()
            .enumerate()
            .filter_map(|(index, id)| {
                id.map(|id| proto::Commandersinfo {
                    pos: index as u32 + 1,
                    id,
                })
            })
            .collect();
        groups.push(ChapterGroup {
            id: index as u32 + 1,
            ship_list: ships,
            pos: start.clone(),
            step_count: 0,
            strategy_ids: Vec::new(),
            used_strategies: Vec::new(),
            box_strategies: Vec::new(),
            bullet: num(
                row,
                if index < main_count {
                    "ammo_total"
                } else {
                    "ammo_submarine"
                },
                5,
            ),
            start_pos: start,
            commander_list: commanders,
            move_step_down: 0,
            kill_count: 0,
            fleet_id: team.id,
            vision_lv: 0,
        });
    }
    Some(SortieGroups {
        support_group_list: groups.split_off(main_count + sub_count),
        submarine_group_list: groups.split_off(main_count),
        main_group_list: groups,
        ship_count,
    })
}
