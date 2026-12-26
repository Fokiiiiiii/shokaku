use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    network::router::{Commander, Ctx, Reply, Router},
    packet::Packet,
    proto::*,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const LESSON_ITEM_TYPE: u32 = 10;
const CANCEL_AUTO: u32 = 0;
const CANCEL_MANUAL: u32 = 1;
const MAX_PAGES: usize = 128;
const MAX_FINISHED_TASKS: usize = 100_000;
pub(super) const HANDBOOK_PAGES: &[u32] = &[
    100101, 100201, 100301, 100401, 100501, 100601, 100701, 100801, 100901, 200101, 200201, 200301,
    200401, 200501, 200601, 200701, 200801, 200901, 201001, 201101, 201201, 201301, 201401, 201501,
    201601, 201701, 201801, 201901, 202001, 202101, 202201, 202301, 202401, 202501, 202601, 202701,
    202801, 202901, 203001, 203101, 203201, 203301, 203401,
];

pub struct StartLesson;
impl Packet for StartLesson {
    const REQUEST: u16 = 22_201;
    const RESPONSE: u16 = 22_202;
    type Request = Cs22201;
    type Response = Sc22202;
}

pub struct EndLesson;
impl Packet for EndLesson {
    const REQUEST: u16 = 22_203;
    const RESPONSE: u16 = 22_204;
    type Request = Cs22203;
    type Response = Sc22204;
}

pub struct HandbookGetTasks;
impl Packet for HandbookGetTasks {
    const REQUEST: u16 = 22_302;
    const RESPONSE: u16 = 22_303;
    type Request = Cs22302;
    type Response = Sc22303;
}

