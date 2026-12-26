use crate::inventory::ledger::{Cost, DropKind, Inventory, InventoryError, Ledger};
use crate::proto::{Cs40001, Cs40003, Cs40007, QuickReward, Sc40002, Sc40004, Sc40008};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BattlePacketState {
    #[serde(default)]
    pub quick_stages: BTreeSet<u32>,
    #[serde(default)]
    pub quick_day: u32,
    #[serde(default)]
    pub quick_counts: std::collections::BTreeMap<u32, u32>,
    #[serde(default)]
    pub quick_periods: std::collections::BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scenario_started: Option<crate::chapter::campaign::engagement::ScenarioBattle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) cooperative_started: Option<super::cooperative::Battle>,
    #[serde(
        default,
        skip_serializing_if = "super::cooperative::Progress::is_empty"
    )]
    pub(crate) cooperative_progress: super::cooperative::Progress,
    #[serde(default)]
    pub(crate) world_player_exp: u32,
}

pub(crate) const SYSTEM_SCENARIO: u32 = 1;
const SYSTEM_DAILY: u32 = 2;
const EXTRA_CHAPTER: u64 = 5;
const SYSTEM_DAILY_SUBMARINE: u32 = 11;
const SERVER_DAY_OFFSET_SECONDS: u32 = 9 * 60 * 60;
const DAILY_UNSPECIFIED_GOLD: u32 = 9;
const DAILY_UNSPECIFIED_ITEM_COUNT: u32 = 1;
const SCENARIO_GOLD: u32 = 9;
const SCENARIO_BOSS_GOLD: u32 = 44;
/// Commander experience for an S rank. The lower ranks are in the client's
/// `gameset` as `exp_admiral_a`, `exp_admiral_b` and `exp_admiral_c`.
pub(super) const COMMANDER_EXP_S: u32 = 65;
const SCENARIO_RANK_PERCENT: [u32; 5] = [10, 10, 80, 100, 120];

/// Energy that a battle in the chapter under way takes from each ship.
fn scenario_morale_cost(
    data: &crate::player::gamedata::GameData,
    doc: &crate::player::document::PlayerDocument,
) -> u32 {
    let extra = crate::chapter::campaign::session::active_chapter_id(doc)
        .and_then(|id| data.chapter_templates.get(&id))
        .is_some_and(|row| row["model"].as_u64() == Some(EXTRA_CHAPTER));
    if extra {
        0
    } else {
        crate::ship::morale::battle_cost(data, SYSTEM_SCENARIO)
    }
}

/// Commander experience for a battle of a kind that gives any.
fn commander_exp(data: &crate::player::gamedata::GameData, system: u32, score: u32) -> u32 {
    let gives_exp = data
        .world_config("battle_cost_template", system)
        .map_or(system != 0, |row| row["user_exp_award"].as_u64() != Some(0));
    let (key, default) = match score {
        _ if !gives_exp => return 0,
        0 => return 0,
        1 => ("exp_admiral_c", 5),
        2 => ("exp_admiral_b", 25),
        3 => ("exp_admiral_a", 50),
        _ => return COMMANDER_EXP_S,
    };
    data.gameset_number(key).unwrap_or(default)
}

pub(super) fn scenario_ship_exp(
    base: u32,
    score: u32,
    energy: u32,
    flagship: bool,
    mvp: bool,
) -> u32 {
    let rank = SCENARIO_RANK_PERCENT
        .get(score as usize)
        .copied()
        .unwrap_or(0);
    let morale = if energy == 0 {
        50
    } else if energy > 120 {
        120
    } else {
        100
    };
    let roles = if flagship { 150 } else { 100 } * if mvp { 200 } else { 100 };
    (u64::from(base) * 2 * u64::from(rank) * morale * roles / 100_000_000) as u32
}

fn scenario_gold(score: u32, boss: bool) -> Vec<crate::proto::Dropinfo> {
    if score <= 1 {
        return Vec::new();
    }
    vec![crate::proto::Dropinfo {
        r#type: 1,
        id: 1,
        number: if boss {
            SCENARIO_BOSS_GOLD
        } else {
            SCENARIO_GOLD
        },
    }]
}

fn scenario_ship_pool(data: &crate::player::gamedata::GameData, chapter: u32) -> Vec<u32> {
    let Some(row) = data.chapter_templates.get(&chapter) else {
        return Vec::new();
    };
    row.get("awards")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|award| u32::try_from(award.get(1)?.as_u64()?).ok())
        .flat_map(|id| data.virtual_drop_pool(id))
        .filter(|drop| drop.r#type == 4 && data.ship_template(drop.id).is_some())
        .map(|drop| drop.id)
        .collect()
}

fn grant_scenario_ship(
    ctx: &crate::network::router::Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    chapter: u32,
    template_id: u32,
) -> Option<crate::proto::Shipinfo> {
    let data = ctx.gamedata?;
    let id = crate::login::roster::Roster::new(ctx.snapshot?, ctx.grant, doc)
        .owned_ids()
        .iter()
        .next_back()
        .copied()
        .unwrap_or(0)
        .max(doc.retired_ships.iter().copied().max().unwrap_or(0))
        .checked_add(1)?;
    let group = data.ship_template(template_id)?.group_type;
    use crate::ship::grant::{GrantConfig, Maximum, Retrofit, ShipMode};
    let mut config = GrantConfig::default();
    config.ships.mode = ShipMode::Groups;
    config.ships.groups = vec![group];
    config.level = Maximum::Value(1);
    config.intimacy = Maximum::Value(crate::ship::grant::NEW_SHIP_INTIMACY);
    config.oath = false;
    config.retrofit = Retrofit::None;
    config.strength = Retrofit::None;
    config.id_offset = id.saturating_sub(group);
    config.create_time = ctx.clock.unix_seconds();
    let mut ship = crate::ship::grant::build_one(data, &config, template_id)
        .ok()?
        .ships
        .into_iter()
        .find(|ship| ship.template_id == template_id)?;
    ship.id = id;
    if doc.reward_ships().count() >= 4096 || doc.reward_ships().any(|(existing, _)| *existing == id)
    {
        return None;
    }
    doc.insert_reward_ship(id, ship.encode_to_vec());
    doc.chapter_dropped_ships
        .entry(chapter)
        .or_default()
        .insert(template_id);
    Some(ship)
}

