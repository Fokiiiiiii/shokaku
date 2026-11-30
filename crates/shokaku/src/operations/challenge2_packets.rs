use crate::{
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::store::StoreError,
    proto::{
        Challengeinfo, Cs24002, Cs24004, Cs40001, Cs40003, Groupinfoinchallenge, Sc24003, Sc24005,
        Sc24010, Sc40002, Sc40004, Shipinchallenge, Shipinfo, Userchallengeinfo,
    },
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const RESULT_INVALID: u32 = 1;
pub const MAX_MODE: u32 = 1;
pub const FULL_HP: u32 = 10_000;
pub const DEFAULT_SEASON: u32 = 1;
pub const DEFAULT_DUNGEONS: &[u32] = &[10_004, 10_009, 10_010, 10_007, 10_001];

pub struct Initial;
impl Packet for Initial {
    const REQUEST: u16 = 24002;
    const RESPONSE: u16 = 24003;
    type Request = Cs24002;
    type Response = Sc24003;
}

pub struct Info;
impl Packet for Info {
    const REQUEST: u16 = 24004;
    const RESPONSE: u16 = 24005;
    type Request = Cs24004;
    type Response = Sc24005;
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Challenge2State {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runs: Vec<ChallengeRun>,
    #[serde(default)]
    pub records: std::collections::BTreeMap<u32, (u32, u32)>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChallengeRun {
    pub activity_id: u32,
    pub mode: u32,
    pub groups: Vec<ChallengeGroup>,
    #[serde(default)]
    pub score: u32,
    #[serde(default)]
    pub cleared: u32,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub hp: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battle_key: Option<u32>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChallengeGroup {
    pub id: u32,
    pub ships: Vec<u32>,
    #[serde(default)]
    pub commanders: Vec<(u32, u32)>,
}

impl Challenge2State {
    pub fn valid(&self) -> bool {
        self.runs.len() <= 2
            && self.runs.iter().all(|run| {
                run.activity_id > 0
                    && run.mode <= MAX_MODE
                    && run.groups.len() <= 2
                    && run.groups.iter().all(|group| {
                        group.id > 0
                            && group.ships.len() <= 6
                            && group.commanders.len() <= 2
                            && group.ships.iter().all(|id| *id > 0)
                    })
            })
    }
}

pub fn initial(ctx: &Ctx<'_>, commander: Commander, request: Cs24002) -> Option<Sc24003> {
    if request.activity_id == 0 || request.mode > MAX_MODE {
        return Some(Sc24003 {
            result: RESULT_INVALID,
        });
    }
    let groups: Vec<ChallengeGroup> = request
        .group_list
        .iter()
        .map(|group| ChallengeGroup {
            id: group.id,
            ships: group.ship_list.clone(),
            commanders: group
                .commanders
                .iter()
                .filter(|cat| cat.id != 0)
                .map(|cat| (cat.pos, cat.id))
                .collect(),
        })
        .collect();
    let ship_ids: Vec<u32> = groups
        .iter()
        .flat_map(|group| group.ships.iter().copied())
        .collect();
    let allowed_groups = [request.mode + 1, request.mode + 11];
    let snapshot = ctx.snapshot?;
    let cats = crate::meowfficer::overview::state(ctx, commander).unwrap_or_default();
    if groups.is_empty()
        || groups
            .iter()
            .any(|group| !allowed_groups.contains(&group.id))
        || groups.len() > 2
        || groups.iter().any(|group| {
            group.ships.len() > 6
                || group.commanders.len() > 2
                || group
                    .commanders
                    .iter()
                    .any(|&(pos, id)| !(1..=2).contains(&pos) || !cats.commanders.contains_key(&id))
        })
        || ship_ids.is_empty()
        || ship_ids
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            != ship_ids.len()
    {
        return Some(Sc24003 {
            result: RESULT_INVALID,
        });
    }
    let result = ctx.player_state?.write(Some(commander.0), |document| {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, document);
        if ship_ids
            .iter()
            .any(|&id| ship_info(&roster, document, id).is_none())
        {
            return Err(RESULT_INVALID);
        }
        let state = document
            .challenge2
            .get_or_insert_with(Challenge2State::default);
        state
            .runs
            .retain(|run| run.activity_id == request.activity_id && run.mode != request.mode);
        state.runs.push(ChallengeRun {
            activity_id: request.activity_id,
            mode: request.mode,
            groups,
            score: 0,
            cleared: 0,
            hp: BTreeMap::new(),
            battle_key: None,
        });
        Ok(())
    })?;
    Some(Sc24003 {
        result: match result {
            Ok(()) => 0,
            Err(StoreError::Rejected(code)) => code,
            Err(StoreError::Persist(_)) => RESULT_INVALID,
        },
    })
}

fn ship_info(
    roster: &crate::login::roster::Roster<'_>,
    doc: &crate::player::document::PlayerDocument,
    id: u32,
) -> Option<Shipinfo> {
    let source = crate::login::snapshot::normalize_snapshot_ship(&roster.ship_bytes(id)?)?;
    let mut ship = Shipinfo::decode(source.as_slice()).ok()?;
    if let Some(updated) = doc
        .academy
        .as_ref()
        .and_then(|academy| academy.ship_updates.get(&id))
        .and_then(|bytes| Shipinfo::decode(bytes.as_slice()).ok())
    {
        ship.level = updated.level;
        ship.exp = updated.exp;
        if let Some(intimacy) = doc
            .academy
            .as_ref()
            .and_then(|academy| academy.world_intimacy.get(&id))
        {
            ship.intimacy = *intimacy;
        }
    }
    (ship.template_id != 0).then_some(ship)
}

pub fn info(ctx: &Ctx<'_>, commander: Commander, request: Cs24004) -> Option<Sc24005> {
    if request.activity_id == 0 {
        return Some(Sc24005 {
            result: RESULT_INVALID,
            current_challenge: Challengeinfo {
                season_max_score: 0,
                activity_max_score: 0,
                season_max_level: 0,
                activity_max_level: 0,
                season_id: 0,
                dungeon_id_list: Vec::new(),
                buff_list: Vec::new(),
            },
            user_challenge: Vec::new(),
        });
    }
    let snapshot = ctx.snapshot?;
    let cats = crate::meowfficer::overview::state(ctx, commander).unwrap_or_default();
    ctx.player_state?.read(Some(commander.0), |document| {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, document);
        let state = document.challenge2.as_ref();
        let (score, level) = state
            .and_then(|state| state.records.get(&request.activity_id))
            .copied()
            .unwrap_or_default();
        let user_challenge = state
            .into_iter()
            .flat_map(|state| &state.runs)
            .filter(|run| run.activity_id == request.activity_id)
            .map(|run| Userchallengeinfo {
                current_score: run.score,
                level: run.cleared.saturating_add(1),
                groupinc_list: [run.mode + 1, run.mode + 11]
                    .into_iter()
                    .map(|id| {
                        let group = run.groups.iter().find(|group| group.id == id);
                        Groupinfoinchallenge {
                            id,
                            ships: group
                                .into_iter()
                                .flat_map(|group| &group.ships)
                                .filter_map(|&id| {
                                    Some(Shipinchallenge {
                                        id,
                                        hp_rant: run.hp.get(&id).copied().unwrap_or(FULL_HP),
                                        ship_info: ship_info(&roster, document, id)?,
                                    })
                                })
                                .collect(),
                            commanders: group
                                .into_iter()
                                .flat_map(|group| &group.commanders)
                                .filter_map(|&(pos, id)| {
                                    let cat = cats.commanders.get(&id)?;
                                    Some(crate::proto::Commanderinchallenge {
                                        pos,
                                        commanderinfo: crate::meowfficer::overview::commander_info(
                                            id, cat,
                                        ),
                                    })
                                })
                                .collect(),
                        }
                    })
                    .collect(),
                mode: run.mode,
                issl: 0,
                season_id: DEFAULT_SEASON,
                dungeon_id_list: DEFAULT_DUNGEONS.to_vec(),
                buff_list: Vec::new(),
            })
            .collect();
        Sc24005 {
            result: 0,
            current_challenge: Challengeinfo {
                season_max_score: score,
                activity_max_score: score,
                season_max_level: level,
                activity_max_level: level,
                season_id: DEFAULT_SEASON,
                dungeon_id_list: DEFAULT_DUNGEONS.to_vec(),
                buff_list: Vec::new(),
            },
            user_challenge,
        }
    })
}

pub struct Settle;
impl Packet for Settle {
    const REQUEST: u16 = 24009;
    const RESPONSE: u16 = 24010;
    type Request = crate::proto::Cs24009;
    type Response = crate::proto::Sc24010;
}

pub fn settle(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: crate::proto::Cs24009,
) -> Option<crate::proto::Sc24010> {
    let score = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.challenge2.as_mut().ok_or(())?;
        let mut best = state
            .records
            .get(&request.activity_id)
            .copied()
            .unwrap_or_default();
        state.runs.retain(|run| {
            if run.activity_id != request.activity_id {
                return true;
            }
            best.0 = best.0.max(run.score);
            best.1 = best.1.max(run.cleared);
            false
        });
        if best != (0, 0) {
            state.records.insert(request.activity_id, best);
        }
        Ok::<_, ()>(best.0)
    })?;
    Some(crate::proto::Sc24010 {
        score: score.unwrap_or_default(),
    })
}