pub struct HandbookClaim;
impl Packet for HandbookClaim {
    const REQUEST: u16 = 22_304;
    const RESPONSE: u16 = 22_305;
    type Request = Cs22304;
    type Response = Sc22305;
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct HandbookState {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pages: BTreeMap<u32, HandbookPage>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub finished_task_ids: BTreeSet<u32>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct HandbookPage {
    pub award: u32,
    pub pt: u32,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub finished_task_ids: BTreeSet<u32>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    pub room_id: u32,
    pub ship_id: u32,
    pub start_time: u32,
    pub finish_time: u32,
    pub skill_pos: u32,
    pub exp: u32,
}

impl Lesson {
    pub(crate) fn to_proto(&self) -> SkillClass {
        SkillClass {
            room_id: self.room_id,
            ship_id: self.ship_id,
            start_time: self.start_time,
            finish_time: self.finish_time,
            skill_pos: self.skill_pos,
            exp: self.exp,
        }
    }

    fn from_proto(class: &SkillClass) -> Self {
        Self {
            room_id: class.room_id,
            ship_id: class.ship_id,
            start_time: class.start_time,
            finish_time: class.finish_time,
            skill_pos: class.skill_pos,
            exp: class.exp,
        }
    }
}

fn result<T>(outcome: Result<T, ()>, on_success: impl FnOnce(T) -> Sc22202) -> Sc22202 {
    match outcome {
        Ok(value) => on_success(value),
        Err(()) => Sc22202 {
            result: 1,
            class_info: None,
        },
    }
}

fn item_arg(data: &crate::player::gamedata::GameData, id: u32) -> Option<[u32; 4]> {
    let item = data.item(id)?;
    if item.r#type? != LESSON_ITEM_TYPE {
        return None;
    }
    let usage = item.usage_arg.as_ref()?;
    let values = sequence(usage);
    if values.len() < 4 {
        return None;
    }
    Some([
        u32::try_from(values[0].as_u64()?).ok()?,
        u32::try_from(values[1].as_u64()?).ok()?,
        u32::try_from(values[2].as_u64()?).ok()?,
        u32::try_from(values[3].as_u64()?).ok()?,
    ])
}

fn lesson_exp(
    base: u32,
    skill_type: u32,
    bonus: u32,
    data: &crate::player::gamedata::GameData,
    skill: u32,
) -> Option<u32> {
    let same_type = data.skill(skill)?.skill_type == Some(skill_type);
    base.checked_mul(100 + if same_type { bonus } else { 0 })?
        .checked_div(100)
}

fn elapsed_lesson_exp(lesson: &Lesson, now: u32) -> u32 {
    let elapsed = now
        .saturating_sub(lesson.start_time)
        .min(lesson.finish_time.saturating_sub(lesson.start_time));
    let total = lesson.finish_time.saturating_sub(lesson.start_time).max(1);
    u32::try_from(u64::from(lesson.exp) * u64::from(elapsed) / u64::from(total)).unwrap_or(0)
}

pub fn start_lesson(ctx: &Ctx<'_>, commander: Commander, request: Cs22201) -> Option<Sc22202> {
    let (Some(state), Some(snapshot), Some(data)) = (ctx.player_state, ctx.snapshot, ctx.gamedata)
    else {
        return Some(Sc22202 {
            result: 1,
            class_info: None,
        });
    };
    let Some([duration, base_exp, skill_type, bonus]) = item_arg(data, request.item_id) else {
        return Some(Sc22202 {
            result: 1,
            class_info: None,
        });
    };
    let Ok(academy) = Sc22001::decode(snapshot.payload(22001)?) else {
        return Some(Sc22202 {
            result: 1,
            class_info: None,
        });
    };
    let owned = state.read(Some(commander.0), |doc| {
        crate::login::roster::Roster::new(snapshot, ctx.grant, doc)
            .owned_ids()
            .contains(&request.ship_id)
    })?;
    let Some(ship) = owned
        .then(|| crate::fleet::naval_academy::ship_from_state(ctx, commander, request.ship_id))
        .flatten()
    else {
        return Some(Sc22202 {
            result: 1,
            class_info: None,
        });
    };
    let Some(skill) = ship
        .skill_id_list
        .iter()
        .find(|skill| skill.skill_id == request.skill_pos)
    else {
        return Some(Sc22202 {
            result: 1,
            class_info: None,
        });
    };
    let Some(max_level) = data.skill(skill.skill_id).map(|row| row.max_level) else {
        return Some(Sc22202 {
            result: 1,
            class_info: None,
        });
    };
    if skill.skill_lv >= max_level || duration == 0 || base_exp == 0 || request.room_id == 0 {
        return Some(Sc22202 {
            result: 1,
            class_info: None,
        });
    }
    let Some(exp) = lesson_exp(base_exp, skill_type, bonus, data, skill.skill_id) else {
        return Some(Sc22202 {
            result: 1,
            class_info: None,
        });
    };
    let now = ctx.clock.unix_seconds().max(1);
    let Some(finish_time) = now.checked_add(duration) else {
        return Some(Sc22202 {
            result: 1,
            class_info: None,
        });
    };
    let lesson = Lesson {
        room_id: request.room_id,
        ship_id: request.ship_id,
        start_time: now,
        finish_time,
        skill_pos: request.skill_pos,
        exp,
    };
    let base_inventory = Inventory::starting(snapshot)?;
    let response = crate::fleet::naval_academy::with_state(ctx, commander, |doc| {
        let mut academy_state = doc.academy.clone().unwrap_or_default();
        let room_count = doc
            .capacities
            .get(&9)
            .copied()
            .unwrap_or(academy.skill_class_num)
            .saturating_add(
                doc.normal_shop
                    .as_ref()
                    .map_or(0, |shop| crate::shop::normal::capacity(shop, 9)),
            );
        if request.room_id > room_count
            || academy_state.lessons.contains_key(&request.room_id)
            || academy_state
                .lessons
                .values()
                .any(|entry| entry.ship_id == request.ship_id)
            || academy.skill_class_list.iter().any(|entry| {
                !academy_state.finished_rooms.contains(&entry.room_id)
                    && !academy_state.lessons.contains_key(&entry.room_id)
                    && (entry.room_id == request.room_id || entry.ship_id == request.ship_id)
            })
            || academy_state.lessons.len()
                + academy
                    .skill_class_list
                    .iter()
                    .filter(|entry| {
                        !academy_state.finished_rooms.contains(&entry.room_id)
                            && !academy_state.lessons.contains_key(&entry.room_id)
                    })
                    .count()
                >= room_count as usize
        {
            return Err(());
        }
        let ledger = base_inventory
            .spend(
                &doc.inventory.clone().unwrap_or_default(),
                &[Cost {
                    kind: DropKind::Item,
                    id: request.item_id,
                    count: 1,
                }],
            )
            .map_err(|_| ())?;
        doc.inventory = Some(ledger);
        academy_state
            .lessons
            .insert(request.room_id, lesson.clone());
        academy_state.finished_rooms.remove(&request.room_id);
        if !academy_state.valid() {
            return Err(());
        }
        doc.academy = Some(academy_state);
        Ok(())
    })?;
    Some(result(response.map(|()| lesson), |class| Sc22202 {
        result: 0,
        class_info: Some(class.to_proto()),
    }))
}

pub(crate) fn skill_exp_needed(
    data: &crate::player::gamedata::GameData,
    level: u32,
) -> Option<u32> {
    data.world_config("skill_need_exp", level)?
        .get("exp")?
        .as_u64()
        .and_then(|v| u32::try_from(v).ok())
}

pub(crate) fn advance_skill(
    mut level: u32,
    max_level: u32,
    exp: u64,
    needed: impl Fn(u32) -> Option<u32>,
) -> Option<(u32, u32)> {
    let mut remaining = exp;
    while level < max_level {
        let threshold = needed(level).filter(|value| *value > 0)?;
        if remaining < u64::from(threshold) {
            break;
        }
        remaining -= u64::from(threshold);
        level += 1;
    }
    Some((
        level,
        if level >= max_level {
            0
        } else {
            u32::try_from(remaining).ok()?
        },
    ))
}

pub fn end_lesson(ctx: &Ctx<'_>, commander: Commander, request: Cs22203) -> Option<Sc22204> {
    let (Some(state), Some(data)) = (ctx.player_state, ctx.gamedata) else {
        return Some(Sc22204 {
            result: 1,
            exp: None,
        });
    };
    if request.r#type != CANCEL_AUTO && request.r#type != CANCEL_MANUAL {
        return Some(Sc22204 {
            result: 1,
            exp: None,
        });
    }
    let now = ctx.clock.unix_seconds();
    let baseline = ctx
        .snapshot
        .and_then(|snapshot| snapshot.payload(22001))
        .and_then(|payload| Sc22001::decode(payload).ok())
        .and_then(|academy| {
            academy
                .skill_class_list
                .into_iter()
                .find(|entry| entry.room_id == request.room_id)
        })
        .map(|entry| Lesson::from_proto(&entry));
    let lesson = state.read(Some(commander.0), |doc| match doc.academy.as_ref() {
        Some(academy) if academy.finished_rooms.contains(&request.room_id) => None,
        Some(academy) => academy.lessons.get(&request.room_id).cloned().or(baseline),
        None => baseline,
    })?;
    let Some(lesson) = lesson else {
        return Some(Sc22204 {
            result: 1,
            exp: None,
        });
    };
    if request.r#type == CANCEL_AUTO && now < lesson.finish_time {
        return Some(Sc22204 {
            result: 1,
            exp: None,
        });
    }
    let exp = elapsed_lesson_exp(&lesson, now);
    let mut ship = crate::fleet::naval_academy::ship_from_state(ctx, commander, lesson.ship_id)?;
    let skill = ship
        .skill_id_list
        .iter_mut()
        .find(|skill| skill.skill_id == lesson.skill_pos)?;
    let max_level = data.skill(skill.skill_id)?.max_level;
    if skill.skill_lv >= max_level {
        return Some(Sc22204 {
            result: 1,
            exp: None,
        });
    }
    let gained = u64::from(skill.skill_exp) + u64::from(exp);
    let Some((level, remaining)) = advance_skill(skill.skill_lv, max_level, gained, |level| {
        skill_exp_needed(data, level)
    }) else {
        return Some(Sc22204 {
            result: 1,
            exp: None,
        });
    };
    skill.skill_lv = level;
    skill.skill_exp = remaining;
    let response = crate::fleet::naval_academy::with_state(ctx, commander, |doc| {
        let academy = doc
            .academy
            .get_or_insert_with(crate::fleet::naval_academy::AcademyState::default);
        if academy.finished_rooms.contains(&request.room_id) {
            return Err(());
        }
        academy.lessons.remove(&request.room_id);
        academy.finished_rooms.insert(request.room_id);
        academy.ship_updates.insert(ship.id, ship.encode_to_vec());
        if !academy.valid() {
            return Err(());
        }
        Ok(())
    })?;
    Some(match response {
        Ok(()) => Sc22204 {
            result: 0,
            exp: Some(exp),
        },
        Err(()) => Sc22204 {
            result: 1,
            exp: None,
        },
    })
}