fn unlock_quick_stage(state: &mut BattlePacketState, system: u32, stage: u32, score: u32) {
    if matches!(system, SYSTEM_DAILY | SYSTEM_DAILY_SUBMARINE) && score >= 4 {
        state.quick_stages.insert(stage);
    }
}

impl BattlePacketState {
    pub fn valid(&self) -> bool {
        self.quick_stages.len() <= 10_000
            && self.quick_counts.len() <= 10_000
            && self.quick_periods.len() <= 10_000
            && self.quick_counts.values().all(|count| *count <= 100)
    }
}

pub fn battle_begin(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs40001,
) -> Option<Sc40002> {
    if request.system == super::cooperative::SYSTEM {
        return Some(super::cooperative::begin(ctx, commander, request));
    }
    if request.system == crate::guild::boss_reports::SYSTEM_GUILD {
        return Some(crate::guild::boss_reports::begin(ctx, commander, request));
    }
    if request.system == crate::operations::exercise_npc::SYSTEM_DUEL && ctx.gamedata.is_some() {
        return crate::operations::exercise_npc::begin(ctx, commander, request);
    }
    if request.system == crate::world::boss::SYSTEM_WORLD_BOSS {
        return crate::world::boss::begin(ctx, commander, request);
    }
    if request.system == crate::operations::challenge2_packets::SYSTEM_CHALLENGE {
        return crate::operations::challenge2_packets::begin(ctx, commander, request);
    }
    if request.system == crate::operations::challenge_requests::SYSTEM_LIMIT_CHALLENGE {
        return crate::operations::challenge_requests::limit_challenge_begin(
            ctx, commander, request,
        );
    }
    if crate::activity::boss_rush::is_system(request.system) {
        return crate::activity::boss_rush::begin(ctx, commander, request);
    }
    if request.system == crate::world::state::SYSTEM_WORLD {
        let tutorial = ctx.player_state?.write(Some(commander.0), |doc| {
            let Some(world) = doc.world.as_ref().filter(|world| world.map_id != 0) else {
                return Ok::<_, ()>(None);
            };
            let valid = if world.has_scripted_battle() {
                world.tutorial_battle(request.data, &request.ship_id_list)
            } else {
                let submarines = world_submarines(ctx, doc, &request.ship_id_list);
                crate::world::sector::battle(
                    world,
                    request.data,
                    &request.ship_id_list,
                    &submarines,
                )
                .is_some()
            };
            if valid {
                doc.world.as_mut().ok_or(())?.pending_battle = Some(request.data);
            }
            Ok(Some(valid))
        })?;
        if let Some(valid) = tutorial.unwrap_or(Some(false)) {
            return Some(Sc40002 {
                result: u32::from(!valid),
                key: Some(ctx.clock.unix_seconds() % 10_000),
                drop_performance: Vec::new(),
            });
        }
    }
    let valid = request.system != 1
        || ctx
            .player_state
            .and_then(|state| {
                state.write(Some(commander.0), |doc| {
                    let snapshot = ctx.snapshot.ok_or(())?;
                    let inventory = Inventory::starting(snapshot).ok_or(())?;
                    let (battle, start, end) =
                        scenario_oil(ctx, doc, request.data, &request.ship_id_list).ok_or(())?;
                    let state = doc.battle_packets.get_or_insert_with(Default::default);
                    if state.scenario_started != Some(battle) {
                        let ledger = doc.inventory.clone().unwrap_or_default();
                        if inventory.effective(&ledger).balance(DropKind::Resource, 2) < start + end
                        {
                            return Err(());
                        }
                        if start > 0 {
                            doc.inventory =
                                Some(spend_oil(&inventory, &ledger, start).map_err(|_| ())?);
                        }
                        state.scenario_started = Some(battle);
                        if let Some(data) = ctx.gamedata {
                            let cost = scenario_morale_cost(data, doc);
                            crate::ship::morale::consume(ctx, doc, &request.ship_id_list, cost);
                        }
                    }
                    Ok::<_, ()>(())
                })
            })
            .and_then(Result::ok)
            .is_some();
    if request.system != SYSTEM_SCENARIO
        && let (Some(state), Some(data)) = (ctx.player_state, ctx.gamedata)
        && let cost @ 1.. = crate::ship::morale::battle_cost(data, request.system)
    {
        let _ = state.write(Some(commander.0), |doc| {
            crate::ship::morale::consume(ctx, doc, &request.ship_id_list, cost);
            Ok::<_, ()>(())
        });
    }
    Some(Sc40002 {
        result: u32::from(!valid),
        key: Some(ctx.clock.unix_seconds() % 10_000),
        drop_performance: Vec::new(),
    })
}

pub(super) fn spend_oil(
    inventory: &Inventory,
    ledger: &Ledger,
    oil: u64,
) -> Result<Ledger, InventoryError> {
    if oil == 0 {
        return Ok(ledger.clone());
    }
    inventory.spend(
        ledger,
        &[Cost {
            kind: DropKind::Resource,
            id: 2,
            count: oil,
        }],
    )
}

fn scenario_oil(
    ctx: &crate::network::router::Ctx<'_>,
    doc: &crate::player::document::PlayerDocument,
    enemy_id: u32,
    ids: &[u32],
) -> Option<(
    crate::chapter::campaign::engagement::ScenarioBattle,
    u64,
    u64,
)> {
    let config = ctx.gamedata?;
    let roster = crate::login::roster::Roster::new(ctx.snapshot?, ctx.grant, doc);
    crate::chapter::campaign::engagement::battle_oil(doc, enemy_id, ids, config, |id| {
        let cost = || {
            let base = roster.ship_bytes(id)?;
            let ship = shokaku_core::wire::WireMessage::parse(&base)?;
            let template = u32::try_from(ship.last_varint(2)?).ok()?;
            let level = doc
                .academy
                .as_ref()
                .and_then(|academy| academy.ship_updates.get(&id))
                .and_then(|bytes| crate::proto::Shipinfo::decode(bytes.as_slice()).ok())
                .map(|ship| ship.level)
                .or_else(|| u32::try_from(ship.last_varint(3)?).ok())?;
            let template_data = config.ship_template(template)?;
            let start = if config
                .ship_statistics(template)
                .is_some_and(|row| matches!(row.kind, Some(8 | 17 | 22)))
            {
                0
            } else {
                u64::from(template_data.oil_at_start.unwrap_or(0))
            };
            let end = u64::from(template_data.oil_at_end.unwrap_or(0));
            let ratio = config
                .ship_level(level)
                .and_then(|row| row.fight_oil_ratio)
                .unwrap_or(10_000);
            Some((start, end * u64::from(ratio) / 10_000))
        };
        cost().unwrap_or_default()
    })
}

