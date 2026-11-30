use crate::{packet::Packet, player::gamedata::GameData, proto, world::intro as world_intro};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

const WORLD_UNLOCK_LEVEL: u32 = 60;
pub(crate) const WORLD_MAX_STAMINA: u32 = 200;
const WORLD_INITIAL_TEMPLATE_ID: u32 = 2000;
pub(crate) const TUTORIAL_MAP: u32 = 200;
const TUTORIAL_ENEMY: u32 = 314001;
const TUTORIAL_ENEMY_POSITION: (u32, u32) = (2, 8);
pub(crate) const SYSTEM_WORLD: u32 = 51;
const WORLD_EXCHANGE_COSTS: [u32; 5] = [1000, 1000, 2000, 2000, 4000];
const WORLD_EXCHANGE_VALUES: [u32; 5] = [100, 100, 200, 200, 400];
const WORLD_RESOURCE_OIL: u32 = 2;
const WORLD_RECOVERY_INTERVAL: u32 = 600;
const WORLD_WEEK_SECONDS: u32 = 604_800;
const WORLD_MAINTENANCE_COST: u32 = 50;
pub(crate) const ORDER_REDEPLOY: u32 = 23;
const MAX_WORLD_SHIPS: usize = 27;
const WORLD_VISION_COST: [u32; 2] = [10, 1800];
const MAP_MAX_ROW: u32 = 4;
const MAP_MAX_COLUMN: u32 = 9;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldProgress {
    pub map_id: u32,
    pub enter_map_id: u32,
    pub camp: u32,
    pub action_power: u32,
    pub action_power_extra: u32,
    pub last_recover_timestamp: u32,
    pub exchange_count: u32,
    #[serde(default)]
    pub exchange_week: u32,
    pub row: u32,
    pub column: u32,
    #[serde(default)]
    pub ship_ids: Vec<u32>,
    #[serde(default)]
    pub task_finish_count: u32,
    #[serde(default)]
    pub tasks: Vec<crate::world::tasks::WorldTask>,
    #[serde(default)]
    pub world_items: BTreeMap<u32, u32>,
    #[serde(default)]
    pub ship_hp: BTreeMap<u32, u32>,
    #[serde(default)]
    pub broken_ships: std::collections::BTreeSet<u32>,
    #[serde(default)]
    pub activate_count: u32,
    #[serde(default)]
    pub activate_time: u32,
    #[serde(default)]
    pub submarine_support: bool,
    #[serde(default)]
    pub submarine_ammo: Option<(u32, u32)>,
    #[serde(default)]
    pub port_refresh: BTreeMap<u32, u32>,
    #[serde(default)]
    pub port_goods: BTreeMap<u32, u32>,
    #[serde(default)]
    pub newshop_buys: BTreeMap<u32, u32>,
    #[serde(default)]
    pub world_fleets: BTreeMap<u32, Vec<u32>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fleet_commanders: BTreeMap<u32, Vec<(u32, u32)>>,
    #[serde(default)]
    pub sectors: BTreeMap<u32, super::sector::Sector>,
    #[serde(default)]
    pub salvage: BTreeMap<u32, super::sector::Salvage>,
    #[serde(default)]
    pub world_task_events: std::collections::BTreeSet<u32>,
    #[serde(default)]
    pub world_task_acceptances: std::collections::BTreeSet<u32>,
    #[serde(default)]
    pub map_revealed: bool,
    #[serde(default)]
    pub global_flags: Vec<u32>,
    #[serde(default)]
    pub world_buffs: BTreeMap<u32, u32>,
    #[serde(default)]
    pub daily_task_ids: Vec<u32>,
    #[serde(default)]
    pub daily_task_refresh: u32,
    #[serde(default)]
    pub discovered_cells: Vec<(u32, u32)>,
    #[serde(default)]
    pub round: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) pending_battle: Option<u32>,
    #[serde(default)]
    pub order_times: BTreeMap<u32, u32>,
    #[serde(default)]
    pub map_vision: bool,
    #[serde(default)]
    pub expired_time: u32,
    #[serde(default)]
    pub progress: u32,
    #[serde(default)]
    pub fleet_positions: BTreeMap<u32, (u32, u32)>,
    #[serde(default)]
    pub active_fleet: u32,
    #[serde(default)]
    pub sairen_chapters: Vec<u32>,
    #[serde(default)]
    pub stronghold_since: u32,
    #[serde(default)]
    pub stronghold_spawned: u32,
    #[serde(default)]
    pub stronghold_pending: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tutorial_enemy_defeated: bool,
    #[serde(default, skip_serializing_if = "crate::world::state::zero")]
    pub map_template: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) intro_event: Option<world_intro::Event>,
}

fn zero(value: &u32) -> bool {
    *value == 0
}

impl WorldProgress {
    pub(crate) fn activation_count(&self) -> u32 {
        self.activate_count
            .max(u32::from(self.map_id != 0 || !self.ship_ids.is_empty()))
    }

    pub(crate) fn spend_action_power(&mut self, cost: u32) -> bool {
        if self.action_power.saturating_add(self.action_power_extra) < cost {
            return false;
        }
        let extra = self.action_power_extra.min(cost);
        self.action_power_extra -= extra;
        self.action_power -= cost - extra;
        true
    }

