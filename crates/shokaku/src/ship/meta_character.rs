use crate::{
    inventory::ledger::{Cost, DropKind, Inventory, Ledger},
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::{
        Cs63303, Cs63305, Cs63307, Cs63309, Cs63311, Cs63313, Cs63317, Cs63319, Cs70003,
        FinishTask, MetaSkillSimpleInfo, Sc12001, Sc12010, Sc63304, Sc63306, Sc63308, Sc63310,
        Sc63312, Sc63314, Sc63318, Sc63320, Sc70004, Shipinfo, SkillExp,
    },
};
use prost::Message;
use serde::{Deserialize, Serialize};

const INVALID: u32 = 1;
const META_SKILL_SWITCHES_PER_DAY: u32 = 1;
const SERVER_DAY_OFFSET: u32 = 8 * 60 * 60;
const META_SKILL_DAILY_EXP_MAX: u32 = 30_000;
const META_SKILL_DOUBLE_EXP_MAX: u32 = 9_000;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetaTacticsState {
    #[serde(default)]
    pub selected_skill: u32,
    #[serde(default)]
    pub day: u32,
    #[serde(default)]
    pub switches_used: u32,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub skill_exp: std::collections::BTreeMap<u32, u32>,
    #[serde(default)]
    pub day_exp: u32,
    #[serde(default)]
    pub double_exp: u32,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub task_counts: std::collections::BTreeMap<u32, std::collections::BTreeMap<u32, u32>>,
}

impl MetaTacticsState {
    fn reset_day(&mut self, today: u32) {
        if self.day != today {
            self.day = today;
            self.switches_used = 0;
            self.day_exp = 0;
            self.double_exp = 0;
            self.task_counts.clear();
        }
    }

    pub fn valid(&self) -> bool {
        self.switches_used <= 10
            && self.skill_exp.len() <= 64
            && self
                .skill_exp
                .values()
                .all(|exp| *exp <= META_SKILL_DAILY_EXP_MAX)
            && self.day_exp <= META_SKILL_DAILY_EXP_MAX
            && self.double_exp <= META_SKILL_DOUBLE_EXP_MAX
            && self.task_counts.len() <= 64
            && self.task_counts.values().all(|rows| rows.len() <= 256)
            && (self.selected_skill > 0 || !self.skill_exp.is_empty())
    }
}

pub struct Energy;
impl Packet for Energy {
    const REQUEST: u16 = 63303;
    const RESPONSE: u16 = 63304;
    type Request = Cs63303;
    type Response = Sc63304;
}

pub struct EnergyLegacy;
impl Packet for EnergyLegacy {
    const REQUEST: u16 = 4467;
    const RESPONSE: u16 = 4468;
    type Request = Cs70003;
    type Response = Sc70004;
}

pub struct ShipInfo;
impl Packet for ShipInfo {
    const REQUEST: u16 = 63305;
    const RESPONSE: u16 = 63306;
    type Request = Cs63305;
    type Response = Sc63306;
}

pub struct Switch;
impl Packet for Switch {
    const REQUEST: u16 = 63307;
    const RESPONSE: u16 = 63308;
    type Request = Cs63307;
    type Response = Sc63308;
}

pub struct LevelUp;
impl Packet for LevelUp {
    const REQUEST: u16 = 63309;
    const RESPONSE: u16 = 63310;
    type Request = Cs63309;
    type Response = Sc63310;
}

pub struct Unlock;
impl Packet for Unlock {
    const REQUEST: u16 = 63311;
    const RESPONSE: u16 = 63312;
    type Request = Cs63311;
    type Response = Sc63312;
}

pub struct TacticsInfo;
impl Packet for TacticsInfo {
    const REQUEST: u16 = 63313;
    const RESPONSE: u16 = 63314;
    type Request = Cs63313;
    type Response = Sc63314;
}

pub struct TacticsDetails;
impl Packet for TacticsDetails {
    const REQUEST: u16 = 63317;
    const RESPONSE: u16 = 63318;
    type Request = Cs63317;
    type Response = Sc63318;
}