pub fn battle_finish(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs40003,
) -> Option<Sc40004> {
    battle_finish_with_tasks(ctx, commander, request).map(|reply| reply.response)
}

fn world_submarines(
    ctx: &crate::network::router::Ctx<'_>,
    doc: &crate::player::document::PlayerDocument,
    ships: &[u32],
) -> BTreeSet<u32> {
    let (Some(snapshot), Some(data), Some(world)) = (ctx.snapshot, ctx.gamedata, &doc.world) else {
        return BTreeSet::new();
    };
    let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
    ships
        .iter()
        .copied()
        .filter(|id| {
            world.world_fleets.values().any(|fleet| fleet.contains(id))
                && super::cooperative::ship_state(doc, &roster, *id)
                    .is_some_and(|(ship, _)| super::cooperative::is_submarine(data, &ship))
        })
        .collect()
}

fn world_battle_exp(
    ctx: &crate::network::router::Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    request: &Cs40003,
    reply: &mut Sc40004,
    scripted: bool,
    submarines: &BTreeSet<u32>,
) {
    let (Some(snapshot), Some(data), Some(world)) = (ctx.snapshot, ctx.gamedata, &doc.world) else {
        return;
    };
    let difficulty = data
        .world_config("world_chapter_template", world.map_template)
        .and_then(|row| row["difficulty"].as_u64())
        .unwrap_or(1);
    let expedition = data.world_config("world_expedition_data", request.data);
    let scaled_exp = |key: &str| -> Option<u32> {
        let table = expedition?[key].as_array()?;
        let row = table
            .iter()
            .find(|row| row[0].as_u64() == Some(difficulty))
            .or_else(|| table.first())?;
        u32::try_from(row[1].as_u64()?).ok()
    };
    let stage = data.expedition(request.data);
    let base = if scripted {
        stage.and_then(|row| row.exp).unwrap_or_default() as u32
    } else {
        scaled_exp("exp_world").unwrap_or_default()
    };
    if base == 0 {
        return;
    }
    let cat_exp = if scripted {
        stage.and_then(|row| row.exp_commander).unwrap_or_default() as u32
    } else {
        scaled_exp("exp_commander_world").unwrap_or_default()
    };
    let active = world.active_fleet.max(1);
    let cat_ids: Vec<_> = world
        .fleet_commanders
        .iter()
        .filter(|&(group, _)| {
            *group == active
                || world
                    .world_fleets
                    .get(group)
                    .is_some_and(|ships| ships.iter().any(|id| submarines.contains(id)))
        })
        .flat_map(|(_, cats)| cats.iter().map(|&(_, id)| id))
        .filter(|id| request.commander_id_list.contains(id))
        .collect();
    let flagship = world
        .world_fleets
        .get(&world.active_fleet.max(1))
        .unwrap_or(&world.ship_ids)
        .first()
        .copied();
    let score = request.score.unwrap_or_default();
    let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
    let mut updates = Vec::new();
    let mut seen = BTreeSet::new();
    for stat in &request.statistics {
        if !seen.insert(stat.ship_id) {
            continue;
        }
        let Some((mut ship, mut wire)) = super::cooperative::ship_state(doc, &roster, stat.ship_id)
        else {
            continue;
        };
        let exp = scenario_ship_exp(
            base,
            score,
            ship.energy,
            flagship == Some(ship.id),
            reply.mvp == ship.id,
        );
        if crate::fleet::naval_academy::add_ship_exp(&mut ship, exp, data).is_none() {
            continue;
        }
        wire.set_varint(3, u64::from(ship.level));
        wire.set_varint(4, u64::from(ship.exp));
        updates.push((ship.id, wire.encode()));
        reply.ship_exp_list.push(crate::proto::ShipExp {
            ship_id: ship.id,
            exp,
            intimacy: 10_000,
            energy: 0,
        });
    }
    doc.academy
        .get_or_insert_with(Default::default)
        .ship_updates
        .extend(updates);
    if cat_exp > 0 && !cat_ids.is_empty() {
        if doc.meowfficer.is_none()
            && let Some(message) = snapshot
                .payload(25001)
                .and_then(|bytes| crate::proto::Sc25001::decode(bytes).ok())
        {
            doc.meowfficer = Some(crate::meowfficer::build::initial_state(message));
        }
        if let Some(state) = doc.meowfficer.as_mut() {
            reply.commander_exp =
                super::cooperative::add_commander_exp(state, &cat_ids, cat_exp, |template| {
                    data.commander_templates()
                        .find(|row| row.id == template)
                        .map(|row| row.rarity)
                });
        }
    }
    if score > 1 && !reply.ship_exp_list.is_empty() {
        reply.player_exp = COMMANDER_EXP_S;
        let state = doc.battle_packets.get_or_insert_with(Default::default);
        state.world_player_exp = state.world_player_exp.saturating_add(reply.player_exp);
    }
}