    pub fn valid(&self) -> bool {
        self.sairen_chapters.len() <= 64
            && self
                .intro_event
                .as_ref()
                .is_none_or(world_intro::Event::valid)
            && self.ship_ids.len() <= MAX_WORLD_SHIPS
            && self.tasks.len() <= crate::world::tasks::WORLD_TASK_LIMIT
            && self.world_items.len() <= 512
            && self.ship_hp.len() <= MAX_WORLD_SHIPS
            && self.port_goods.len() <= 512
            && self.newshop_buys.len() <= 512
            && self.world_fleets.len() <= 8
            && self.salvage.len() <= 8
            && self.sectors.len() <= 1024
            && self
                .sectors
                .values()
                .all(|sector| sector.enemies.len() <= 8 && sector.events.len() <= 32)
            && self.fleet_commanders.len() <= 8
            && self.fleet_commanders.values().all(|cats| cats.len() <= 2)
            && self.fleet_positions.len() <= 8
            && self
                .fleet_positions
                .values()
                .all(|(row, column)| *row <= self.last_row() && *column <= self.last_column())
            && self.global_flags.len() <= 32
            && self.world_buffs.len() <= 64
            && self.order_times.len() <= 32
            && self.daily_task_ids.len() <= 12
            && self.discovered_cells.len() <= if self.map_template == 0 { 50 } else { 961 }
            && self
                .discovered_cells
                .iter()
                .all(|(row, column)| *row <= self.last_row() && *column <= self.last_column())
            && self.ship_ids.iter().all(|id| *id != 0)
            && ((self.map_id != 0 && self.enter_map_id != 0)
                || (self.map_id == 0 && self.enter_map_id == 0))
            && self.action_power <= WORLD_MAX_STAMINA
            && self.exchange_count <= WORLD_EXCHANGE_COSTS.len() as u32
            && self.row <= self.last_row()
            && self.column <= self.last_column()
    }

    fn last_row(&self) -> u32 {
        if self.map_template == 0 {
            MAP_MAX_ROW
        } else {
            30
        }
    }

    fn last_column(&self) -> u32 {
        if self.map_template == 0 {
            MAP_MAX_COLUMN
        } else {
            30
        }
    }

    pub(crate) fn template(&self) -> u32 {
        if self.map_template == 0 {
            WORLD_INITIAL_TEMPLATE_ID
        } else {
            self.map_template
        }
    }

    fn recover(&mut self, now: u32, interval: u32, monday: u32) {
        let previous_recover = self.last_recover_timestamp;
        let interval = interval.max(1);
        if self.last_recover_timestamp != 0 {
            let points = now.saturating_sub(self.last_recover_timestamp) / interval;
            self.last_recover_timestamp += points * interval;
            self.action_power = self
                .action_power
                .saturating_add(points)
                .min(WORLD_MAX_STAMINA);
        }
        let week = |time: u32| time.saturating_sub(monday) / WORLD_WEEK_SECONDS;
        if self.exchange_week == 0 {
            self.exchange_week = week(previous_recover).saturating_add(1);
        }
        let current = week(now).saturating_add(1);
        if self.exchange_week != current {
            self.exchange_week = current;
            self.exchange_count = 0;
        }
    }

    pub(crate) fn info(&self) -> proto::Worldinfo {
        let fleets = if self.world_fleets.is_empty() {
            vec![(1, self.ship_ids.clone())]
        } else {
            self.world_fleets
                .iter()
                .map(|(id, ships)| (*id, ships.clone()))
                .collect()
        };
        let mut fleets = fleets;
        fleets.sort_by_key(|(id, _)| (u32::from(*id != self.active_fleet.max(1)), *id));
        let groups = fleets
            .into_iter()
            .map(|(id, ships)| {
                let (row, column) = self.fleet_position(id);
                let ammo = self
                    .submarine_ammo
                    .filter(|&(fleet, _)| self.submarine_support && fleet == id)
                    .map_or(0, |(_, ammo)| ammo);
                proto::Groupinchapter {
                    id,
                    ship_list: ships
                        .iter()
                        .map(|id| proto::Shipinchapter {
                            id: *id,
                            hp_rant: self.ship_hp.get(id).copied().unwrap_or(10000),
                            buff_list: self
                                .broken_ships
                                .contains(id)
                                .then_some(proto::BuffInfo {
                                    id: 1,
                                    stack: 1,
                                    ..Default::default()
                                })
                                .into_iter()
                                .collect(),
                        })
                        .collect(),
                    pos: proto::Chaptercellpos { row, column },
                    loss_flag: 0,
                    box_strategy_list: Vec::new(),
                    ship_strategy_list: Vec::new(),
                    strategy_ids: Vec::new(),
                    bullet: ammo,
                    start_pos: proto::Chaptercellpos { row: 4, column: 4 },
                    attach_list: Vec::new(),
                    damage_level: 0,
                    buff_list: Vec::new(),
                    commander_list: self
                        .fleet_commanders
                        .get(&id)
                        .into_iter()
                        .flatten()
                        .map(|&(pos, id)| proto::Commandersinfo { pos, id })
                        .collect(),
                    kill_count: 0,
                    cmd_collection: Some(super::sector::salvage_info(self, id).cmd_collection),
                    bullet_max: ammo,
                }
            })
            .collect();
        proto::Worldinfo {
            map_id: self.map_id,
            time: Some(if self.activate_time == 0 {
                self.last_recover_timestamp
            } else {
                self.activate_time
            }),
            group_list: if self.map_id == 0 { Vec::new() } else { groups },
            round: Some(self.round),
            task_finish_count: Some(self.task_finish_count),
            task_list: self
                .tasks
                .iter()
                .map(|task| proto::TaskInfo {
                    id: task.id,
                    progress: task.progress,
                    accept_time: task.accept_time,
                    submite_time: task.submit_time,
                    event_map_id: task.event_map_id,
                })
                .collect(),
            submarine_state: u32::from(self.submarine_support),
            item_list: self
                .world_items
                .iter()
                .map(|(id, count)| proto::WorldItemInfo {
                    id: *id,
                    count: *count,
                })
                .collect(),
            goods_list: self
                .newshop_buys
                .iter()
                .map(|(&id, &count)| proto::GoodsInfo {
                    id,
                    count,
                    index: 0,
                })
                .collect(),
            action_power: self.action_power,
            action_power_extra: self.action_power_extra,
            last_recover_timestamp: self.last_recover_timestamp,
            action_power_fetch_count: self.exchange_count,
            last_change_group_timestamp: self.expired_time,
            enter_map_id: self.enter_map_id,
            cd_list: self
                .order_times
                .iter()
                .map(|(id, time)| proto::Idtimeinfo {
                    id: *id,
                    time: *time,
                })
                .collect(),
            buff_list: self
                .world_buffs
                .iter()
                .map(|(id, stack)| proto::BuffInfo {
                    id: *id,
                    stack: *stack,
                    timestamp: self.last_recover_timestamp,
                    round: 0,
                    step: 0,
                })
                .collect(),
            chapter_list: if self.map_id == 0 {
                Vec::new()
            } else {
                vec![proto::Worldmapid {
                    random_id: self.map_id,
                    template_id: self.template(),
                }]
            },
            sairen_chapter: self.sairen_chapters.clone(),
            month_boss: Vec::new(),
            random_map_id_list_by_auto: Vec::new(),
        }
    }