pub struct QuickTactics;
impl Packet for QuickTactics {
    const REQUEST: u16 = 63319;
    const RESPONSE: u16 = 63320;
    type Request = Cs63319;
    type Response = Sc63320;
}

pub(super) fn owned_ship(ctx: &Ctx<'_>, commander: Commander, ship_id: u32) -> Option<Shipinfo> {
    let snapshot = ctx.snapshot?;
    ctx.player_state?.read(Some(commander.0), |doc| {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        let bytes = roster.ship_bytes(ship_id)?;
        let bytes = crate::login::snapshot::normalize_snapshot_ship(&bytes)?;
        Shipinfo::decode(bytes.as_slice()).ok()
    })?
}

fn meta<'a>(
    ctx: &Ctx<'a>,
    commander: Commander,
    ship_id: u32,
) -> Option<(Shipinfo, &'a crate::player::gamedata::GameData)> {
    let ship = owned_ship(ctx, commander, ship_id)?;
    let data = ctx.gamedata?;
    data.is_meta(ship.template_id).then_some((ship, data))
}

fn number(row: &serde_json::Value, field: &str) -> Option<u32> {
    u32::try_from(row.get(field)?.as_u64()?).ok()
}

pub fn energy(ctx: &Ctx<'_>, commander: Commander, req: Cs63303) -> Option<Sc63304> {
    let Some((mut ship, data)) = meta(ctx, commander, req.ship_id) else {
        return Some(Sc63304 { result: INVALID });
    };
    let Some(row) = data.meta_breakout_row(ship.template_id) else {
        return Some(Sc63304 { result: INVALID });
    };
    let (
        Some(next_id),
        Some(level),
        Some(required_repair),
        Some(gold),
        Some(item_id),
        Some(item_num),
    ) = (
        number(row, "breakout_id"),
        number(row, "level"),
        number(row, "repair"),
        number(row, "gold"),
        number(row, "item1"),
        number(row, "item1_num"),
    )
    else {
        return Some(Sc63304 { result: INVALID });
    };
    if next_id == 0 || ship.level < level {
        return Some(Sc63304 { result: INVALID });
    }
    let repairs = ctx.player_state?.read(Some(commander.0), |doc| {
        doc.meta_ship_repairs
            .get(&ship.id)
            .cloned()
            .unwrap_or_else(|| ship.meta_repair_list.clone())
    })?;
    let repair_exp: u32 = repairs
        .iter()
        .filter_map(|id| data.meta_repair(*id))
        .map(|r| r.repair_exp)
        .sum();
    if repair_exp < required_repair {
        return Some(Sc63304 { result: INVALID });
    }
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::starting(snapshot)?;
    let costs = [
        (gold > 0).then_some(Cost {
            kind: DropKind::Resource,
            id: 1,
            count: u64::from(gold),
        }),
        (item_num > 0).then_some(Cost {
            kind: DropKind::Item,
            id: item_id,
            count: u64::from(item_num),
        }),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let ledger = doc.inventory.get_or_insert_with(Ledger::default);
        *ledger = inventory.spend(ledger, &costs).map_err(|_| ())?;
        let old_template = data.ship_template(ship.template_id).ok_or(())?;
        let new_template = data.ship_template(next_id).ok_or(())?;
        for skill in &new_template.buff_list {
            if !ship
                .skill_id_list
                .iter()
                .any(|entry| entry.skill_id == *skill)
            {
                ship.skill_id_list.push(crate::proto::Shipskill {
                    skill_id: *skill,
                    skill_lv: 1,
                    skill_exp: 0,
                });
            }
        }
        ship.skill_id_list.retain(|entry| {
            new_template.buff_list.contains(&entry.skill_id)
                || !old_template.buff_list.contains(&entry.skill_id)
        });
        ship.template_id = next_id;
        ship.max_level = new_template
            .max_level
            .unwrap_or(ship.max_level)
            .max(ship.max_level);
        doc.write_meta_ship(ship.id, ship.encode_to_vec())
            .ok_or(())?;
        Ok::<_, ()>(())
    })?;
    Some(Sc63304 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

pub fn energy_legacy(ctx: &Ctx<'_>, commander: Commander, req: Cs70003) -> Option<Sc70004> {
    let response = energy(ctx, commander, Cs63303 { ship_id: req.id })?;
    Some(Sc70004 {
        result: response.result,
    })
}

pub fn ship_info(ctx: &Ctx<'_>, commander: Commander, req: Cs63305) -> Option<Sc63306> {
    let snapshot = ctx.snapshot?;
    for frame in snapshot.frames() {
        let ships = match frame.packet_id {
            12001 => Sc12001::decode(frame.payload.as_slice()).ok()?.shiplist,
            12010 => Sc12010::decode(frame.payload.as_slice()).ok()?.ship_list,
            _ => continue,
        };
        if let Some(ship) = ships.into_iter().find(|ship| {
            ship.template_id / 10 == req.meta_id
                && ctx.gamedata.is_some_and(|d| d.is_meta(ship.template_id))
        }) {
            let ship = owned_ship(ctx, commander, ship.id)?;
            return Some(Sc63306 {
                result: 0,
                ship: Some(ship),
            });
        }
    }
    Some(Sc63306 {
        result: INVALID,
        ship: None,
    })
}

fn day(ctx: &Ctx<'_>) -> u32 {
    ctx.clock.unix_seconds().saturating_add(SERVER_DAY_OFFSET) / 86_400
}

pub(crate) fn record_battle_training(
    ctx: &Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    request: &crate::proto::Cs40003,
    world: bool,
    level: u64,
) -> Vec<crate::proto::SkillInfo> {
    if doc.meta_tactics.is_empty() {
        return Vec::new();
    }
    let groups = {
        let (Some(snapshot), Some(data)) = (ctx.snapshot, ctx.gamedata) else {
            return Vec::new();
        };
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        request
            .statistics
            .iter()
            .filter_map(|stat| {
                let ship = roster.ship(stat.ship_id)?;
                Some(data.ship_template(ship.template_id)?.group_type)
            })
            .collect::<std::collections::BTreeSet<_>>()
    };
    let kills = u32::try_from(request.kill_id_list.len()).unwrap_or(u32::MAX);
    let target = |rule: &serde_json::Value, field: &str| {
        rule[field]
            .as_u64()
            .or_else(|| rule[field].as_str()?.parse().ok())
            .unwrap_or(0)
    };
    record_training(ctx, doc, |rule| {
        let group = target(rule, "target_id_2");
        let meets_target = level >= target(rule, "target_id")
            && (group == 0 || u32::try_from(group).is_ok_and(|group| groups.contains(&group)));
        match (world, rule["sub_type"].as_u64()) {
            (false, Some(20 | 180)) | (true, Some(302)) if meets_target => 1,
            (false, Some(11)) | (true, Some(300)) => kills,
            _ => 0,
        }
    })
}

pub(crate) fn record_training(
    ctx: &Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    amount: impl Fn(&serde_json::Value) -> u32,
) -> Vec<crate::proto::SkillInfo> {
    let mut gained = Vec::new();
    let (Some(snapshot), Some(data)) = (ctx.snapshot, ctx.gamedata) else {
        return gained;
    };
    let trained = {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
        doc.meta_tactics
            .iter()
            .filter_map(|(&id, state)| {
                let ship = Shipinfo::decode(roster.ship_bytes(id)?.as_slice()).ok()?;
                let skill = ship
                    .skill_id_list
                    .into_iter()
                    .find(|skill| skill.skill_id == state.selected_skill)?;
                (skill.skill_lv > 0 && skill.skill_lv < data.skill(skill.skill_id)?.max_level)
                    .then_some((id, skill))
            })
            .collect::<Vec<_>>()
    };
    for (id, skill) in trained {
        let Some(config) = data.meta_skill_task(skill.skill_id, skill.skill_lv) else {
            continue;
        };
        let Some(tasks) = config["skill_levelup_task"].as_array() else {
            continue;
        };
        let state = doc
            .meta_tactics
            .get_mut(&id)
            .expect("selected tactics state");
        state.reset_day(day(ctx));
        let mut added = 0u32;
        for task in tasks {
            let Some(task_id) = task[0].as_u64().and_then(|id| u32::try_from(id).ok()) else {
                continue;
            };
            let Some(rule) = data.world_config("task_meta_data_template", task_id) else {
                continue;
            };
            let limit = task[1]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(0);
            let reward = task[2]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(0);
            let count = amount(rule);
            if count == 0 || reward == 0 {
                continue;
            }
            let saved = state
                .task_counts
                .entry(skill.skill_id)
                .or_default()
                .entry(task_id)
                .or_default();
            let count = if limit == 0 {
                count
            } else {
                count.min(limit.saturating_sub(*saved))
            };
            *saved = saved.saturating_add(count);
            let base = reward
                .saturating_mul(count)
                .min(META_SKILL_DAILY_EXP_MAX - state.day_exp);
            let bonus = base
                .min(META_SKILL_DOUBLE_EXP_MAX - state.double_exp)
                .min(META_SKILL_DAILY_EXP_MAX - state.day_exp - base);
            state.day_exp += base + bonus;
            state.double_exp += bonus;
            added = added.saturating_add(base + bonus);
            let exp = state
                .skill_exp
                .entry(skill.skill_id)
                .or_insert(skill.skill_exp);
            *exp = exp
                .saturating_add(base + bonus)
                .min(number(config, "need_exp").unwrap_or(META_SKILL_DAILY_EXP_MAX));
        }
        if added > 0 {
            gained.push(crate::proto::SkillInfo {
                ship_id: id,
                skill_id: skill.skill_id,
                skill_level: skill.skill_lv,
                skill_exp: state.skill_exp.get(&skill.skill_id).copied().unwrap_or(0),
                day_exp: state.day_exp,
                add_exp: added,
            });
        }
    }
    gained
}

pub fn switch(ctx: &Ctx<'_>, commander: Commander, req: Cs63307) -> Option<Sc63308> {
    let Some((ship, data)) = meta(ctx, commander, req.ship_id) else {
        return Some(Sc63308 {
            result: INVALID,
            switch_cnt: 0,
        });
    };
    let skill = ship
        .skill_id_list
        .iter()
        .find(|entry| entry.skill_id == req.skill_id);
    let valid_skill = skill.is_some_and(|entry| {
        entry.skill_lv != 0
            && data
                .skill(req.skill_id)
                .is_some_and(|template| entry.skill_lv < template.max_level)
    });
    if !valid_skill {
        return Some(Sc63308 {
            result: INVALID,
            switch_cnt: 0,
        });
    }
    let current_day = day(ctx);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let tactics = doc.meta_tactics.entry(req.ship_id).or_default();
        tactics.reset_day(current_day);
        if tactics.selected_skill != req.skill_id {
            if tactics.switches_used >= META_SKILL_SWITCHES_PER_DAY {
                return Err(());
            }
            tactics.switches_used += 1;
        }
        tactics.selected_skill = req.skill_id;
        Ok::<_, ()>(META_SKILL_SWITCHES_PER_DAY.saturating_sub(tactics.switches_used))
    })?;
    Some(Sc63308 {
        result: if result.is_ok() { 0 } else { INVALID },
        switch_cnt: result.unwrap_or(0),
    })
}