pub(crate) const SYSTEM_CHALLENGE: u32 = 6;

fn stage(ctx: &Ctx<'_>, run: &ChallengeRun) -> Option<(u32, u32)> {
    let index = (run.cleared % 5) as usize;
    let template = if run.mode == 0 {
        *DEFAULT_DUNGEONS.get(run.cleared as usize)?
    } else {
        let data = ctx.gamedata?;
        let config = data
            .activity_template(run.activity_id)
            .and_then(|row| row["config_id"].as_u64())
            .and_then(|id| u32::try_from(id).ok())
            .unwrap_or(1);
        let seasons = data.world_config("activity_event_challenge", config)?;
        let laps = seasons["infinite_stage"]
            .get((DEFAULT_SEASON - 1) as usize)?
            .as_array()
            .filter(|laps| !laps.is_empty())?;
        u32::try_from(
            laps[(run.cleared as usize / 5) % laps.len()]
                .get(index)?
                .as_u64()?,
        )
        .ok()?
    };
    if let Some(row) = ctx
        .gamedata
        .and_then(|data| data.world_config("expedition_challenge_template", template))
    {
        return Some((
            u32::try_from(row["dungeon_id"].as_u64()?).ok()?,
            u32::try_from(row["challenge"].as_u64()?).ok()?,
        ));
    }
    (run.mode == 0).then(|| ([5012, 5017, 5018, 5015, 5009][index], 10_000))
}