fn array_u32(value: &Value) -> Vec<u32> {
    sequence(value)
        .into_iter()
        .filter_map(Value::as_u64)
        .filter_map(|n| u32::try_from(n).ok())
        .collect()
}

fn sequence(value: &Value) -> Vec<&Value> {
    match value {
        Value::Array(values) => values.iter().collect(),
        Value::Object(values) => {
            let mut numbered: Vec<_> = values
                .iter()
                .filter_map(|(key, value)| key.parse::<u32>().ok().map(|index| (index, value)))
                .collect();
            numbered.sort_unstable_by_key(|(index, _)| *index);
            numbered.into_iter().map(|(_, value)| value).collect()
        }
        _ => Vec::new(),
    }
}

fn indexed(value: &Value, index: usize) -> Option<&Value> {
    match value {
        Value::Array(values) => values.get(index),
        Value::Object(values) => values.get(&(index + 1).to_string()),
        _ => None,
    }
}

pub fn project_handbooks(payload: &[u8], state: &HandbookState) -> Option<Vec<u8>> {
    project_handbooks_with_data(payload, Some(state), None)
}

pub(crate) fn project_handbooks_with_data(
    payload: &[u8],
    state: Option<&HandbookState>,
    data: Option<&crate::player::gamedata::GameData>,
) -> Option<Vec<u8>> {
    let mut message = Sc22300::decode(payload).ok()?;
    let existing: BTreeMap<_, _> = message
        .handbooks
        .drain(..)
        .map(|page| (page.id, page))
        .collect();
    let mut finished: BTreeSet<_> = message.finished_task_ids.into_iter().collect();
    let mut page_ids: BTreeSet<_> = existing.keys().copied().collect();
    if let Some(state) = state {
        finished.extend(state.finished_task_ids.iter().copied());
        page_ids.extend(HANDBOOK_PAGES);
        page_ids.extend(state.pages.keys().copied());
    }
    message.handbooks = page_ids
        .into_iter()
        .map(|id| {
            let mut projected = existing.get(&id).cloned().unwrap_or(Tuthandbook {
                id,
                pt: 0,
                award: 0,
                finished_task_ids: Vec::new(),
            });
            if let Some(page) = state.and_then(|state| state.pages.get(&id)) {
                projected.pt = page.pt;
                projected.award = projected.award.max(page.award);
                for task_id in &page.finished_task_ids {
                    if !projected.finished_task_ids.contains(task_id) {
                        projected.finished_task_ids.push(*task_id);
                    }
                }
            }
            if let Some(config) =
                data.and_then(|data| data.world_config("tutorial_handbook_task", id))
            {
                let completed = projected
                    .finished_task_ids
                    .iter()
                    .copied()
                    .chain(finished.iter().copied())
                    .collect();
                projected.pt = handbook_points(config, &completed);
            }
            projected
        })
        .collect();
    message.finished_task_ids = finished.into_iter().collect();
    Some(message.encode_to_vec())
}