    pub(crate) fn fleet_position(&self, id: u32) -> (u32, u32) {
        self.fleet_positions
            .get(&id)
            .copied()
            .unwrap_or((self.row, self.column))
    }

    pub(crate) fn fleet_exists(&self, id: u32) -> bool {
        self.world_fleets.contains_key(&id) || (self.world_fleets.is_empty() && id == 1)
    }

    fn battle_enemy(&self) -> Option<(u32, (u32, u32))> {
        if self.tutorial_enemy_defeated {
            return None;
        }
        match self.map_id {
            TUTORIAL_MAP => Some((TUTORIAL_ENEMY, TUTORIAL_ENEMY_POSITION)),
            world_intro::TRAINING_MAP if self.map_template == 2020 => {
                Some((world_intro::TRAINING_ENEMY, world_intro::TRAINING_CELL))
            }
            _ => None,
        }
    }

    pub(crate) fn has_scripted_battle(&self) -> bool {
        self.map_id == TUTORIAL_MAP || self.map_template == 2020
    }

    pub(crate) fn tutorial_battle(&self, enemy: u32, ships: &[u32]) -> bool {
        let Some((expected, position)) = self.battle_enemy() else {
            return false;
        };
        enemy == expected
            && !ships.is_empty()
            && self.world_fleets.iter().any(|(&id, fleet)| {
                self.fleet_position(id) == position && ships.iter().all(|ship| fleet.contains(ship))
            })
    }

    pub(crate) fn settle_tutorial_battle(
        &mut self,
        enemy: u32,
        score: u32,
        stats: &[proto::Statisticsinfo],
    ) -> Option<proto::Sc40004> {
        let ships = stats.iter().map(|stat| stat.ship_id).collect::<Vec<_>>();
        if !self.tutorial_battle(enemy, &ships) {
            return None;
        }
        for stat in stats {
            if stat.hp_rest == 0 {
                self.broken_ships.insert(stat.ship_id);
                self.ship_hp.insert(stat.ship_id, 1000);
            } else {
                self.ship_hp.insert(stat.ship_id, stat.hp_rest.min(10000));
            }
        }
        let mut response = proto::Sc40004 {
            mvp: stats
                .iter()
                .max_by_key(|stat| stat.damage_cause)
                .map_or(0, |stat| stat.ship_id),
            ..Default::default()
        };
        if score > 1 {
            if self.map_id == TUTORIAL_MAP {
                world_intro::hornet_finished(self, TUTORIAL_ENEMY_POSITION);
            } else {
                world_intro::training_finished(self);
            }
            *self.world_items.entry(100).or_default() += 20;
            response.drop_info.push(proto::Dropinfo {
                r#type: 12,
                id: 100,
                number: 20,
            });
        }
        Some(response)
    }

    pub(crate) fn grid(&self, data: Option<&GameData>) -> BTreeMap<(u32, u32), bool> {
        if self.map_template != 0
            && let Some(grids) = data
                .and_then(|data| data.world_config("world_chapter_template", self.map_template))
                .and_then(|row| row["grids"].as_array())
        {
            return grids
                .iter()
                .filter_map(|row| {
                    Some((
                        (row[0].as_u64()? as u32, row[1].as_u64()? as u32),
                        row[2].as_bool()?,
                    ))
                })
                .collect();
        }
        (0..=MAP_MAX_ROW)
            .flat_map(|row| {
                (0..=MAP_MAX_COLUMN)
                    .map(move |column| ((row, column), tutorial_cell_exists(row, column)))
            })
            .collect()
    }

    pub(crate) fn map_with_data(&self, data: Option<&GameData>) -> proto::Mapinfo {
        let cell_list = self
            .grid(data)
            .into_iter()
            .filter(|(pos, discovered)| *discovered || self.discovered_cells.contains(pos))
            .map(|((row, column), _)| proto::Chaptercellinfo {
                pos: proto::Chaptercellpos { row, column },
                discovered: Some(1),
            })
            .collect();
        proto::Mapinfo {
            id: proto::Worldmapid {
                random_id: self.map_id,
                template_id: self.template(),
            },
            cell_list,
            state_flag: [
                self.sectors
                    .get(&self.map_id)
                    .is_some_and(|sector| sector.secured)
                    .then_some(1),
                self.map_vision.then_some(2),
                self.map_revealed.then_some(3),
            ]
            .into_iter()
            .flatten()
            .collect(),
            land_list: Vec::new(),
            pos_list: {
                let mut cells: BTreeMap<(u32, u32), Vec<proto::Worlditeminfo>> = BTreeMap::new();
                let ids: Vec<u32> = if self.world_fleets.is_empty() {
                    vec![1]
                } else {
                    self.world_fleets.keys().copied().collect()
                };
                for id in ids {
                    cells
                        .entry(self.fleet_position(id))
                        .or_default()
                        .push(proto::Worlditeminfo {
                            item_type: 13,
                            item_id: Some(id),
                            item_flag: None,
                            item_data: None,
                            buff_list: Vec::new(),
                            boss_hp: None,
                            effect_list: Vec::new(),
                        });
                }
                if let Some((enemy, position)) = self.battle_enemy() {
                    cells
                        .entry(position)
                        .or_default()
                        .push(proto::Worlditeminfo {
                            item_type: 6,
                            item_id: Some(enemy),
                            item_flag: Some(0),
                            item_data: Some(1),
                            ..Default::default()
                        });
                }
                super::sector::attachments(self, data, &mut cells);
                if let Some(event) = &self.intro_event {
                    let (position, attachment) = event.attachment();
                    cells.entry(position).or_default().push(attachment);
                }
                cells
                    .into_iter()
                    .map(|((row, column), item_list)| proto::Worldposinfo {
                        pos: proto::Chaptercellpos { row, column },
                        item_list,
                    })
                    .collect()
            },
        }
    }
}