pub(crate) fn new_battle_key() -> Option<u32> {
    let mut bytes = [0; 4];
    getrandom::fill(&mut bytes).ok()?;
    Some(u32::from_le_bytes(bytes) % 9_999 + 1)
}

pub(crate) fn battle_response(key: Option<u32>) -> Sc40002 {
    Sc40002 {
        result: u32::from(key.is_none()),
        key,
        drop_performance: Vec::new(),
    }
}

pub(crate) fn begin(ctx: &Ctx<'_>, commander: Commander, request: Cs40001) -> Option<Sc40002> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let [level, mode] = request.data2.as_slice() else {
            return Err(());
        };
        let run = doc
            .challenge2
            .as_mut()
            .and_then(|state| state.runs.iter_mut().find(|run| run.mode == *mode))
            .ok_or(())?;
        let (expected, _) = stage(ctx, run).ok_or(())?;
        let fleet = run
            .groups
            .iter()
            .filter(|group| group.id == mode + 1)
            .flat_map(|group| group.ships.iter().copied())
            .filter(|id| run.hp.get(id).copied().unwrap_or(FULL_HP) > 0)
            .collect::<BTreeSet<_>>();
        let supplied = request
            .ship_id_list
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        if *level != run.cleared.saturating_add(1)
            || expected != request.data
            || fleet.is_empty()
            || fleet != supplied
            || supplied.len() != request.ship_id_list.len()
        {
            return Err(());
        }
        let key = match run.battle_key {
            Some(key) => key,
            None => new_battle_key().ok_or(())?,
        };
        run.battle_key = Some(key);
        Ok(key)
    })?;
    Some(battle_response(result.ok()))
}

pub(crate) fn finish(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs40003,
) -> Option<Reply<Sc40004>> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let [level, mode, ..] = request.data2.as_slice() else {
            return Err(());
        };
        let state = doc.challenge2.as_mut().ok_or(())?;
        let run = state
            .runs
            .iter_mut()
            .find(|run| run.mode == *mode)
            .ok_or(())?;
        let (expected, points) = stage(ctx, run).ok_or(())?;
        if *level != run.cleared.saturating_add(1)
            || request.data != expected
            || run.battle_key.is_none()
        {
            return Err(());
        }
        run.battle_key = None;
        let ships: BTreeSet<_> = run
            .groups
            .iter()
            .flat_map(|group| &group.ships)
            .copied()
            .collect();
        for stat in &request.statistics {
            if ships.contains(&stat.ship_id) {
                run.hp.insert(stat.ship_id, stat.hp_rest.min(FULL_HP));
            }
        }
        let mut score = 0;
        if request.score.unwrap_or_default() >= 4 {
            let sunk = run.hp.values().filter(|&&hp| hp == 0).count();
            let percent = [100, 98, 95, 91, 86, 80, 74, 67, 60][sunk.min(8)];
            score = ((u64::from(points) * percent + 50) / 100) as u32;
            run.score = run.score.saturating_add(score);
            run.cleared = run.cleared.saturating_add(1);
            let best = state.records.entry(run.activity_id).or_default();
            best.0 = best.0.max(run.score);
            best.1 = best.1.max(run.cleared);
        }
        Ok(score)
    })?;
    let reply = Reply::from(Sc40004 {
        result: u32::from(result.is_err()),
        ..Default::default()
    });
    Some(match result {
        Ok(score) => reply.with_push(24010, &Sc24010 { score }),
        Err(_) => reply,
    })
}