pub(crate) fn battle_finish_with_tasks(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs40003,
) -> Option<crate::network::router::Reply<Sc40004>> {
    if request.system == super::cooperative::SYSTEM {
        return Some(super::cooperative::finish(ctx, commander, request).into());
    }
    if request.system == crate::guild::boss_reports::SYSTEM_GUILD {
        return Some(crate::guild::boss_reports::finish(ctx, commander, request).into());
    }
    if request.system == crate::operations::exercise_npc::SYSTEM_DUEL && ctx.gamedata.is_some() {
        return crate::operations::exercise_npc::finish(ctx, commander, request);
    }
    if request.system == crate::world::boss::SYSTEM_WORLD_BOSS {
        return crate::world::boss::finish(ctx, commander, request);
    }
    if request.system == crate::world::state::SYSTEM_WORLD
        && let Some(state) = ctx.player_state
        && state.read(Some(commander.0), |doc| {
            doc.world.as_ref().is_some_and(|world| world.map_id != 0)
        })?
    {
        let mut meta_update = Vec::new();
        let result = state.write(Some(commander.0), |doc| {
            let ships: Vec<_> = request.statistics.iter().map(|stat| stat.ship_id).collect();
            let submarines = world_submarines(ctx, doc, &ships);
            let world = doc.world.as_mut().ok_or(())?;
            if world.pending_battle != Some(request.data) {
                return Err(());
            }
            let scripted = world.has_scripted_battle();
            let mut reply = if scripted {
                world.settle_tutorial_battle(
                    request.data,
                    request.score.unwrap_or_default(),
                    &request.statistics,
                )
            } else {
                crate::world::sector::finish(world, &request, &submarines)
            }
            .ok_or(())?;
            world.pending_battle = None;
            if let Some(data) = ctx.gamedata {
                crate::world::tasks::refresh_progress(world, data);
            }
            if reply.result == 0 && request.score.unwrap_or_default() > 1 {
                let level = ctx
                    .gamedata
                    .and_then(|data| {
                        data.world_config("world_chapter_template", world.map_template)
                    })
                    .and_then(|row| row["expedition_level"].as_u64())
                    .unwrap_or(0);
                meta_update = crate::ship::meta_character::record_battle_training(
                    ctx, doc, &request, true, level,
                );
            }
            world_battle_exp(ctx, doc, &request, &mut reply, scripted, &submarines);
            Ok::<_, ()>(reply)
        })?;
        let reply: crate::network::router::Reply<Sc40004> = match result {
            Ok(reply) => meta_skill_push(reply.into(), meta_update),
            Err(_) => Sc40004 {
                result: 1,
                ..Default::default()
            }
            .into(),
        };
        return Some(reply);
    }
    if request.system == crate::operations::challenge2_packets::SYSTEM_CHALLENGE {
        return crate::operations::challenge2_packets::finish(ctx, commander, request);
    }
    if crate::activity::boss_rush::is_system(request.system) {
        return crate::activity::boss_rush::finish(ctx, commander, request).map(Into::into);
    }
    if request.system == crate::operations::challenge_requests::SYSTEM_LIMIT_CHALLENGE {
        return crate::operations::challenge_requests::limit_challenge_finish(
            ctx, commander, request,
        )
        .map(Into::into);
    }
    let daily = matches!(request.system, SYSTEM_DAILY | SYSTEM_DAILY_SUBMARINE);
    let won = request.score.unwrap_or_default() > 1;
    let settles_daily = daily && won;
    let mut valid = request.system != 1 && !settles_daily;
    let mut drops = Vec::new();
    let mut ship_exps = Vec::new();
    let mut mvp = 0;
    let mut player_exp = 0;
    let mut daily_task = None;
    let mut weekly_task = None;
    let mut event_update = None;
    let mut dropped_ship = None;
    let mut meta_update = Vec::new();
    if let Some(state) = ctx.player_state {
        let outcome = state.write(Some(commander.0), |doc| {
            let mut weekly_oil = 0;
            if request.system == 1 {
                let ids = request
                    .statistics
                    .iter()
                    .map(|stat| stat.ship_id)
                    .collect::<Vec<_>>();
                if !crate::chapter::campaign::engagement::battle_fleet(doc, request.data, &ids) {
                    return Err(());
                }
                let boss = crate::chapter::campaign::engagement::battle_is_boss(doc, request.data);
                let mut rewards = scenario_gold(request.score.unwrap_or_default(), boss);
                let chapter_id = crate::chapter::campaign::session::active_chapter_id(doc);
                let snapshot = ctx.snapshot.ok_or(())?;
                let flagship =
                    crate::chapter::campaign::engagement::battle_flagship(doc, request.data);
                let config = ctx.gamedata.ok_or(())?;
                let base_exp = config
                    .expedition(request.data)
                    .and_then(|row| row.exp)
                    .unwrap_or(0) as u32;
                mvp = request
                    .statistics
                    .iter()
                    .max_by_key(|stat| stat.damage_cause)
                    .map_or(0, |stat| stat.ship_id);
                let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
                let oil = if request.score.unwrap_or_default() > 1 {
                    scenario_oil(ctx, doc, request.data, &ids).ok_or(())?.2
                } else {
                    0
                };
                weekly_oil = oil;
                let mut updated = Vec::new();
                for stat in &request.statistics {
                    let bytes = roster.ship_bytes(stat.ship_id).ok_or(())?;
                    let source = doc
                        .trained_ship(stat.ship_id)
                        .or_else(|| crate::login::snapshot::normalize_snapshot_ship(&bytes))
                        .ok_or(())?;
                    let mut ship =
                        crate::proto::Shipinfo::decode(source.as_slice()).map_err(|_| ())?;
                    let exp = scenario_ship_exp(
                        base_exp,
                        request.score.unwrap_or_default(),
                        ship.energy,
                        flagship == Some(ship.id),
                        mvp == ship.id,
                    );
                    crate::fleet::naval_academy::add_ship_exp(&mut ship, exp, config).ok_or(())?;
                    ship_exps.push(crate::proto::ShipExp {
                        ship_id: ship.id,
                        exp,
                        intimacy: 10_000,
                        energy: 0,
                    });
                    let mut message = shokaku_core::wire::WireMessage::parse(&source).ok_or(())?;
                    message.set_varint(3, u64::from(ship.level));
                    message.set_varint(4, u64::from(ship.exp));
                    updated.push((ship.id, message.encode()));
                }
                let inventory = crate::inventory::ledger::Inventory::starting(snapshot).ok_or(())?;
                let grants = rewards
                    .iter()
                    .map(|drop| crate::inventory::ledger::Drop {
                        kind: crate::inventory::ledger::DropKind::Resource,
                        id: drop.id,
                        count: u64::from(drop.number),
                    })
                    .collect::<Vec<_>>();
                let ledger = inventory
                    .grant(&doc.inventory.clone().unwrap_or_default(), &grants)
                    .map_err(|_| ())?;
                let ledger = spend_oil(&inventory, &ledger, oil).map_err(|_| ())?;
                crate::ship::affection::award(
                    ctx,
                    doc,
                    scenario_morale_cost(config, doc),
                    request.score.unwrap_or_default(),
                    mvp,
                    &mut ship_exps,
                );
                valid = crate::chapter::campaign::engagement::settle_battle(
                    doc,
                    request.data,
                    request.score.unwrap_or_default(),
                    &request.statistics,
                    chapter_id.and_then(|id| config.chapter_templates.get(&id)),
                );
                if !valid {
                    return Err(());
                }
                doc.inventory = Some(ledger);
                let academy = doc.academy.get_or_insert_with(Default::default);
                for (id, bytes) in updated {
                    academy.ship_updates.insert(id, bytes);
                }
                if boss
                    && request.score.unwrap_or_default() > 1
                    && let Some(chapter_id) = chapter_id
                    && let Some((points, info)) =
                        crate::gm::event::award_points(doc, ctx.clock.unix_seconds(), chapter_id)
                {
                    rewards.extend(points);
                    event_update = Some(info);
                }
                if boss
                    && won
                    && let Some(chapter) = chapter_id
                {
                    let pool = scenario_ship_pool(config, chapter);
                    if !pool.is_empty() {
                        let template = pool[daily_reward_seed() as usize % pool.len()];
                        if let Some(ship) = grant_scenario_ship(ctx, doc, chapter, template) {
                            rewards.push(crate::proto::Dropinfo {
                                r#type: 4,
                                id: template,
                                number: 1,
                            });
                            dropped_ship = Some(ship);
                        }
                    }
                }
                drops = rewards;
            }
            let mut battle = doc.battle_packets.clone().unwrap_or_default();
            if settles_daily {
                drops = settle_daily_victory(ctx, doc, &mut battle, request.data).ok_or(())?;
            }
            if won && (request.system == 1 || settles_daily) {
                let level = ctx
                    .gamedata
                    .and_then(|data| data.expedition(request.data))
                    .and_then(|row| row.level)
                    .unwrap_or(0);
                meta_update = crate::ship::meta_character::record_battle_training(
                    ctx, doc, &request, false, level,
                );
            }
            if won
                && request.system != SYSTEM_SCENARIO
                && let Some(data) = ctx.gamedata
                && let cost @ 1.. = crate::ship::morale::battle_cost(data, request.system)
            {
                mvp = crate::ship::affection::mvp(&request);
                ship_exps = crate::ship::affection::result_rows(doc, &request);
                crate::ship::affection::award(
                    ctx,
                    doc,
                    cost,
                    request.score.unwrap_or_default(),
                    mvp,
                    &mut ship_exps,
                );
            }
            if won && let Some(snapshot) = ctx.snapshot {
                let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc);
                let ids = request
                    .statistics
                    .iter()
                    .map(|item| item.ship_id)
                    .filter(|id| roster.owned_ids().contains(id))
                    .collect::<Vec<_>>();
                crate::ship::phantom::record_victories(doc, ids);
            }
            if request.system == SYSTEM_SCENARIO {
                battle.scenario_started = None;
            }
            if (request.system == SYSTEM_SCENARIO || settles_daily)
                && let Some(data) = ctx.gamedata
            {
                player_exp = commander_exp(data, request.system, request.score.unwrap_or_default());
                battle.world_player_exp = battle.world_player_exp.saturating_add(player_exp);
            }
            unlock_quick_stage(
                &mut battle,
                request.system,
                request.data,
                request.score.unwrap_or_default(),
            );
            doc.battle_packets = Some(battle);
            let task = if won && (request.system == 1 || daily) {
                crate::activity::tasks::record_daily_battle_win(ctx, doc, daily)
            } else {
                None
            };
            if request.system == 1 || daily {
                crate::guild::weekly_technology::record_weekly(
                    doc,
                    ctx.clock.unix_seconds(),
                    crate::guild::weekly_technology::WeeklyAction::Battle {
                        kills: request.kill_id_list.len() as u32,
                        won,
                    },
                );
            }
            let weekly = if request.system == 1 || settles_daily {
                crate::activity::tasks::record_weekly_progress(
                    ctx,
                    doc,
                    &[
                        (11, request.kill_id_list.len() as u32),
                        (20, u32::from(won)),
                        (23, u32::from(request.score.unwrap_or_default() >= 3)),
                        (26, u32::from(settles_daily)),
                        (121, weekly_oil.min(u64::from(u32::MAX)) as u32),
                    ],
                )
            } else {
                None
            };
            Ok::<_, ()>((task, weekly))
        });
        if request.system == 1 || settles_daily {
            valid = matches!(outcome, Some(Ok(_)));
            if !valid {
                drops.clear();
                ship_exps.clear();
                mvp = 0;
                player_exp = 0;
                event_update = None;
                dropped_ship = None;
            }
        }
        if let Some(Ok((daily, weekly))) = outcome {
            daily_task = daily;
            weekly_task = weekly;
        } else {
            ship_exps.clear();
            mvp = 0;
        }
    }
    let mut reply = crate::network::router::Reply::from(Sc40004 {
        result: u32::from(!valid),
        drop_info: drops,
        extra_drop_info: Vec::new(),
        player_exp,
        ship_exp_list: ship_exps,
        mvp,
        commander_exp: Vec::new(),
        hp_drop_info: Vec::new(),
    });
    if let Some(activity_info) = event_update {
        reply = reply.with_push(11201, &crate::proto::Sc11201 { activity_info });
    }
    if let Some(ship) = dropped_ship {
        reply = reply.with_push(
            12042,
            &crate::proto::Sc12042 {
                ship_list: vec![ship],
            },
        );
    }
    if let Some(push) = weekly_task {
        reply.pushes.push(push);
    }
    let reply = meta_skill_push(reply, meta_update);
    Some(match daily_task {
        Some(task) => task.with_pushes(reply),
        None => reply,
    })
}

