//! The main story tasks, the daily tasks that follow from them, and their
//! progress.
use super::{TaskEntry, TaskState, initial, number, same_task_day};
use crate::{
    network::router::{Ctx, Push},
    player::document::PlayerDocument,
    proto::*,
    protocol::Frame,
};
use prost::Message;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const MAIN: u32 = 1;
const DAILY: u32 = 3;

const WIN_BATTLE: u32 = 20;
const BEAT_BOSS: u32 = 21;
const EXERCISE: u32 = 27;
const BUILD_SHIP: u32 = 30;
const LEVEL_LIMIT: u32 = 36;
const ENHANCE_EQUIPMENT: u32 = 40;
const MAKE_EQUIPMENT: u32 = 42;
const FEED_DORM: u32 = 61;
const COMMISSION: u32 = 80;
const RESEARCH: u32 = 110;
const CLEAR_HARD: u32 = 185;
const GUILD_DONATION: u32 = 402;
const AFFECTION: u32 = 1010;
const SHIP_LEVELS: u32 = 1017;
const CLEAR_STAGE: u32 = 1020;
const THREE_STARS: u32 = 1021;

const HARD_CHAPTER: u64 = 2;
const FULL_AFFECTION: u32 = 10_000;
const FOOD_USAGE: &str = "usage_food";
const SYSTEM_SCENARIO: u32 = 1;
const SYSTEM_DUEL: u32 = 3;
const LOWEST_WINNING_SCORE: u32 = 2;

pub(super) fn next_ids(row: &Value) -> Vec<u32> {
    let next = row.get("next_task").and_then(Value::as_str).unwrap_or("0");
    if next.starts_with('[') {
        serde_json::from_str(next).unwrap_or_default()
    } else {
        next.parse().ok().into_iter().collect()
    }
}

/// The main task that no other main task leads to.
fn first_main_task(rows: &BTreeMap<u32, Value>) -> Option<u32> {
    let main = || rows.iter().filter(|(_, row)| number(row, "type") == MAIN);
    let followed: BTreeSet<_> = main().flat_map(|(_, row)| next_ids(row)).collect();
    main().map(|(id, _)| *id).find(|id| !followed.contains(id))
}

/// Gives an account that was created on this server its first main task, and
/// the daily tasks of a new day. An account from a login snapshot keeps its
/// tasks, since the snapshot leaves out main tasks that are long finished.
fn start(ctx: &Ctx<'_>, doc: &mut PlayerDocument) -> Option<()> {
    doc.account_creation.as_ref()?;
    let rows = &ctx.gamedata?.tasks;
    let base = initial(ctx, doc)?;
    let now = ctx.clock.unix_seconds();
    let region = ctx.snapshot?.region();
    let fresh = || TaskEntry {
        progress: 0,
        accept_time: now,
        submit_time: 0,
    };
    let state = doc.tasks.get_or_insert_with(TaskState::default);
    let known: BTreeSet<_> = base
        .info
        .iter()
        .map(|task| task.id)
        .chain(state.entries.keys().copied())
        .collect();
    let has_kind = |id: &u32, kind| rows.get(id).is_some_and(|row| number(row, "type") == kind);
    if !known.iter().any(|id| has_kind(id, MAIN))
        && let Some(first) = first_main_task(rows)
    {
        state.set_entry(first, fresh());
    }
    let stale: Vec<_> = state
        .entries
        .iter()
        .filter(|(id, entry)| has_kind(id, DAILY) && !same_task_day(entry.accept_time, now, region))
        .map(|(id, _)| *id)
        .collect();
    for id in stale {
        state.set_entry(id, fresh());
    }
    Some(())
}

pub fn refresh_for_login(ctx: &Ctx<'_>, id: u32) -> Option<()> {
    ctx.player_state?
        .write(Some(id), |doc| {
            start(ctx, doc);
            let updates = updates(ctx, doc, &[]);
            save(ctx, doc, &updates);
            Ok::<_, ()>(())
        })?
        .ok()
}

fn chapter(ctx: &Ctx<'_>, doc: &PlayerDocument, id: u32) -> Option<Chapterinfo> {
    doc.chapter_progress
        .get(&id)
        .and_then(|bytes| Chapterinfo::decode(bytes.as_slice()).ok())
        .or_else(|| {
            Sc13001::decode(ctx.snapshot?.payload(13001)?)
                .ok()?
                .chapter_list
                .into_iter()
                .find(|chapter| chapter.id == id)
        })
}

fn ships(ctx: &Ctx<'_>, doc: &PlayerDocument) -> Vec<Shipinfo> {
    let Some(snapshot) = ctx.snapshot else {
        return Vec::new();
    };
    let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
    roster
        .owned_ids()
        .iter()
        .filter_map(|id| Shipinfo::decode(roster.ship_bytes(*id)?.as_slice()).ok())
        .collect()
}

/// The progress of tasks that ask for a state the account is in, whatever
/// brought it there.
fn state_progress(
    ctx: &Ctx<'_>,
    doc: &PlayerDocument,
    row: &Value,
    owned: &mut Option<Vec<Shipinfo>>,
) -> Option<u32> {
    let target = number(row, "target_id");
    let mut count = |wanted: &dyn Fn(&Shipinfo) -> bool| {
        owned
            .get_or_insert_with(|| ships(ctx, doc))
            .iter()
            .filter(|ship| wanted(ship))
            .count() as u32
    };
    Some(match number(row, "sub_type") {
        CLEAR_STAGE => u32::from(chapter(ctx, doc, target)?.progress >= 100),
        THREE_STARS => {
            let config = ctx.gamedata?.chapter_templates.get(&target)?;
            let chapter = chapter(ctx, doc, target)?;
            u32::from(
                chapter.progress >= 100
                    && chapter.kill_boss_count >= number(config, "num_1")
                    && chapter.kill_enemy_count >= number(config, "num_2")
                    && chapter.take_box_count >= number(config, "num_3"),
            )
        }
        LEVEL_LIMIT if target != 0 => count(&|ship| ship.max_level >= target),
        SHIP_LEVELS => {
            let level = number(row, "target_id_2");
            if level == 0 {
                return None;
            }
            count(&|ship| ship.level >= level)
        }
        AFFECTION if target == 0 => count(&|ship| ship.intimacy >= FULL_AFFECTION),
        _ => return None,
    })
}