pub fn level_up(ctx: &Ctx<'_>, commander: Commander, req: Cs63309) -> Option<Sc63310> {
    let Some((mut ship, data)) = meta(ctx, commander, req.ship_id) else {
        return Some(Sc63310 {
            result: INVALID,
            switch_cnt: 0,
        });
    };
    let Some(skill) = ship
        .skill_id_list
        .iter_mut()
        .find(|entry| entry.skill_id == req.skill_id)
    else {
        return Some(Sc63310 {
            result: INVALID,
            switch_cnt: 0,
        });
    };
    let Some(template) = data.skill(req.skill_id) else {
        return Some(Sc63310 {
            result: INVALID,
            switch_cnt: 0,
        });
    };
    let Some(need_exp) = data
        .meta_skill_task(req.skill_id, skill.skill_lv)
        .and_then(|row| number(row, "need_exp"))
    else {
        return Some(Sc63310 {
            result: INVALID,
            switch_cnt: 0,
        });
    };
    let exp = ctx.player_state?.read(Some(commander.0), |doc| {
        doc.meta_tactics
            .get(&req.ship_id)
            .and_then(|state| state.skill_exp.get(&req.skill_id).copied())
            .unwrap_or(skill.skill_exp)
    })?;
    if skill.skill_lv >= template.max_level || exp < need_exp {
        return Some(Sc63310 {
            result: INVALID,
            switch_cnt: 0,
        });
    }
    skill.skill_lv += 1;
    skill.skill_exp = 0;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.meta_tactics.entry(req.ship_id).or_default();
        state.reset_day(day(ctx));
        state.skill_exp.insert(req.skill_id, 0);
        state.task_counts.remove(&req.skill_id);
        let switches = META_SKILL_SWITCHES_PER_DAY.saturating_sub(state.switches_used);
        doc.write_meta_ship(ship.id, ship.encode_to_vec())
            .ok_or(())?;
        Ok::<_, ()>(switches)
    })?;
    Some(Sc63310 {
        result: if result.is_ok() { 0 } else { INVALID },
        switch_cnt: result.unwrap_or(0),
    })
}