pub struct WorldState;
impl Packet for WorldState {
    const REQUEST: u16 = 33000;
    const RESPONSE: u16 = 33001;
    type Request = proto::Cs33000;
    type Response = proto::Sc33001;
}

pub(crate) fn order_cost(
    data: Option<&GameData>,
    key: &str,
    fallback: [u32; 2],
    now: u32,
    last: u32,
) -> u32 {
    let values = data
        .and_then(|data| data.gameset(key))
        .and_then(|e| e.description.as_ref());
    let value = |i: usize| {
        values
            .and_then(|values| values.get(i))
            .and_then(|v| v.as_u64())
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(fallback[i])
    };
    let duration = value(1);
    if last == 0 || duration == 0 {
        return 0;
    }
    (u64::from(value(0)) * u64::from(duration.saturating_sub(now.saturating_sub(last)))
        / u64::from(duration)) as u32
}

pub struct WorldActivate;
impl Packet for WorldActivate {
    const REQUEST: u16 = 33101;
    const RESPONSE: u16 = 33102;
    type Request = proto::Cs33101;
    type Response = proto::Sc33102;
}

pub struct WorldMapOp;
impl Packet for WorldMapOp {
    const REQUEST: u16 = 33103;
    const RESPONSE: u16 = 33104;
    type Request = proto::Cs33103;
    type Response = proto::Sc33104;
}

pub struct WorldMapReq;
impl Packet for WorldMapReq {
    const REQUEST: u16 = 33106;
    const RESPONSE: u16 = 33107;
    type Request = proto::Cs33106;
    type Response = proto::Sc33107;
}

pub struct WorldStaminaExchange;
impl Packet for WorldStaminaExchange {
    const REQUEST: u16 = 33108;
    const RESPONSE: u16 = 33109;
    type Request = proto::Cs33108;
    type Response = proto::Sc33109;
}

fn count_info(activate_count: u32) -> proto::Countinfo {
    proto::Countinfo {
        step_count: 0,
        treasure_count: 0,
        task_progress: 0,
        activate_count,
        collection_list: Vec::new(),
    }
}

fn tutorial_cell_exists(row: u32, column: u32) -> bool {
    row <= MAP_MAX_ROW
        && column <= MAP_MAX_COLUMN
        && !matches!((row, column), (2, 1) | (3, 1) | (3, 2) | (3, 6))
}

fn map_path_with_grid(
    start: (u32, u32),
    target: (u32, u32),
    can_move: impl Fn((u32, u32)) -> bool,
) -> Option<Vec<proto::Chaptercellpos>> {
    if !can_move(start) || !can_move(target) {
        return None;
    }
    let mut previous = BTreeMap::new();
    let mut queue = VecDeque::from([start]);
    previous.insert(start, start);
    while let Some((row, column)) = queue.pop_front() {
        if (row, column) == target {
            break;
        }
        for next in [
            row.checked_sub(1).map(|next| (next, column)),
            Some((row + 1, column)),
            column.checked_sub(1).map(|next| (row, next)),
            Some((row, column + 1)),
        ]
        .into_iter()
        .flatten()
        {
            if can_move(next) && !previous.contains_key(&next) {
                previous.insert(next, (row, column));
                queue.push_back(next);
            }
        }
    }
    previous.contains_key(&target).then(|| {
        let mut path = Vec::new();
        let mut current = target;
        while current != start {
            path.push(proto::Chaptercellpos {
                row: current.0,
                column: current.1,
            });
            current = previous[&current];
        }
        path.reverse();
        path
    })
}

fn response(commander_level: u32, progress: Option<&WorldProgress>) -> proto::Sc33001 {
    let world = progress.map_or_else(
        || proto::Worldinfo {
            map_id: 0,
            time: None,
            group_list: Vec::new(),
            round: None,
            task_finish_count: None,
            task_list: Vec::new(),
            submarine_state: 0,
            item_list: Vec::new(),
            goods_list: Vec::new(),
            action_power: 0,
            action_power_extra: 0,
            last_recover_timestamp: 0,
            action_power_fetch_count: 0,
            last_change_group_timestamp: 0,
            enter_map_id: 0,
            cd_list: Vec::new(),
            buff_list: Vec::new(),
            chapter_list: Vec::new(),
            sairen_chapter: Vec::new(),
            month_boss: Vec::new(),
            random_map_id_list_by_auto: Vec::new(),
        },
        WorldProgress::info,
    );
    proto::Sc33001 {
        world: Some(world),
        is_world_open: u32::from(commander_level >= WORLD_UNLOCK_LEVEL),
        port_list: Vec::new(),
        camp: progress.map_or(0, |world| world.camp),
        target_list: Vec::new(),
        target_fetch_list: Vec::new(),
        count_info: {
            let mut count = count_info(progress.map_or(0, WorldProgress::activation_count));
            count.task_progress = progress.map_or(0, |world| world.progress);
            count
        },
        out_shop_buy_list: Vec::new(),
        clean_chapter: progress.map_or_else(Vec::new, |world| {
            world
                .sectors
                .iter()
                .filter_map(|(&id, sector)| sector.secured.then_some(id))
                .collect()
        }),
        chapter_award: progress.map_or_else(Vec::new, |world| {
            world
                .sectors
                .iter()
                .filter(|(_, sector)| sector.secured && sector.award != 0)
                .map(|(&id, sector)| proto::Chapterawardinfo {
                    id,
                    award: sector.award,
                    flag: u32::from(!sector.award_claimed),
                })
                .collect()
        }),
        fleet_list: progress.map_or_else(Vec::new, |world| {
            world
                .world_fleets
                .iter()
                .map(|(id, ships)| proto::Fleetinfo {
                    id: *id,
                    ship_list: ships.clone(),
                    commanders: world
                        .fleet_commanders
                        .get(id)
                        .into_iter()
                        .flatten()
                        .map(|&(pos, id)| proto::Commandersinfo { pos, id })
                        .collect(),
                })
                .collect()
        }),
        new_flag_port_list: Vec::new(),
        global_flag_list: progress.map_or_else(Vec::new, |world| world.global_flags.clone()),
    }
}