/// META tactics experience earned in a battle reaches the client as 63316, which updates the
/// ship's skill and shows the tactics toast.
fn meta_skill_push(
    reply: crate::network::router::Reply<Sc40004>,
    skill_info_list: Vec<crate::proto::SkillInfo>,
) -> crate::network::router::Reply<Sc40004> {
    if skill_info_list.is_empty() {
        return reply;
    }
    reply.with_push(63316, &crate::proto::Sc63316 { skill_info_list })
}

pub(crate) fn project_daily(
    payload: &[u8],
    state: &BattlePacketState,
    now: u32,
) -> Option<Vec<u8>> {
    use shokaku_core::wire::{WireField, WireMessage, WireValue};
    let mut message = WireMessage::parse(payload)?;
    message.fields.retain(|field| {
        if field.tag != 1 {
            return true;
        }
        let WireValue::LengthDelimited(bytes) = &field.value else {
            return true;
        };
        let Some(row) = WireMessage::parse(bytes) else {
            return true;
        };
        !row.varint(1)
            .is_some_and(|id| state.quick_periods.contains_key(&(id as u32)))
    });
    for (&id, &expiry) in &state.quick_periods {
        let mut row = WireMessage::default();
        row.set_varint(1, u64::from(id));
        row.set_varint(
            2,
            u64::from(if now < expiry {
                state.quick_counts.get(&id).copied().unwrap_or(0)
            } else {
                0
            }),
        );
        message.fields.push(WireField {
            tag: 1,
            value: WireValue::LengthDelimited(row.encode()),
        });
    }
    for &id in &state.quick_stages {
        if !message
            .fields
            .iter()
            .any(|field| field.tag == 5 && field.value == WireValue::Varint(u64::from(id)))
        {
            message.fields.push(WireField {
                tag: 5,
                value: WireValue::Varint(u64::from(id)),
            });
        }
    }
    Some(message.encode())
}