pub fn unlock(ctx: &Ctx<'_>, commander: Commander, req: Cs63311) -> Option<Sc63312> {
    let Some((mut ship, data)) = meta(ctx, commander, req.ship_id) else {
        return Some(Sc63312 { result: INVALID });
    };
    let Some(template) = data.ship_template(ship.template_id) else {
        return Some(Sc63312 { result: INVALID });
    };
    let skill_ids = &template.buff_list_display;
    let Some(unlock_material) = data
        .meta_skill_task(req.skill_id, 1)
        .and_then(|row| row.get("skill_unlock"))
        .and_then(serde_json::Value::as_array)
        .and_then(|rows| rows.get(req.index.saturating_sub(1) as usize))
        .and_then(serde_json::Value::as_array)
    else {
        return Some(Sc63312 { result: INVALID });
    };
    let Some((item_id, item_count)) = unlock_material
        .get(1)
        .and_then(serde_json::Value::as_u64)
        .and_then(|id| u32::try_from(id).ok())
        .zip(
            unlock_material
                .get(2)
                .and_then(serde_json::Value::as_u64)
                .and_then(|count| u32::try_from(count).ok()),
        )
    else {
        return Some(Sc63312 { result: INVALID });
    };
    if req.index == 0
        || !skill_ids.contains(&req.skill_id)
        || data.skill(req.skill_id).is_none()
        || ship
            .skill_id_list
            .iter()
            .any(|skill| skill.skill_id == req.skill_id && skill.skill_lv != 0)
    {
        return Some(Sc63312 { result: INVALID });
    }
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::starting(snapshot)?;
    ship.skill_id_list
        .retain(|skill| skill.skill_id != req.skill_id);
    ship.skill_id_list.push(crate::proto::Shipskill {
        skill_id: req.skill_id,
        skill_lv: 1,
        skill_exp: 0,
    });
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let ledger = doc.inventory.get_or_insert_with(Ledger::default);
        *ledger = inventory
            .spend(
                ledger,
                &[Cost {
                    kind: DropKind::Item,
                    id: item_id,
                    count: u64::from(item_count),
                }],
            )
            .map_err(|_| ())?;
        let state = doc.meta_tactics.entry(req.ship_id).or_default();
        state.reset_day(day(ctx));
        state.skill_exp.insert(req.skill_id, 0);
        if state.selected_skill == 0 {
            state.selected_skill = req.skill_id;
        }
        doc.write_meta_ship(ship.id, ship.encode_to_vec())
            .ok_or(())?;
        Ok::<_, ()>(())
    })?;
    Some(Sc63312 {
        result: if result.is_ok() { 0 } else { INVALID },
    })
}