pub(crate) fn login_state(level: u32, progress: Option<&WorldProgress>) -> proto::Sc33114 {
    proto::Sc33114 {
        is_world_open: u32::from(level >= WORLD_UNLOCK_LEVEL),
        ship_id_list: progress.map_or_else(Vec::new, |world| world.ship_ids.clone()),
        cmd_id_list: progress.map_or_else(Vec::new, |world| {
            world
                .fleet_commanders
                .values()
                .flatten()
                .map(|&(_, id)| id)
                .collect()
        }),
        progress: progress.map_or(0, |world| world.progress),
    }
}

fn recover_world(ctx: &crate::network::router::Ctx<'_>, world: &mut WorldProgress) {
    let interval = ctx
        .gamedata
        .and_then(|data| data.gameset("world_movepower_recovery_interval"))
        .and_then(|entry| u32::try_from(entry.key_value).ok())
        .filter(|value| *value > 0)
        .unwrap_or(WORLD_RECOVERY_INTERVAL);
    let monday = ctx
        .snapshot
        .and_then(|snapshot| snapshot.frame(11002))
        .and_then(|frame| crate::wire::WireMessage::parse(&frame.payload))
        .and_then(|message| message.varint(2))
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(1_606_057_200);
    world.recover(ctx.clock.unix_seconds(), interval, monday);
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    _request: proto::Cs33000,
) -> Option<proto::Sc33001> {
    let base_level = ctx.snapshot?.authenticated_profile(commander.0)?.level;
    let (level, progress, delegated_maps, claimed_stars) = ctx
        .player_state?
        .write(Some(commander.0), |document| {
            if let Some(world) = document.world.as_mut() {
                recover_world(ctx, world);
                if world.map_id != 0
                    && let Some(data) = ctx.gamedata
                {
                    super::tasks::refresh_progress(world, data);
                    crate::world::tasks::update_strongholds(
                        world,
                        data,
                        commander.0,
                        ctx.clock.unix_seconds(),
                        &document.region,
                    );
                }
            }
            Ok::<_, ()>((
                document
                    .gm
                    .as_ref()
                    .and_then(|gm| gm.commander_level)
                    .unwrap_or(base_level),
                document.world.clone(),
                document
                    .chapter_auto_ops
                    .as_ref()
                    .map(|state| state.delegated_maps.iter().copied().collect())
                    .unwrap_or_default(),
                document.world_meta.as_ref().map_or_else(Vec::new, |state| {
                    state
                        .world_claimed_stars
                        .iter()
                        .map(|(&id, stars)| proto::WorldtargetFetch {
                            id,
                            star_list: stars.clone(),
                        })
                        .collect()
                }),
            ))
        })?
        .ok()?;
    let mut response = response(level, progress.as_ref());
    response.target_fetch_list = claimed_stars;
    if let Some(world) = response.world.as_mut() {
        world.random_map_id_list_by_auto = delegated_maps;
    }
    Some(response)
}