pub(super) fn handbook_points(config: &Value, finished: &BTreeSet<u32>) -> u32 {
    let eligible: BTreeSet<_> = config
        .get("task_list")
        .into_iter()
        .flat_map(sequence)
        .filter_map(|row| indexed(row, 0))
        .flat_map(array_u32)
        .collect();
    finished.intersection(&eligible).count() as u32
}

pub fn record_finished_tasks(
    state: &mut HandbookState,
    data: &crate::player::gamedata::GameData,
    ids: &[u32],
) {
    for task_id in ids {
        for (page_id, config) in data.world_configs("tutorial_handbook_task") {
            let Some(task_list) = config.get("task_list") else {
                continue;
            };
            let task_list = sequence(task_list);
            let page_task = task_list.iter().any(|entry| {
                indexed(entry, 0).is_some_and(|value| array_u32(value).contains(task_id))
            });
            let prerequisite = task_list.iter().any(|entry| {
                indexed(entry, 1).is_some_and(|value| array_u32(value).contains(task_id))
            });
            let unlock = config
                .get("unlock")
                .is_some_and(|value| array_u32(value).contains(task_id));
            let belongs = page_task || prerequisite || unlock;
            if belongs {
                let page = state.pages.entry(page_id).or_default();
                if page.finished_task_ids.insert(*task_id) && page_task {
                    page.pt = page.pt.saturating_add(1);
                }
                state.finished_task_ids.insert(*task_id);
            }
        }
    }
}