fn lua_list(value: &serde_json::Value) -> Vec<&serde_json::Value> {
    if let Some(values) = value.as_array() {
        return values.iter().collect();
    }
    if let Some(values) = value.as_object() {
        let mut entries: Vec<_> = values
            .iter()
            .filter_map(|(key, value)| key.parse::<usize>().ok().map(|index| (index, value)))
            .collect();
        entries.sort_unstable_by_key(|entry| entry.0);
        return entries.into_iter().map(|entry| entry.1).collect();
    }
    Vec::new()
}

fn daily_rewards_from_awards(
    awards: Option<&serde_json::Value>,
    random: u32,
) -> Vec<crate::proto::Dropinfo> {
    let mut drops = Vec::new();
    let mut chances = Vec::new();
    for entry in awards.map(lua_list).unwrap_or_default() {
        let values = lua_list(entry);
        let Some(kind) = values
            .first()
            .and_then(|v| v.as_u64())
            .and_then(|n| u32::try_from(n).ok())
        else {
            continue;
        };
        let Some(id) = values
            .get(1)
            .and_then(|v| v.as_u64())
            .and_then(|n| u32::try_from(n).ok())
        else {
            continue;
        };
        if kind != 1 && kind != 2 {
            continue;
        }
        let Some(amount) = values.get(2) else {
            continue;
        };
        let mut count = amount.as_u64().and_then(|n| u32::try_from(n).ok());
        if let Some(text) = amount.as_str() {
            if let Some(chance) = text
                .strip_suffix("%chance")
                .or_else(|| text.strip_suffix("%出現"))
            {
                if let Ok(chance) = chance.parse::<u32>() {
                    chances.push((kind, id, chance));
                }
                continue;
            }
            count = text
                .split('~')
                .next()
                .and_then(|value| value.parse().ok())
                .or(Some(if id == 59001 {
                    DAILY_UNSPECIFIED_GOLD
                } else {
                    DAILY_UNSPECIFIED_ITEM_COUNT
                }));
        }
        if let Some(number) = count.filter(|n| *n > 0) {
            drops.push(crate::proto::Dropinfo {
                r#type: kind,
                id,
                number,
            });
        }
    }
    let total: u32 = chances.iter().map(|(_, _, chance)| chance).sum();
    let mut cursor = random % 100;
    for (kind, id, chance) in chances {
        let selected = if total == 100 {
            if cursor < chance {
                cursor = 100;
                true
            } else {
                cursor = cursor.saturating_sub(chance);
                false
            }
        } else {
            random.wrapping_mul(1_664_525).wrapping_add(id) % 100 < chance
        };
        if selected {
            drops.push(crate::proto::Dropinfo {
                r#type: kind,
                id,
                number: 1,
            });
        }
    }
    drops
}

fn resolve_daily_rewards(
    data: &crate::player::gamedata::GameData,
    drops: Vec<crate::proto::Dropinfo>,
    random: u32,
) -> Vec<crate::proto::Dropinfo> {
    let mut resolved = Vec::new();
    for drop in drops {
        if drop.r#type != 2 || data.item(drop.id).is_some() {
            resolved.push(drop);
            continue;
        }
        if drop.id == 59001 {
            resolved.push(crate::proto::Dropinfo {
                r#type: 1,
                id: 1,
                number: drop.number,
            });
            continue;
        }
        let Some(pool) = data
            .world_config("item_virtual_data_statistics", drop.id)
            .and_then(|row| row.get("display_icon"))
        else {
            continue;
        };
        let choices: Vec<_> = lua_list(pool)
            .into_iter()
            .filter_map(|entry| {
                let values = lua_list(entry);
                let kind = values.first()?.as_u64()? as u32;
                let id = values.get(1)?.as_u64()? as u32;
                (kind == 2 && data.item(id).is_some()).then_some((kind, id))
            })
            .collect();
        if !choices.is_empty() {
            let (kind, id) = choices[random as usize % choices.len()];
            resolved.push(crate::proto::Dropinfo {
                r#type: kind,
                id,
                number: drop.number,
            });
        }
    }
    resolved
}