pub fn activate(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs33101,
) -> Option<proto::Sc33102> {
    let snapshot = ctx.snapshot?;
    let base_level = snapshot.authenticated_profile(commander.0)?.level;
    let count = ctx.player_state?.write(Some(commander.0), |document| {
        let level = document
            .gm
            .as_ref()
            .and_then(|gm| gm.commander_level)
            .unwrap_or(base_level);
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, document);
        let ship_ids = request
            .elite_fleet_list
            .iter()
            .flat_map(|fleet| fleet.ship_id_list.iter().copied())
            .collect::<Vec<_>>();
        if level < WORLD_UNLOCK_LEVEL
            || request.id == 0
            || request.enter_map_id == 0
            || ship_ids.is_empty()
            || ship_ids.len() > MAX_WORLD_SHIPS
            || request
                .elite_fleet_list
                .iter()
                .any(|fleet| fleet.ship_id_list.len() > 6 || fleet.commanders.len() > 2)
            || ship_ids.iter().any(|id| !roster.owned_ids().contains(id))
            || ship_ids
                .iter()
                .copied()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                != ship_ids.len()
        {
            return Err(());
        }
        let mut world = document.world.clone().unwrap_or_default();
        if world.map_id != 0 {
            return Err(());
        }
        world.activate_count = world.activation_count().saturating_add(1);
        world.activate_time = ctx.clock.unix_seconds();
        world.submarine_support = false;
        world.map_id = request.id;
        world.enter_map_id = request.enter_map_id;
        world.camp = request.camp;
        world.action_power = WORLD_MAX_STAMINA;
        world.last_recover_timestamp = ctx.clock.unix_seconds();
        world.expired_time =
            crate::world::tasks::next_world_month(ctx.clock.unix_seconds(), &document.region);
        world.row = 4;
        world.column = 4;
        world.world_fleets = request
            .elite_fleet_list
            .iter()
            .enumerate()
            .map(|(index, fleet)| (index as u32 + 1, fleet.ship_id_list.clone()))
            .collect();
        world.fleet_commanders = request
            .elite_fleet_list
            .iter()
            .enumerate()
            .map(|(index, fleet)| {
                (
                    index as u32 + 1,
                    fleet
                        .commanders
                        .iter()
                        .filter(|cat| cat.id != 0)
                        .map(|cat| (cat.pos, cat.id))
                        .collect(),
                )
            })
            .collect();
        world.active_fleet = 1;
        world.tutorial_enemy_defeated = false;
        world.fleet_positions = world
            .world_fleets
            .keys()
            .enumerate()
            .map(|(index, id)| (*id, (4, 4 + index as u32)))
            .collect();
        world.ship_ids = ship_ids;
        world.ship_hp.retain(|id, _| world.ship_ids.contains(id));
        world.broken_ships.retain(|id| world.ship_ids.contains(id));
        for id in &world.ship_ids {
            world.ship_hp.entry(*id).or_insert(10000);
        }
        document.world = Some(world.clone());
        Ok::<_, ()>(world)
    });
    match count? {
        Ok(world) => Some(proto::Sc33102 {
            result: 0,
            world: Some(world.info()),
            chapter_award: Vec::new(),
            count_info: proto::Countinfo {
                task_progress: world.progress,
                ..count_info(world.activation_count())
            },
            port_list: Vec::new(),
            new_flag_port_list: Vec::new(),
        }),
        Err(_) => Some(proto::Sc33102 {
            result: 1,
            world: None,
            chapter_award: Vec::new(),
            count_info: count_info(0),
            port_list: Vec::new(),
            new_flag_port_list: Vec::new(),
        }),
    }
}

pub fn map_request(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs33106,
) -> Option<proto::Sc33107> {
    let map = ctx
        .player_state?
        .write(Some(commander.0), |doc| {
            let world = doc
                .world
                .as_mut()
                .filter(|world| world.map_id == request.id && world.valid())
                .ok_or(())?;
            if let Some(data) = ctx.gamedata {
                super::sector::prepare(world, data);
            }
            Ok::<_, ()>(world.map_with_data(ctx.gamedata))
        })?
        .ok();
    Some(proto::Sc33107 {
        result: u32::from(map.is_none()),
        map,
        is_reset: Some(0),
    })
}