pub fn handbook_get_tasks(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs22302,
) -> Option<Reply<Sc22303>> {
    if ctx.player_state.is_none() {
        return Some(Reply::from(Sc22303 { result: 1 }));
    }
    let (Some(snapshot), Some(data)) = (ctx.snapshot, ctx.gamedata) else {
        return Some(Reply::from(Sc22303 { result: 1 }));
    };
    let Some(config) = data.world_config("tutorial_handbook_task", request.id) else {
        return Some(Reply::from(Sc22303 { result: 1 }));
    };
    let Some(entry) = request
        .index
        .checked_sub(1)
        .and_then(|i| indexed(config.get("task_list")?, i as usize))
    else {
        return Some(Reply::from(Sc22303 { result: 1 }));
    };
    let Some(task_values) = indexed(entry, 0) else {
        return Some(Reply::from(Sc22303 { result: 1 }));
    };
    let mut task_ids = array_u32(task_values);
    task_ids.reverse();
    let Some(base_tasks) = snapshot
        .payload(20001)
        .and_then(|bytes| Sc20001::decode(bytes).ok())
    else {
        return Some(Reply::from(Sc22303 { result: 1 }));
    };
    let now = ctx.clock.unix_seconds().max(1);
    let result = crate::fleet::naval_academy::with_state(ctx, commander, |doc| {
        let manuals = doc.handbook.get_or_insert_with(HandbookState::default);
        manuals.pages.entry(request.id).or_default();
        if manuals.pages.len() > MAX_PAGES {
            return Err(());
        }
        let task_state = doc
            .tasks
            .get_or_insert_with(crate::activity::tasks::TaskState::default);
        let mut added = Vec::new();
        for id in task_ids {
            if !data.tasks.contains_key(&id) {
                continue;
            }
            let existing = task_state.manual_entry(id, &base_tasks).or_else(|| {
                base_tasks
                    .info
                    .iter()
                    .find(|task| task.id == id)
                    .map(|task| (task.progress, task.accept_time, task.submit_time))
            });
            if existing.is_some_and(|(_, _, submit)| submit != 0) {
                continue;
            }
            if existing.is_some() {
                continue;
            }
            task_state.manual_insert(id, 0, now, 0);
            added.push(TaskAdd {
                id,
                progress: 0,
                accept_time: now,
                submit_time: Some(0),
            });
        }
        if !manuals.valid() || !task_state.valid() {
            return Err(());
        }
        let page = doc
            .commander_manual
            .get_or_insert_with(Default::default)
            .pages
            .entry(request.id)
            .or_default();
        for task in &added {
            if !page.task_ids.contains(&task.id) {
                page.task_ids.push(task.id);
            }
        }
        Ok(added)
    })?;
    match result {
        Ok(tasks) => {
            let mut reply = Reply::from(Sc22303 { result: 0 });
            if !tasks.is_empty() {
                reply = reply.with_push(20_003, &Sc20003 { info: tasks });
            }
            Some(reply)
        }
        Err(_) => Some(Reply::from(Sc22303 { result: 1 })),
    }
}

