use crate::{player::gamedata::GameData, proto, world::state::WorldProgress};
use serde::{Deserialize, Serialize};

pub(crate) const TRAINING_MAP: u32 = 202;
pub(crate) const TRAINING_ENEMY: u32 = 312020;
pub(crate) const TRAINING_CELL: (u32, u32) = (4, 6);
const PORT_MAP: u32 = 1;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    id: u32,
    row: u32,
    column: u32,
    effects: Vec<u32>,
}

impl Event {
    pub(crate) fn valid(&self) -> bool {
        self.row < 10 && self.column <= 10 && (1..=4).contains(&self.effects.len())
    }

    pub(crate) fn attachment(&self) -> ((u32, u32), proto::Worlditeminfo) {
        (
            (self.row, self.column),
            proto::Worlditeminfo {
                item_type: 22,
                item_id: Some(self.id),
                item_data: Some(0),
                item_flag: Some(0),
                effect_list: self.effects.clone(),
                ..Default::default()
            },
        )
    }
}

pub(crate) fn hornet_finished(world: &mut WorldProgress, cell: (u32, u32)) {
    world.tutorial_enemy_defeated = true;
    world.intro_event = Some(Event {
        id: 20003,
        row: cell.0,
        column: cell.1,
        effects: vec![200033, 200034, 200036],
    });
}

pub(crate) fn training_finished(world: &mut WorldProgress) {
    world.tutorial_enemy_defeated = true;
    world.intro_event = Some(Event {
        id: 20201,
        row: 7,
        column: 2,
        effects: vec![202010, 202011, 202012],
    });
}

fn place_fleets(world: &mut WorldProgress, cell: (u32, u32)) {
    (world.row, world.column) = cell;
    world.fleet_positions = world
        .world_fleets
        .keys()
        .map(|&id| {
            let offset = u32::from(id != world.active_fleet);
            (id, (cell.0, cell.1 + offset))
        })
        .collect();
}

pub(crate) fn transfer(
    world: &mut WorldProgress,
    map: u32,
    entrance: u32,
    template: u32,
    cell: (u32, u32),
    response: &mut proto::Sc33104,
) {
    world.map_id = map;
    world.submarine_support = false;
    world.enter_map_id = entrance;
    world.map_template = template;
    world.discovered_cells.clear();
    world.map_revealed = false;
    world.map_vision = false;
    world.round = 0;
    world.pending_battle = None;
    place_fleets(world, cell);
    response.id = Some(proto::Worldmapid {
        random_id: map,
        template_id: template,
    });
    response.enter_map_id = Some(entrance);
    response.action_power = Some(world.action_power);
    response.action_power_extra = Some(world.action_power_extra);
}

pub(crate) fn event(
    world: &mut WorldProgress,
    request: &proto::Cs33103,
    response: &mut proto::Sc33104,
    data: Option<&GameData>,
) -> bool {
    let Some(event) = world.intro_event.as_mut() else {
        return false;
    };
    let Some(pos) = request.pos_list.first() else {
        return false;
    };
    if (pos.row, pos.column) != (event.row, event.column) || event.effects.is_empty() {
        return false;
    }
    let effect = event.effects.remove(0);
    if event.effects.is_empty() {
        world.intro_event = None;
    }
    response.event_id = effect;
    response.pos_list = vec![
        world
            .map_with_data(data)
            .pos_list
            .into_iter()
            .find(|cell| cell.pos == *pos)
            .unwrap_or_else(|| proto::Worldposinfo {
                pos: pos.clone(),
                item_list: Vec::new(),
            }),
    ];
    match effect {
        200034 => world.progress = world.progress.max(5),
        200036 => {
            transfer(world, 201, world.enter_map_id, 2010, (5, 4), response);
            world.intro_event = Some(Event {
                id: 20120,
                row: 5,
                column: 5,
                effects: vec![201200, 201202],
            });
        }
        201202 => {
            transfer(
                world,
                TRAINING_MAP,
                world.enter_map_id,
                2020,
                (7, 2),
                response,
            );
            world.tutorial_enemy_defeated = false;
        }
        202011 => world.progress = world.progress.max(10),
        202012 => transfer(world, PORT_MAP, PORT_MAP, 1001001, (5, 3), response),
        _ => {}
    }
    true
}

pub(crate) fn travel(
    world: &mut WorldProgress,
    data: &GameData,
    request: &proto::Cs33103,
    response: &mut proto::Sc33104,
) -> bool {
    if world.progress < 20 || world.map_template == 0 {
        return false;
    }
    let (Some(map), Some(entrance), Some(pos)) = (
        request.act_arg_1,
        request.act_arg_2,
        request.pos_list.first(),
    ) else {
        return false;
    };
    let Some(entrance_row) = data.world_config("world_chapter_colormask", entrance) else {
        return false;
    };
    let Some(row) = data.world_config("world_chapter_random", map) else {
        return false;
    };
    let realm = world.camp.saturating_sub(1) as usize;
    if row["open_stage"][realm].as_u64().unwrap_or(0) > u64::from(world.progress) {
        return false;
    }
    let Some(template) = row["template_id"].as_array().and_then(|rows| {
        rows.iter().find_map(|row| {
            let range = row[2].as_u64()?..=row[3].as_u64()?;
            range
                .contains(&u64::from(world.progress))
                .then(|| row[0].as_u64())
                .flatten()
        })
    }) else {
        return false;
    };
    let cost = row["enter_cost"].as_u64().unwrap_or(0) as u32;
    if world.action_power + world.action_power_extra < cost {
        response.result = 130;
        return false;
    }
    let treasure_map = entrance_row["teasure_chapter"]
        .as_array()
        .into_iter()
        .flatten()
        .find_map(|entry| {
            (entry[1].as_u64()? == u64::from(map)).then_some(entry[0].as_u64()? as u32)
        });
    if let Some(item) = treasure_map {
        let Some(count) = world.world_items.get_mut(&item).filter(|count| **count > 0) else {
            return false;
        };
        *count -= 1;
        if *count == 0 {
            world.world_items.remove(&item);
        }
    }
    let extra = world.action_power_extra;
    world.action_power_extra = extra.saturating_sub(cost);
    world.action_power -= cost.saturating_sub(extra);
    transfer(
        world,
        map,
        entrance,
        template as u32,
        (pos.row, pos.column),
        response,
    );
    true
}
