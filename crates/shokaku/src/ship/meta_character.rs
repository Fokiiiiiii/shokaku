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
const META_SKILL_SWITCHES_PER_DAY: u32 = 10;
const SERVER_DAY_OFFSET: u32 = 8 * 60 * 60;
const META_SKILL_DAILY_EXP_MAX: u32 = 30_000;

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
}

impl MetaTacticsState {
    pub fn valid(&self) -> bool {
        self.switches_used <= META_SKILL_SWITCHES_PER_DAY
            && self.skill_exp.len() <= 64
            && self
                .skill_exp
                .values()
                .all(|exp| *exp <= META_SKILL_DAILY_EXP_MAX)
            && self.day_exp <= META_SKILL_DAILY_EXP_MAX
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

fn save_ship(ctx: &Ctx<'_>, commander: Commander, ship: &Shipinfo) -> Option<bool> {
    let bytes = ship.encode_to_vec();
    ctx.player_state?
        .write(Some(commander.0), |doc| {
            doc.meta_ship_updates.insert(ship.id, bytes);
            Ok::<_, ()>(())
        })
        .map(|result| result.is_ok())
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
    let inventory = Inventory::from_login(
        &snapshot.frame(11003)?.payload,
        &snapshot.frame(15001)?.payload,
    )?;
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
        doc.meta_ship_updates.insert(ship.id, ship.encode_to_vec());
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
        data.skill(req.skill_id)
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
        if tactics.day != current_day {
            tactics.day = current_day;
            tactics.switches_used = 0;
        }
        if tactics.selected_skill != req.skill_id {
            if tactics.switches_used >= META_SKILL_SWITCHES_PER_DAY {
                return Err(());
            }
            tactics.switches_used += 1;
        }
        tactics.selected_skill = req.skill_id;
        Ok::<_, ()>(META_SKILL_SWITCHES_PER_DAY - tactics.switches_used)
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
    if skill.skill_lv >= template.max_level || skill.skill_exp < need_exp {
        return Some(Sc63310 {
            result: INVALID,
            switch_cnt: 0,
        });
    }
    skill.skill_lv += 1;
    skill.skill_exp = 0;
    let saved = save_ship(ctx, commander, &ship)?;
    let remaining = ctx.player_state?.read(Some(commander.0), |doc| {
        let tactics = doc.meta_tactics.get(&req.ship_id);
        let used = tactics
            .filter(|t| t.day == day(ctx))
            .map_or(0, |t| t.switches_used);
        META_SKILL_SWITCHES_PER_DAY.saturating_sub(used)
    })?;
    Some(Sc63310 {
        result: if saved { 0 } else { INVALID },
        switch_cnt: remaining,
    })
}

pub fn unlock(ctx: &Ctx<'_>, commander: Commander, req: Cs63311) -> Option<Sc63312> {
    let Some((mut ship, data)) = meta(ctx, commander, req.ship_id) else {
        return Some(Sc63312 { result: INVALID });
    };
    let Some(template) = data.ship_template(ship.template_id) else {
        return Some(Sc63312 { result: INVALID });
    };
    let skill_ids = &template.buff_list;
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
            .any(|skill| skill.skill_id == req.skill_id)
    {
        return Some(Sc63312 { result: INVALID });
    }
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::from_login(
        &snapshot.frame(11003)?.payload,
        &snapshot.frame(15001)?.payload,
    )?;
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
        state.skill_exp.insert(req.skill_id, 0);
        if state.selected_skill == 0 {
            state.selected_skill = req.skill_id;
        }
        doc.meta_ship_updates.insert(ship.id, ship.encode_to_vec());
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
        double_exp: 0,
        exp: if current { state.day_exp } else { 0 },
        skill_id: state.selected_skill,
        tasks: task_snapshot(data, &ship),
        switch_cnt: META_SKILL_SWITCHES_PER_DAY.saturating_sub(if current {
            state.switches_used
        } else {
            0
        }),
        skill_exp,
    })
}

fn task_snapshot(data: &crate::player::gamedata::GameData, ship: &Shipinfo) -> Vec<FinishTask> {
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
            Some(FinishTask {
                skill_id: skill.skill_id,
                task_id: task
                    .get(0)?
                    .as_u64()
                    .and_then(|id| u32::try_from(id).ok())?,
                finish_cnt: 0,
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
    let inventory = Inventory::from_login(
        &snapshot.frame(11003)?.payload,
        &snapshot.frame(15001)?.payload,
    )?;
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
        if state.day != today {
            state.day = today;
            state.day_exp = 0;
        }
        state.day_exp = state
            .day_exp
            .saturating_add(added_exp)
            .min(META_SKILL_DAILY_EXP_MAX);
        doc.meta_ship_updates.insert(req.ship_id, ship_bytes);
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
        };
        assert!(state.valid());
        assert_eq!(state.skill_exp.get(&800040), Some(&2_000));
    }
}