pub fn tactics_info(ctx: &Ctx<'_>, commander: Commander, req: Cs63313) -> Option<Sc63314> {
    let Some((ship, data)) = meta(ctx, commander, req.ship_id) else {
        return Some(Sc63314 {
            ship_id: req.ship_id,
            double_exp: 0,
            exp: 0,
            skill_id: 0,
            tasks: Vec::new(),
            switch_cnt: 0,
            skill_exp: Vec::new(),
        });
    };
    let current_day = day(ctx);
    let state = ctx.player_state?.read(Some(commander.0), |doc| {
        doc.meta_tactics
            .get(&req.ship_id)
            .cloned()
            .unwrap_or_default()
    })?;
    let current = state.day == current_day;
    let skill_exp = ship
        .skill_id_list
        .iter()
        .map(|skill| SkillExp {
            skill_id: skill.skill_id,
            exp: state
                .skill_exp
                .get(&skill.skill_id)
                .copied()
                .unwrap_or(skill.skill_exp),
        })
        .collect();
    Some(Sc63314 {
        ship_id: req.ship_id,
        double_exp: if current { state.double_exp } else { 0 },
        exp: if current { state.day_exp } else { 0 },
        skill_id: state.selected_skill,
        tasks: task_snapshot(data, &ship, current.then_some(&state)),
        switch_cnt: META_SKILL_SWITCHES_PER_DAY.saturating_sub(if current {
            state.switches_used
        } else {
            0
        }),
        skill_exp,
    })
}