fn daily_stage(
    data: &crate::player::gamedata::GameData,
    stage: u32,
) -> Option<(u32, &serde_json::Value, u32)> {
    data.world_configs("expedition_daily_template")
        .find_map(|(id, row)| {
            lua_list(row.get("expedition_and_lv_limit_list")?)
                .into_iter()
                .find_map(|entry| {
                    let pair = lua_list(entry);
                    if pair.first()?.as_u64()? == u64::from(stage) {
                        Some((id, row, pair.get(1)?.as_u64()? as u32))
                    } else {
                        None
                    }
                })
        })
}

fn daily_day(now: u32) -> u32 {
    now.saturating_add(SERVER_DAY_OFFSET_SECONDS) / 86_400
}

fn daily_period(daily: &serde_json::Value, now: u32) -> u32 {
    let today = daily_day(now);
    if daily.get("limit_type").and_then(|v| v.as_u64()) == Some(2) {
        ((today + 3) / 7 * 7 + 4) * 86_400 - SERVER_DAY_OFFSET_SECONDS
    } else {
        (today + 1) * 86_400 - SERVER_DAY_OFFSET_SECONDS
    }
}

fn snapshot_daily_count(base: Option<&shokaku_core::wire::WireMessage>, daily_id: u32) -> u32 {
    use shokaku_core::wire::{WireMessage, WireValue};
    base.and_then(|message| {
        message
            .fields
            .iter()
            .filter(|field| field.tag == 1)
            .find_map(|field| {
                let WireValue::LengthDelimited(bytes) = &field.value else {
                    return None;
                };
                let row = WireMessage::parse(bytes)?;
                (row.varint(1)? == u64::from(daily_id)).then(|| row.varint(2).unwrap_or(0) as u32)
            })
    })
    .unwrap_or(0)
}

fn daily_count(battle: &mut BattlePacketState, daily_id: u32, period: u32, base: u32) -> &mut u32 {
    if battle.quick_periods.get(&daily_id) != Some(&period) {
        let initial = if battle.quick_periods.insert(daily_id, period).is_some() {
            0
        } else {
            base
        };
        battle.quick_counts.insert(daily_id, initial);
    }
    battle.quick_counts.entry(daily_id).or_default()
}

pub(super) fn daily_reward_seed() -> u32 {
    let mut entropy = [0; 4];
    let _ = getrandom::fill(&mut entropy);
    u32::from_le_bytes(entropy)
}