pub fn handbook_claim(ctx: &Ctx<'_>, commander: Commander, request: Cs22304) -> Option<Sc22305> {
    let (Some(snapshot), Some(data)) = (ctx.snapshot, ctx.gamedata) else {
        return Some(Sc22305 {
            result: 1,
            drop_list: Vec::new(),
        });
    };
    let Some(config) = data.world_config("tutorial_handbook_task", request.id) else {
        return Some(Sc22305 {
            result: 1,
            drop_list: Vec::new(),
        });
    };
    let Some(base_inventory) = Inventory::starting(snapshot) else {
        return Some(Sc22305 {
            result: 1,
            drop_list: Vec::new(),
        });
    };
    let imported = snapshot
        .payload(22300)
        .and_then(|payload| Sc22300::decode(payload).ok())
        .unwrap_or_default();
    let imported_page = imported.handbooks.iter().find(|page| page.id == request.id);
    let result = crate::fleet::naval_academy::with_state(ctx, commander, |doc| {
        let saved_award = doc
            .commander_manual
            .as_ref()
            .and_then(|state| state.pages.get(&request.id))
            .map_or(0, |page| page.award);
        let manuals = doc.handbook.get_or_insert_with(Default::default);
        let page = manuals.pages.entry(request.id).or_default();
        let award = page
            .award
            .max(saved_award)
            .max(imported_page.map_or(0, |page| page.award));
        let targets = config.get("target").ok_or(())?;
        let drops = config.get("drop_client").ok_or(())?;
        let Some(target) = indexed(targets, award as usize)
            .and_then(Value::as_u64)
            .and_then(|n| u32::try_from(n).ok())
        else {
            return Err(());
        };
        let Some(drop_entries) = indexed(drops, award as usize) else {
            return Err(());
        };
        let finished = page
            .finished_task_ids
            .iter()
            .chain(&manuals.finished_task_ids)
            .chain(&imported.finished_task_ids)
            .chain(
                imported_page
                    .into_iter()
                    .flat_map(|page| &page.finished_task_ids),
            )
            .copied()
            .collect();
        let points = handbook_points(config, &finished);
        if points < target {
            return Err(());
        }
        let awards: Vec<Dropinfo> = sequence(drop_entries)
            .into_iter()
            .filter_map(|entry| {
                let fields = sequence(entry);
                Some(Dropinfo {
                    r#type: u32::try_from(fields.first()?.as_u64()?).ok()?,
                    id: u32::try_from(fields.get(1)?.as_u64()?).ok()?,
                    number: u32::try_from(fields.get(2)?.as_u64()?).ok()?,
                })
            })
            .collect();
        if awards.is_empty() {
            return Err(());
        }
        let drops: Vec<Drop> = awards
            .iter()
            .filter(|drop| drop.r#type == 1 || drop.r#type == 2)
            .map(|drop| Drop {
                kind: DropKind::from_lua(drop.r#type),
                id: drop.id,
                count: u64::from(drop.number),
            })
            .collect();
        let ledger = base_inventory
            .grant(&doc.inventory.clone().unwrap_or_default(), &drops)
            .map_err(|_| ())?;
        let award = award.checked_add(1).ok_or(())?;
        page.award = award;
        doc.commander_manual
            .get_or_insert_with(Default::default)
            .pages
            .entry(request.id)
            .or_default()
            .award = award;
        doc.inventory = Some(ledger);
        Ok(awards)
    })?;
    Some(match result {
        Ok(drop_list) => Sc22305 {
            result: 0,
            drop_list,
        },
        Err(()) => Sc22305 {
            result: 1,
            drop_list: Vec::new(),
        },
    })
}

impl HandbookState {
    pub(crate) fn valid(&self) -> bool {
        self.pages.len() <= MAX_PAGES
            && self.finished_task_ids.len() <= MAX_FINISHED_TASKS
            && self
                .pages
                .values()
                .all(|page| page.finished_task_ids.len() <= MAX_FINISHED_TASKS)
    }
}

pub fn router(router: Router) -> Router {
    router
        .authed::<StartLesson, _>(start_lesson)
        .authed::<EndLesson, _>(end_lesson)
        .authed_with_pushes::<HandbookGetTasks, _>(handbook_get_tasks)
        .authed::<HandbookClaim, _>(handbook_claim)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lesson_experience_uses_configured_thresholds_and_requires_missing_rows() {
        let thresholds = [100, 200, 400];
        let needed = |level: u32| thresholds.get((level - 1) as usize).copied();
        assert_eq!(advance_skill(1, 4, 350, needed), Some((3, 50)));
        assert_eq!(advance_skill(1, 4, 700, needed), Some((4, 0)));
        assert_eq!(
            advance_skill(1, 4, 350, |level| (level == 1).then_some(100)),
            None
        );
    }

    #[test]
    fn manual_lessons_award_partial_exp_and_page_points_are_idempotent() {
        let lesson = Lesson {
            room_id: 1,
            ship_id: 2,
            start_time: 100,
            finish_time: 160,
            skill_pos: 3,
            exp: 900,
        };
        assert_eq!(elapsed_lesson_exp(&lesson, 130), 450);
        assert_eq!(elapsed_lesson_exp(&lesson, 160), 900);
        assert_eq!(elapsed_lesson_exp(&lesson, 90), 0);
        let mut state = HandbookState::default();
        state
            .pages
            .entry(100101)
            .or_default()
            .finished_task_ids
            .insert(22011);
        state.finished_task_ids.insert(22011);
        assert_eq!(state.pages[&100101].finished_task_ids.len(), 1);
        assert!(state.valid());
    }

    #[test]
    fn handbook_projection_keeps_existing_progress_and_applies_saved_award() {
        let mut state = HandbookState::default();
        let page = state.pages.entry(100101).or_default();
        page.award = 1;
        page.pt = 3;
        page.finished_task_ids.insert(22011);
        state.finished_task_ids.insert(22011);
        let base = Sc22300 {
            handbooks: vec![Tuthandbook {
                id: 100101,
                pt: 1,
                award: 0,
                finished_task_ids: vec![22012],
            }],
            finished_task_ids: vec![22012],
        }
        .encode_to_vec();
        let projected =
            Sc22300::decode(project_handbooks(&base, &state).unwrap().as_slice()).unwrap();
        let page = projected
            .handbooks
            .iter()
            .find(|page| page.id == 100101)
            .unwrap();
        assert_eq!((page.pt, page.award), (3, 1));
        assert_eq!(page.finished_task_ids, vec![22012, 22011]);
        assert_eq!(projected.finished_task_ids, vec![22011, 22012]);
    }

    #[test]
    #[ignore = "needs SHOKAKU_TEST_GAMEDATA"]
    fn handbook_projection_counts_finished_tasks_instead_of_using_the_config_pt() {
        let path =
            std::env::var_os("SHOKAKU_TEST_GAMEDATA").expect("SHOKAKU_TEST_GAMEDATA is not set");
        let data = crate::player::gamedata::GameData::load(path).unwrap();
        let base = Sc22300 {
            handbooks: vec![Tuthandbook {
                id: 100101,
                pt: 68800,
                award: 0,
                finished_task_ids: vec![22011, 22012, 100101],
            }],
            finished_task_ids: vec![22011, 22012, 22013],
        }
        .encode_to_vec();
        let payload = project_handbooks_with_data(&base, None, Some(&data)).unwrap();
        let projected = Sc22300::decode(payload.as_slice()).unwrap();
        let page = projected
            .handbooks
            .iter()
            .find(|page| page.id == 100101)
            .unwrap();
        assert_eq!(page.pt, 3);
    }

    #[test]
    fn game_data_lists_read_the_extractor_numbered_object_shape() {
        let rows = serde_json::json!({"1": 10, "2": 20, "3": 30});
        assert_eq!(array_u32(&rows), vec![10, 20, 30]);
        assert_eq!(indexed(&rows, 1).and_then(Value::as_u64), Some(20));
    }

    #[test]
    fn lesson_round_trip_preserves_the_class_fields() {
        let original = Lesson {
            room_id: 1,
            ship_id: 42,
            start_time: 100,
            finish_time: 160,
            skill_pos: 123,
            exp: 900,
        };
        let restored = Lesson::from_proto(&original.to_proto());
        assert_eq!(restored.room_id, original.room_id);
        assert_eq!(restored.ship_id, original.ship_id);
        assert_eq!(restored.skill_pos, original.skill_pos);
        assert_eq!(elapsed_lesson_exp(&restored, 130), 450);
    }
}