pub fn map_op(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs33103,
    gm_enabled: bool,
) -> Option<crate::network::router::Reply<proto::Sc33104>> {
    let mut response = proto::Sc33104 {
        result: 1,
        move_path: Vec::new(),
        drop_list: Vec::new(),
        enter_map_id: None,
        ship_update: Vec::new(),
        ai_act_list: Vec::new(),
        id: None,
        land_list: Vec::new(),
        group_update: Vec::new(),
        event_id: 0,
        pos_list: Vec::new(),
        action_power: None,
        action_power_extra: None,
        target_list: Vec::new(),
        cmd_collection_list: Vec::new(),
    };
    let mut task_updates = Vec::new();
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let submarine_ammo = (request.act == 9)
            .then(|| {
                let ships = document
                    .world
                    .as_ref()?
                    .world_fleets
                    .get(&request.group_id)?;
                if ships.is_empty() {
                    return None;
                }
                let (snapshot, data) = ctx.snapshot.zip(ctx.gamedata)?;
                let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, document);
                ships.iter().try_fold(0u32, |total, id| {
                    let bytes = roster.ship_bytes(*id)?;
                    let ship = proto::Shipinfo::decode(bytes.as_slice()).ok()?;
                    let stats = data.ship(ship.template_id)?;
                    matches!(stats.kind, Some(8 | 17)).then_some(total.saturating_add(stats.ammo))
                })
            })
            .flatten();
        let Some(world) = document.world.as_mut().filter(|world| world.valid()) else {
            return Ok::<_, ()>(false);
        };
        recover_world(ctx, world);
        if let Some(data) = ctx.gamedata {
            super::sector::prepare(world, data);
        }
        for id in world.world_fleets.keys() {
            world
                .fleet_positions
                .entry(*id)
                .or_insert((world.row, world.column));
        }
        let applied = match request.act {
            1 => {
                let (Some(row), Some(column)) = (request.act_arg_1, request.act_arg_2) else {
                    return Ok(false);
                };
                let id = if request.group_id == 0 {
                    world.active_fleet.max(1)
                } else {
                    request.group_id
                };
                if !world.fleet_exists(id) {
                    return Ok(false);
                }
                let grid = world.grid(ctx.gamedata);
                let Some(path) =
                    map_path_with_grid(world.fleet_position(id), (row, column), |cell| {
                        if world.map_template == 0 {
                            grid.get(&cell) == Some(&true)
                        } else {
                            grid.contains_key(&cell) && !(world.map_id == 1 && cell == (5, 2))
                        }
                    })
                else {
                    return Ok(false);
                };
                if path.is_empty() || path.len() > 30 {
                    return Ok(false);
                }
                world.round = world.round.saturating_add(1);
                world.fleet_positions.insert(id, (row, column));
                world.active_fleet = id;
                world.row = row;
                world.column = column;
                response.move_path = path;
                response.action_power = Some(world.action_power);
                response.action_power_extra = Some(world.action_power_extra);
                Ok(true)
            }
            9 => {
                let Some(ammo) =
                    submarine_ammo.filter(|_| world.map_id != 0 && !world.submarine_support)
                else {
                    return Ok(false);
                };
                let now = ctx.clock.unix_seconds();
                let cost = order_cost(
                    ctx.gamedata,
                    "world_instruction_submarine",
                    [40, 3600],
                    now,
                    world.order_times.get(&9).copied().unwrap_or(0),
                );
                if !world.spend_action_power(cost) {
                    response.result = 130;
                    return Ok(false);
                }
                world.submarine_support = true;
                world.submarine_ammo = Some((request.group_id, ammo));
                for id in &world.world_fleets[&request.group_id] {
                    world.ship_hp.insert(*id, 10_000);
                    world.broken_ships.remove(id);
                }
                world.order_times.insert(9, now);
                Ok(true)
            }
            20 | 21 => {
                let now = ctx.clock.unix_seconds();
                let (key, fallback) = if request.act == 20 {
                    (
                        "world_instruction_maintenance",
                        vec![WORLD_MAINTENANCE_COST],
                    )
                } else {
                    ("world_instruction_detect", WORLD_VISION_COST.to_vec())
                };
                let values = ctx
                    .gamedata
                    .and_then(|data| data.gameset(key))
                    .and_then(|entry| entry.description.as_ref())
                    .and_then(|value| value.as_array())
                    .map(|values| {
                        values
                            .iter()
                            .filter_map(|value| value.as_u64().and_then(|n| u32::try_from(n).ok()))
                            .collect::<Vec<_>>()
                    })
                    .filter(|values| !values.is_empty())
                    .unwrap_or(fallback);
                let mut cost = values[0];
                if request.act == 21 {
                    let duration = values.get(1).copied().unwrap_or(WORLD_VISION_COST[1]);
                    if duration > 0 {
                        let elapsed =
                            now.saturating_sub(world.order_times.get(&21).copied().unwrap_or(0));
                        cost = (u64::from(cost) * u64::from(duration.saturating_sub(elapsed))
                            / u64::from(duration)) as u32;
                    }
                }
                if world.action_power.saturating_add(world.action_power_extra) < cost {
                    response.result = 130;
                    return Ok(false);
                }
                let extra = world.action_power_extra;
                world.action_power_extra = extra.saturating_sub(cost);
                world.action_power = world
                    .action_power
                    .saturating_sub(cost.saturating_sub(extra));
                world.order_times.insert(request.act, now);
                if request.act == 20 {
                    for id in &world.ship_ids {
                        world.ship_hp.insert(*id, 10000);
                        world.broken_ships.remove(id);
                        response.ship_update.push(proto::Shipinchapter {
                            id: *id,
                            hp_rant: 10000,
                            buff_list: Vec::new(),
                        });
                    }
                } else {
                    world.map_vision = true;
                }
                response.action_power = Some(world.action_power);
                response.action_power_extra = Some(world.action_power_extra);
                Ok(true)
            }
            29 => {
                let id = request.group_id;
                if !world.fleet_exists(id) {
                    return Ok(false);
                }
                let position = world.fleet_position(id);
                world.active_fleet = id;
                world.row = position.0;
                world.column = position.1;
                Ok(true)
            }
            8 => {
                world.round = world.round.saturating_add(1);
                response.cmd_collection_list.extend(
                    world
                        .salvage
                        .keys()
                        .map(|&id| super::sector::salvage_info(world, id)),
                );
                if let Some(event) = &world.intro_event {
                    let (position, _) = event.attachment();
                    response.pos_list.extend(
                        world
                            .map_with_data(ctx.gamedata)
                            .pos_list
                            .into_iter()
                            .filter(|cell| (cell.pos.row, cell.pos.column) == position),
                    );
                }
                Ok(true)
            }
            12 => {
                for pos in &request.pos_list {
                    let cell = (pos.row, pos.column);
                    if pos.row <= world.last_row()
                        && pos.column <= world.last_column()
                        && !world.discovered_cells.contains(&cell)
                    {
                        world.discovered_cells.push(cell);
                    }
                }
                Ok(true)
            }
            10 if world_intro::event(world, &request, &mut response, ctx.gamedata) => {
                world.world_task_events.insert(response.event_id);
                Ok(true)
            }
            2 | 10 | 25 | 26 | 28 => {
                let Some(data) = ctx.gamedata else {
                    return Err(());
                };
                super::sector::operation(world, &request, &mut response, data).ok_or(())?;
                Ok(true)
            }
            13 => Ok(ctx.gamedata.is_some_and(|data| {
                if world_intro::travel(world, data, &request, &mut response) {
                    super::sector::prepare(world, data);
                    true
                } else {
                    false
                }
            })),
            27 => Ok(world.map_id == 1 && world.map_template == 1001001),
            14 => {
                let id = request.group_id;
                if !world.fleet_exists(id) {
                    return Ok(false);
                }
                let (row, column) = world.fleet_position(id);
                let enemy = world
                    .battle_enemy()
                    .and_then(|(enemy, pos)| (pos == (row, column)).then_some(enemy));
                let normal_enemy = world
                    .sectors
                    .get(&world.map_id)
                    .is_some_and(|sector| sector.enemies.values().any(|&pos| pos == (row, column)));
                if enemy.is_none() && !normal_enemy {
                    return Ok(false);
                }
                let grid = world.grid(ctx.gamedata);
                let Some((end_row, end_column)) = [
                    (row, column.saturating_sub(1)),
                    (row.saturating_sub(1), column),
                    (row + 1, column),
                    (row, column + 1),
                ]
                .into_iter()
                .find(|&(r, c)| {
                    grid.get(&(r, c)) == Some(&true)
                        && !world.fleet_positions.values().any(|&pos| pos == (r, c))
                        && !world
                            .sectors
                            .get(&world.map_id)
                            .is_some_and(|sector| sector.enemies.values().any(|&pos| pos == (r, c)))
                }) else {
                    return Ok(false);
                };
                world.fleet_positions.insert(id, (end_row, end_column));
                if world.active_fleet == id {
                    world.row = end_row;
                    world.column = end_column;
                }
                let start = proto::Chaptercellpos { row, column };
                let end = proto::Chaptercellpos {
                    row: end_row,
                    column: end_column,
                };
                if enemy == Some(TUTORIAL_ENEMY) {
                    world_intro::hornet_finished(world, (end_row, end_column));
                }
                response.pos_list = world
                    .map_with_data(ctx.gamedata)
                    .pos_list
                    .into_iter()
                    .filter(|cell| cell.pos == start || cell.pos == end)
                    .collect();
                if !response.pos_list.iter().any(|cell| cell.pos == start) {
                    response.pos_list.push(proto::Worldposinfo {
                        pos: start.clone(),
                        item_list: Vec::new(),
                    });
                }
                response.ai_act_list.push(proto::AiAct {
                    ai_pos: start.clone(),
                    r#type: 13,
                    move_path: vec![end],
                    pos_list: response.pos_list.clone(),
                    ..Default::default()
                });
                Ok(true)
            }
            99 if gm_enabled => Ok(world.map_id != 0 && world.fleet_exists(request.group_id)),
            _ => Ok(false),
        };
        if matches!(applied, Ok(true))
            && let Some(data) = ctx.gamedata
        {
            task_updates = super::tasks::refresh_progress(world, data);
        }
        applied
    })?;
    if matches!(result, Ok(true)) {
        response.result = 0;
    }
    let reply = crate::network::router::Reply::from(response);
    Some(if matches!(result, Ok(true)) && !task_updates.is_empty() {
        reply.with_push(
            33203,
            &proto::Sc33203 {
                update_list: task_updates,
            },
        )
    } else {
        reply
    })
}