fn task_snapshot(
    data: &crate::player::gamedata::GameData,
    ship: &Shipinfo,
    state: Option<&MetaTacticsState>,
) -> Vec<FinishTask> {
    let mut tasks = Vec::new();
    for skill in &ship.skill_id_list {
        let Some(rows) = data
            .meta_skill_task(skill.skill_id, skill.skill_lv)
            .and_then(|row| row.get("skill_levelup_task"))
            .and_then(serde_json::Value::as_array)
        else {
            continue;
        };
        tasks.extend(rows.iter().filter_map(|task| {
            let task_id = task
                .get(0)?
                .as_u64()
                .and_then(|id| u32::try_from(id).ok())?;
            Some(FinishTask {
                skill_id: skill.skill_id,
                task_id,
                finish_cnt: state
                    .and_then(|state| state.task_counts.get(&skill.skill_id))
                    .and_then(|rows| rows.get(&task_id))
                    .copied()
                    .unwrap_or(0),
            })
        }));
    }
    tasks
}

pub fn tactics_details(ctx: &Ctx<'_>, commander: Commander, req: Cs63317) -> Option<Sc63318> {
    let mut info_list = Vec::new();
    for ship_id in req.ship_id_list {
        let Some((ship, _)) = meta(ctx, commander, ship_id) else {
            continue;
        };
        let state = ctx.player_state?.read(Some(commander.0), |doc| {
            doc.meta_tactics.get(&ship_id).cloned().unwrap_or_default()
        })?;
        info_list.push(MetaSkillSimpleInfo {
            ship_id,
            exp: if state.day == day(ctx) {
                state.day_exp
            } else {
                0
            },
            skill_id: state.selected_skill,
            skill_exp: ship
                .skill_id_list
                .iter()
                .map(|skill| SkillExp {
                    skill_id: skill.skill_id,
                    exp: state
                        .skill_exp
                        .get(&skill.skill_id)
                        .copied()
                        .unwrap_or(skill.skill_exp),
                })
                .collect(),
        });
    }
    Some(Sc63318 { info_list })
}