fn grant_daily_rewards(
    ctx: &crate::network::router::Ctx<'_>,
    ledger: &Ledger,
    stage: u32,
    seed: u32,
) -> Option<(Vec<crate::proto::Dropinfo>, Ledger)> {
    let data = ctx.gamedata?;
    let row = data.expedition(stage)?;
    let snapshot = ctx.snapshot?;
    let inventory = Inventory::starting(snapshot)?;
    let drops = resolve_daily_rewards(
        data,
        daily_rewards_from_awards(row.award_display.as_ref(), seed),
        seed,
    );
    let grants = drops
        .iter()
        .map(|drop| crate::inventory::ledger::Drop {
            kind: DropKind::from_lua(drop.r#type),
            id: drop.id,
            count: u64::from(drop.number),
        })
        .collect::<Vec<_>>();
    Some((drops, inventory.grant(ledger, &grants).ok()?))
}

fn settle_daily_victory(
    ctx: &crate::network::router::Ctx<'_>,
    doc: &mut crate::player::document::PlayerDocument,
    battle: &mut BattlePacketState,
    stage: u32,
) -> Option<Vec<crate::proto::Dropinfo>> {
    let (daily_id, config, _) = daily_stage(ctx.gamedata?, stage)?;
    let limit = config.get("limit_time")?.as_u64()? as u32;
    let base_count = if let Some(rows) = &doc.daily_rows {
        battle
            .quick_counts
            .get(&daily_id)
            .copied()
            .or_else(|| rows.first_count(daily_id))
            .unwrap_or(0)
    } else {
        snapshot_daily_count(
            ctx.snapshot?
                .payload(13201)
                .and_then(shokaku_core::wire::WireMessage::parse)
                .as_ref(),
            daily_id,
        )
    };
    let period = daily_period(config, ctx.clock.unix_seconds());
    let count = daily_count(battle, daily_id, period, base_count);
    let (drops, ledger) = grant_daily_rewards(
        ctx,
        &doc.inventory.clone().unwrap_or_default(),
        stage,
        daily_reward_seed(),
    )?;
    *count = (*count + 1).min(limit);
    doc.inventory = Some(ledger);
    Some(drops)
}

pub fn daily_quick_battle(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs40007,
) -> Option<Sc40008> {
    Some(
        daily_quick_inner(ctx, commander, request).unwrap_or(Sc40008 {
            result: 1,
            reward_list: Vec::new(),
        }),
    )
}

fn daily_quick_inner(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs40007,
) -> Option<Sc40008> {
    let fail = || Sc40008 {
        result: 1,
        reward_list: Vec::new(),
    };
    if request.system != 2 || request.cnt == 0 {
        return Some(fail());
    }
    let data = ctx.gamedata?;
    let (daily_id, daily, min_level) = daily_stage(data, request.id)?;
    let limit = daily.get("limit_time")?.as_u64()? as u32;
    let now = ctx.clock.unix_seconds();
    let today = daily_day(now);
    let weekday = (today + 3) % 7 + 1;
    let open = daily.get("weekday").map(lua_list).is_some_and(|days| {
        days.is_empty()
            || days
                .iter()
                .any(|day| day.as_u64() == Some(u64::from(weekday)))
    });
    let snapshot = ctx.snapshot?;
    if !open || snapshot.authenticated_profile(commander.0)?.level < min_level {
        return Some(fail());
    }
    let period = daily_period(daily, now);
    let legacy = || {
        let base = snapshot
            .payload(13201)
            .and_then(shokaku_core::wire::WireMessage::parse);
        let base_unlocked = base.as_ref().is_some_and(|message| {
            message.fields.iter().any(|field| {
                field.tag == 5
                    && field.value == shokaku_core::wire::WireValue::Varint(u64::from(request.id))
            })
        });
        (base_unlocked, snapshot_daily_count(base.as_ref(), daily_id))
    };
    let seed = daily_reward_seed();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut battle = doc.battle_packets.clone().unwrap_or_default();
        let (base_unlocked, base_count) = if let Some(rows) = &doc.daily_rows {
            (
                rows.unlocked(request.id),
                battle
                    .quick_counts
                    .get(&daily_id)
                    .copied()
                    .or_else(|| rows.first_count(daily_id))
                    .unwrap_or(0),
            )
        } else {
            legacy()
        };
        if !battle.quick_stages.contains(&request.id) && !base_unlocked {
            return Err(());
        }
        let count = daily_count(&mut battle, daily_id, period, base_count);
        if request.cnt > limit.saturating_sub(*count) {
            return Err(());
        }
        let mut ledger = doc.inventory.clone().unwrap_or_default();
        let mut rewards = Vec::new();
        for index in 0..request.cnt {
            let (drops, updated) =
                grant_daily_rewards(ctx, &ledger, request.id, seed.wrapping_add(index)).ok_or(())?;
            ledger = updated;
            rewards.push(QuickReward {
                drop_list: drops,
                extra_drop_list: Vec::new(),
            });
        }
        *count += request.cnt;
        doc.inventory = Some(ledger);
        doc.battle_packets = Some(battle);
        Ok::<_, ()>(rewards)
    });
    Some(match result {
        Some(Ok(reward_list)) => Sc40008 {
            result: 0,
            reward_list,
        },
        _ => fail(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn daily_rewards(row: &serde_json::Value, random: u32) -> Vec<crate::proto::Dropinfo> {
        daily_rewards_from_awards(row.get("award_display"), random)
    }

    #[test]
    fn commander_experience_follows_the_rank_and_the_kind_of_battle() {
        let dir = std::env::temp_dir().join(format!("shokaku-admiral-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, value) in [
            (
                "gameset",
                r#"{"exp_admiral_a":{"key_value":50,"description":""},"exp_admiral_b":{"key_value":25,"description":""},"exp_admiral_c":{"key_value":6,"description":""}}"#,
            ),
            (
                "battle_cost_template",
                r#"{"1":{"user_exp_award":1},"3":{"user_exp_award":0}}"#,
            ),
            ("item_data_statistics", "{}"),
            ("skill_data_template", "{}"),
            ("ship_skin_template", "{}"),
            ("ship_data_statistics", "{}"),
            ("ship_data_template", "{}"),
            ("ship_data_group", "{}"),
        ] {
            std::fs::write(dir.join(format!("{name}.json")), value).unwrap();
        }
        let data = crate::player::gamedata::GameData::load(&dir).unwrap();
        let exp = |system| [0, 1, 2, 3, 4].map(|score| commander_exp(&data, system, score));
        assert_eq!(exp(1), [0, 6, 25, 50, 65]);
        assert_eq!(exp(3), [0; 5]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn scenario_gold_matches_victory_and_boss_rewards() {
        assert!(scenario_gold(1, false).is_empty());
        assert_eq!(scenario_gold(4, false)[0].number, 9);
        assert_eq!(scenario_gold(3, true)[0].number, 44);
    }

    #[test]
    fn scenario_experience_uses_rank_morale_and_roles() {
        assert_eq!(scenario_ship_exp(80, 4, 121, false, false), 230);
        assert_eq!(scenario_ship_exp(80, 3, 100, true, true), 480);
        assert_eq!(scenario_ship_exp(80, 1, 0, false, false), 8);
    }

    #[test]
    fn daily_quick_projection_restores_unlocks_and_expires_counts() {
        use shokaku_core::wire::{WireMessage, WireValue};
        let mut state = BattlePacketState::default();
        state.quick_stages.insert(2000);
        state.quick_counts.insert(201, 2);
        state.quick_periods.insert(201, 100);
        let projected = WireMessage::parse(&project_daily(&[], &state, 99).unwrap()).unwrap();
        assert!(
            projected
                .fields
                .iter()
                .any(|field| field.tag == 5 && field.value == WireValue::Varint(2000))
        );
        let WireValue::LengthDelimited(row) = &projected
            .fields
            .iter()
            .find(|field| field.tag == 1)
            .unwrap()
            .value
        else {
            panic!()
        };
        assert_eq!(WireMessage::parse(row).unwrap().varint(2), Some(2));
        let expired = WireMessage::parse(&project_daily(&[], &state, 100).unwrap()).unwrap();
        let WireValue::LengthDelimited(row) = &expired
            .fields
            .iter()
            .find(|field| field.tag == 1)
            .unwrap()
            .value
        else {
            panic!()
        };
        assert_eq!(WireMessage::parse(row).unwrap().varint(2), Some(0));
    }

    #[test]
    fn daily_quick_rewards_use_client_stage_data() {
        let row = serde_json::json!({"award_display": [[2, 54103, "100%出現"], [2, 54104, "2~4"], [2, 59001, "少量"]]});
        let drops = daily_rewards(&row, 0);
        let encoded_row =
            serde_json::json!({"award_display": {"1": {"1": 2, "2": 54103, "3": "100%出現"}}});
        assert_eq!(daily_rewards(&encoded_row, 0)[0].id, 54103);
        assert_eq!(drops.len(), 3);
        assert!(
            drops
                .iter()
                .any(|drop| (drop.id, drop.number) == (54103, 1))
        );
        assert!(
            drops
                .iter()
                .any(|drop| (drop.id, drop.number) == (54104, 2))
        );
    }

    #[test]
    fn daily_quick_requires_a_successful_s_rank_and_returns_each_settlement() {
        let mut state = BattlePacketState::default();
        unlock_quick_stage(&mut state, 2, 1001, 3);
        unlock_quick_stage(&mut state, 1, 1001, 4);
        assert!(state.quick_stages.is_empty());
        unlock_quick_stage(&mut state, 2, 1001, 4);
        assert!(state.quick_stages.contains(&1001));
        assert!(!state.quick_stages.contains(&1002));
        assert_eq!(state.quick_stages.len(), 1);
        assert_ne!(
            (53_999 + SERVER_DAY_OFFSET_SECONDS) / 86_400,
            (54_000 + SERVER_DAY_OFFSET_SECONDS) / 86_400
        );
        assert!(state.valid());
        state.quick_counts.insert(1001, 101);
        assert!(!state.valid());
    }
}