pub fn stamina_exchange(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs33108,
) -> Option<proto::Sc33109> {
    let ok = ctx.player_state?.write(Some(commander.0), |document| {
        let Some(world) = document.world.as_mut().filter(|world| world.valid()) else {
            return Err(());
        };
        recover_world(ctx, world);
        let index = usize::try_from(world.exchange_count).map_err(|_| ())?;
        let (Some(cost), Some(gain)) = (
            WORLD_EXCHANGE_COSTS.get(index),
            WORLD_EXCHANGE_VALUES.get(index),
        ) else {
            return Err(());
        };
        if request.r#type != 1 {
            return Err(());
        }
        let snapshot = ctx.snapshot.ok_or(())?;
        let resources = snapshot.frame(11003).ok_or(())?;
        let items = snapshot.frame(15001).ok_or(())?;
        let inventory =
            crate::inventory::ledger::Inventory::from_login(&resources.payload, &items.payload)
                .ok_or(())?;
        let ledger = document.inventory.clone().unwrap_or_default();
        if inventory.effective(&ledger).balance(
            crate::inventory::ledger::DropKind::Resource,
            WORLD_RESOURCE_OIL,
        ) < u64::from(*cost)
        {
            return Err(());
        }
        let delta = crate::inventory::ledger::Delta {
            kind: crate::inventory::ledger::DropKind::Resource,
            id: WORLD_RESOURCE_OIL,
            amount: -i64::from(*cost),
        };
        document
            .inventory
            .get_or_insert_with(Default::default)
            .deltas
            .push(delta);
        let total = world.action_power.saturating_add(world.action_power_extra);
        let new_total = total.saturating_add(*gain);
        world.action_power = new_total.min(WORLD_MAX_STAMINA);
        world.action_power_extra = new_total.saturating_sub(WORLD_MAX_STAMINA);
        world.exchange_count += 1;
        Ok::<_, ()>(())
    });
    Some(proto::Sc33109 {
        result: u32::from(!matches!(ok, Some(Ok(())))),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    impl WorldProgress {
        fn map(&self) -> proto::Mapinfo {
            self.map_with_data(None)
        }
    }

    fn map_path(start: (u32, u32), target: (u32, u32)) -> Option<Vec<proto::Chaptercellpos>> {
        map_path_with_grid(start, target, |(row, column)| {
            tutorial_cell_exists(row, column)
        })
    }
    use prost::Message;

    #[test]
    fn world_recovery_respects_interval_and_server_week() {
        let monday = 1_606_057_200;
        let mut world = WorldProgress {
            action_power: 100,
            last_recover_timestamp: monday + 300,
            exchange_count: 2,
            ..WorldProgress::default()
        };
        world.recover(monday + 1500, 600, monday);
        assert_eq!(
            (
                world.action_power,
                world.last_recover_timestamp,
                world.exchange_count
            ),
            (102, monday + 1500, 2)
        );
        world.recover(monday + WORLD_WEEK_SECONDS, 600, monday);
        assert_eq!((world.action_power, world.exchange_count), (200, 0));
    }

    #[test]
    fn world_activation_projection_and_map_are_client_ready() {
        let world = WorldProgress {
            map_id: 5,
            enter_map_id: 2,
            camp: 1,
            action_power: 200,
            last_recover_timestamp: 123,
            row: 4,
            column: 4,
            ship_ids: vec![10, 11],
            ..WorldProgress::default()
        };
        assert!(world.valid());
        assert_eq!(world.info().group_list[0].ship_list.len(), 2);
        assert_eq!(world.map().cell_list.len(), 46);
        assert_eq!(world.map().id.random_id, 5);
        assert_eq!(map_path((4, 4), (4, 7)).unwrap().len(), 3);
        assert!(map_path((4, 4), (3, 2)).is_none());
    }
    #[test]
    fn world_full_state_has_required_empty_world_fields_and_lua_unlock_boundary() {
        let locked = response(59, None);
        let unlocked = response(60, None);
        assert_eq!(locked.is_world_open, 0);
        assert_eq!(unlocked.is_world_open, 1);
        let decoded = proto::Sc33001::decode(unlocked.encode_to_vec().as_slice()).unwrap();
        let world = decoded.world.unwrap();
        assert_eq!(world.map_id, 0);
        assert_eq!(world.action_power, 0);
        assert_eq!(decoded.count_info.activate_count, 0);
    }
}