pub fn quick_tactics(ctx: &Ctx<'_>, commander: Commander, req: Cs63319) -> Option<Sc63320> {
    let Some((mut ship, data)) = meta(ctx, commander, req.ship_id) else {
        return Some(Sc63320 {
            ret: INVALID,
            level: None,
            exp: None,
        });
    };
    let Some(skill) = ship
        .skill_id_list
        .iter_mut()
        .find(|s| s.skill_id == req.skill_id)
    else {
        return Some(Sc63320 {
            ret: INVALID,
            level: None,
            exp: None,
        });
    };
    let Some(template) = data.skill(req.skill_id) else {
        return Some(Sc63320 {
            ret: INVALID,
            level: None,
            exp: None,
        });
    };
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::starting(snapshot)?;
    let mut costs = Vec::new();
    let mut added_exp = 0u32;
    for book in selected_books(&req) {
        let Some(item) = data.item(book.id) else {
            return Some(Sc63320 {
                ret: INVALID,
                level: None,
                exp: None,
            });
        };
        if item.r#type != Some(25) {
            return Some(Sc63320 {
                ret: INVALID,
                level: None,
                exp: None,
            });
        }
        let Some(exp) = item
            .usage_arg
            .as_ref()
            .and_then(|v| v.as_u64().or_else(|| v.as_str()?.parse::<u64>().ok()))
            .and_then(|v| u32::try_from(v).ok())
            .filter(|v| *v > 0)
        else {
            return Some(Sc63320 {
                ret: INVALID,
                level: None,
                exp: None,
            });
        };
        added_exp = added_exp.checked_add(exp.checked_mul(book.num)?)?;
        costs.push(Cost {
            kind: DropKind::Item,
            id: book.id,
            count: u64::from(book.num),
        });
    }
    if costs.is_empty() || added_exp == 0 || skill.skill_lv >= template.max_level {
        return Some(Sc63320 {
            ret: INVALID,
            level: None,
            exp: None,
        });
    }
    let current_exp = ctx.player_state?.read(Some(commander.0), |doc| {
        doc.meta_tactics
            .get(&req.ship_id)
            .and_then(|state| state.skill_exp.get(&req.skill_id).copied())
            .unwrap_or(skill.skill_exp)
    })?;
    let (level, exp) = advance_skill(
        data,
        req.skill_id,
        skill.skill_lv,
        current_exp,
        added_exp,
        template.max_level,
    )?;
    skill.skill_lv = level;
    skill.skill_exp = exp;
    let ship_bytes = ship.encode_to_vec();
    let today = day(ctx);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let ledger = doc.inventory.get_or_insert_with(Ledger::default);
        *ledger = inventory.spend(ledger, &costs).map_err(|_| ())?;
        let state = doc.meta_tactics.entry(req.ship_id).or_default();
        state.skill_exp.insert(req.skill_id, exp);
        state.reset_day(today);
        doc.write_meta_ship(req.ship_id, ship_bytes).ok_or(())?;
        Ok::<_, ()>(())
    })?;
    Some(Sc63320 {
        ret: if result.is_ok() { 0 } else { INVALID },
        level: Some(level),
        exp: Some(exp),
    })
}

fn selected_books(
    request: &crate::proto::Cs63319,
) -> impl Iterator<Item = &crate::proto::ItemInfo> {
    request.books.iter().filter(|book| book.num > 0)
}