fn updates(ctx: &Ctx<'_>, doc: &PlayerDocument, events: &[(u32, u32)]) -> Vec<TaskProgress> {
    let (Some(data), Some(base)) = (ctx.gamedata, initial(ctx, doc)) else {
        return Vec::new();
    };
    let mut owned = None;
    base.info
        .iter()
        .filter(|task| task.submit_time == 0)
        .filter_map(|task| {
            let row = data.tasks.get(&task.id)?;
            let goal = number(row, "target_num");
            if task.progress >= goal
                || matches!(
                    task.id,
                    super::DAILY_BATTLE_WIN | super::DAILY_CHALLENGE_WIN
                )
            {
                return None;
            }
            let progress = if let Some(progress) = state_progress(ctx, doc, row, &mut owned) {
                progress
            } else {
                let kind = number(row, "sub_type");
                if number(row, "target_id") != 0 {
                    return None;
                }
                let (_, amount) = events.iter().find(|(event, _)| *event == kind)?;
                task.progress.saturating_add(*amount)
            }
            .min(goal);
            (progress > task.progress).then_some(TaskProgress {
                id: task.id,
                progress,
            })
        })
        .collect()
}

fn save(ctx: &Ctx<'_>, doc: &mut PlayerDocument, updates: &[TaskProgress]) {
    let Some(base) = initial(ctx, doc) else {
        return;
    };
    let state = doc.tasks.get_or_insert_with(TaskState::default);
    for update in updates {
        if let Some(mut entry) = state.get(update.id, &base) {
            entry.progress = update.progress;
            state.set_entry(update.id, entry);
        }
    }
}

/// What a request that went through counts for, or nothing if it cannot move
/// a task. An empty list still looks at the state of the account.
fn events(ctx: &Ctx<'_>, doc: &PlayerDocument, frame: &Frame) -> Option<Vec<(u32, u32)>> {
    let payload = frame.payload.as_slice();
    Some(match frame.packet_id {
        40003 => {
            let request = Cs40003::decode(payload).ok()?;
            let won = request.score.unwrap_or_default() >= LOWEST_WINNING_SCORE;
            match request.system {
                SYSTEM_DUEL => vec![(EXERCISE, 1)],
                SYSTEM_SCENARIO if won => {
                    let mut events = vec![(WIN_BATTLE, 1)];
                    let boss = |row: &&Value| {
                        row["boss_expedition_id"]
                            .as_array()
                            .is_some_and(|ids| ids.iter().any(|id| *id == request.data))
                    };
                    let templates = &ctx.gamedata?.chapter_templates;
                    let active = crate::chapter::campaign::session::active_chapter_id(doc)
                        .and_then(|id| templates.get(&id))
                        .filter(boss);
                    if let Some(row) = active.or_else(|| templates.values().find(boss)) {
                        events.push((BEAT_BOSS, 1));
                        if row["type"].as_u64() == Some(HARD_CHAPTER) {
                            events.push((CLEAR_HARD, 1));
                        }
                    }
                    events
                }
                _ if won => vec![(WIN_BATTLE, 1)],
                _ => return None,
            }
        }
        12002 => vec![(BUILD_SHIP, Cs12002::decode(payload).ok()?.count)],
        13005 => vec![(COMMISSION, 1)],
        14002 | 14004 => vec![(ENHANCE_EQUIPMENT, 1)],
        14006 => vec![(MAKE_EQUIPMENT, Cs14006::decode(payload).ok()?.num)],
        15002 => {
            let item = Cs15002::decode(payload).ok()?.id;
            let usage = ctx.gamedata?.item(item)?.usage.as_deref();
            if usage != Some(FOOD_USAGE) {
                return None;
            }
            vec![(FEED_DORM, 1)]
        }
        62002 => vec![(GUILD_DONATION, 1)],
        63003 | 63015 => vec![(RESEARCH, 1)],
        13103 | 20005 | 20011 | 20013 => Vec::new(),
        _ => return None,
    })
}

/// Moves tasks on after `frame` was answered with `response`, and returns the
/// push that tells the client.
pub fn after_request(ctx: &Ctx<'_>, id: u32, frame: &Frame, response: &Frame) -> Option<Push> {
    let failed = crate::wire::WireMessage::parse(&response.payload)?
        .last_varint(1)
        .is_none_or(|result| result != 0);
    // These two answers do not start with a result.
    if failed && !matches!(frame.packet_id, 13103 | 20011) {
        return None;
    }
    let state = ctx.player_state?;
    state
        .read(Some(id), |doc| {
            let events = events(ctx, doc, frame)?;
            (!updates(ctx, doc, &events).is_empty()).then_some(())
        })
        .flatten()?;
    let info = state
        .write(Some(id), |doc| {
            let events = events(ctx, doc, frame).unwrap_or_default();
            let updates = updates(ctx, doc, &events);
            save(ctx, doc, &updates);
            Ok::<_, ()>(updates)
        })?
        .ok()?;
    Some(Push {
        packet_id: 20002,
        payload: Sc20002 { info }.encode_to_vec(),
    })
}