fn advance_skill(
    data: &crate::player::gamedata::GameData,
    skill_id: u32,
    mut level: u32,
    mut exp: u32,
    added_exp: u32,
    max_level: u32,
) -> Option<(u32, u32)> {
    exp = exp.checked_add(added_exp)?;
    while level < max_level {
        let need = data
            .meta_skill_task(skill_id, level)?
            .get("need_exp")?
            .as_u64()?;
        let need = u32::try_from(need).ok()?;
        if exp < need {
            break;
        }
        exp -= need;
        level += 1;
    }
    if level == max_level {
        exp = 0;
    }
    Some((level, exp))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn training_reports_the_experience_each_meta_ship_gained() {
        let dir = std::env::temp_dir().join(format!("shokaku-meta-train-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, json) in [
            ("gameset", "{}"),
            ("item_data_statistics", "{}"),
            ("ship_skin_template", "{}"),
            ("ship_data_template", r#"{"101171":{"group_type":10117}}"#),
            (
                "ship_data_statistics",
                r#"{"101171":{"name":"Ship","nationality":1}}"#,
            ),
            ("skill_data_template", r#"{"800040":{"max_level":10}}"#),
            (
                "ship_meta_skilltask",
                r#"{"1":{"id":1,"level":2,"need_exp":4000,"skill_ID":800040,"skill_levelup_task":[[3,30,30]]}}"#,
            ),
            (
                "task_meta_data_template",
                r#"{"3":{"id":3,"sub_type":20,"target_id":"0","target_id_2":""}}"#,
            ),
        ] {
            std::fs::write(dir.join(format!("{name}.json")), json).unwrap();
        }
        let data = crate::player::gamedata::GameData::load(&dir).unwrap();
        let snapshot = crate::login::new_account::generate_created_without_data(
            crate::login::new_account::NewAccount {
                name: "Player".into(),
                ship_id: 101171,
                account_id: 77,
                now: 50,
            },
            crate::login::Region::Jp,
        )
        .unwrap();
        let ship_id = 501001;
        let mut doc = crate::player::document::PlayerDocument::default();
        doc.meta_ship_updates.insert(
            ship_id,
            Shipinfo {
                id: ship_id,
                template_id: 101171,
                skill_id_list: vec![crate::proto::Shipskill {
                    skill_id: 800040,
                    skill_lv: 2,
                    skill_exp: 100,
                }],
                ..Default::default()
            }
            .encode_to_vec(),
        );
        doc.meta_tactics.insert(
            ship_id,
            MetaTacticsState {
                selected_skill: 800040,
                ..MetaTacticsState::default()
            },
        );
        let ctx = Ctx {
            player_state: None,
            grant: None,
            snapshot: Some(&snapshot),
            gamedata: Some(&data),
            clock: &crate::network::router::FixedClock(50),
        };
        let gained = record_training(&ctx, &mut doc, |rule| {
            u32::from(rule["sub_type"].as_u64() == Some(20))
        });
        assert_eq!(gained.len(), 1);
        let info = &gained[0];
        assert_eq!(
            (info.ship_id, info.skill_id, info.skill_level),
            (ship_id, 800040, 2)
        );
        assert!(info.add_exp >= 30);
        assert_eq!(info.skill_exp, 100 + info.add_exp);
        assert_eq!(info.day_exp, doc.meta_tactics[&ship_id].day_exp);
        assert!(record_training(&ctx, &mut doc, |_| 0).is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn quick_tactics_ignores_unselected_books() {
        let request = crate::proto::Cs63319 {
            books: vec![
                crate::proto::ItemInfo { id: 16031, num: 0 },
                crate::proto::ItemInfo { id: 16032, num: 2 },
                crate::proto::ItemInfo { id: 16033, num: 0 },
            ],
            ..Default::default()
        };
        assert_eq!(
            selected_books(&request)
                .map(|book| book.id)
                .collect::<Vec<_>>(),
            [16032]
        );
    }

    #[test]
    fn meta_tactics_state_caps_daily_switches() {
        let state = MetaTacticsState {
            selected_skill: 800040,
            day: 21_000,
            switches_used: META_SKILL_SWITCHES_PER_DAY,
            ..MetaTacticsState::default()
        };
        assert!(state.valid());
        assert_eq!(
            META_SKILL_SWITCHES_PER_DAY.saturating_sub(state.switches_used),
            0
        );
    }

    #[test]
    fn empty_meta_tactics_state_is_not_persistable() {
        assert!(!MetaTacticsState::default().valid());
    }

    #[test]
    fn new_tactics_packet_types_match_lua_contract() {
        assert_eq!((Unlock::REQUEST, Unlock::RESPONSE), (63311, 63312));
        assert_eq!(
            (TacticsInfo::REQUEST, TacticsInfo::RESPONSE),
            (63313, 63314)
        );
        assert_eq!(
            (TacticsDetails::REQUEST, TacticsDetails::RESPONSE),
            (63317, 63318)
        );
        assert_eq!(
            (QuickTactics::REQUEST, QuickTactics::RESPONSE),
            (63319, 63320)
        );
    }

    #[test]
    fn tactics_state_accepts_unlock_exp_and_daily_training() {
        let state = MetaTacticsState {
            selected_skill: 800040,
            day: 21_000,
            switches_used: 2,
            skill_exp: std::collections::BTreeMap::from([(800040, 2_000)]),
            day_exp: 4_000,
            ..MetaTacticsState::default()
        };
        assert!(state.valid());
        assert_eq!(state.skill_exp.get(&800040), Some(&2_000));
    }
}
