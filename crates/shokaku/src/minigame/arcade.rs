use crate::{
    network::router::{Commander, Ctx, Reply, Router},
    packet::{Packet, Required},
    player::{document::PlayerDocument, store::StoreError},
    proto::*,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct HubProgress {
    pub available_cnt: u32,
    pub used_cnt: u32,
    pub ultimate: u32,
    pub maxscores: Vec<ScorePair>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ScorePair {
    pub game_id: u32,
    pub first: u32,
    pub second: u32,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct MiniGameState {
    pub hubs: BTreeMap<u32, HubProgress>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hub_day: Option<u64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub elements: BTreeMap<u32, Vec<u32>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tower_scores: BTreeMap<u32, [[u32; 3]; 2]>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub play_times: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub play_tracking: BTreeMap<u32, [u32; 2]>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rank_opens: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub success_data: BTreeMap<u32, [u32; 3]>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub shrines: BTreeMap<u32, ShrineProgress>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct ShrineProgress {
    day: Option<u64>,
    remaining: u32,
    gold: u32,
    cards: BTreeMap<u32, u32>,
}

pub fn valid_state(state: &MiniGameState) -> bool {
    state.tower_scores.len() <= 512
        && state.play_tracking.len() <= 512
        && !state.play_tracking.contains_key(&0)
        && state.rank_opens.len() <= 512
        && !state.rank_opens.contains_key(&0)
        && state.shrines.len() <= 512
        && state
            .shrines
            .iter()
            .all(|(id, shrine)| *id != 0 && shrine.cards.len() <= 256)
        && state.success_data.len() <= 512
        && state
            .success_data
            .iter()
            .all(|(id, values)| *id == crate::minigame::success::BOAT_AD_HUB && values[1] > 0)
        && state.hubs.len() <= 512
        && state
            .hubs
            .iter()
            .all(|(id, hub)| *id != 0 && hub.maxscores.len() <= 512)
        && state.hub_day.is_none_or(|day| day <= 49_711)
        && state.play_times.len() <= 512
        && state
            .play_times
            .iter()
            .all(|(id, time)| *id != 0 && *time <= MAX_PLAY_TIME)
        && state.elements.len() <= 512
        && state
            .elements
            .iter()
            .all(|(id, values)| *id != 0 && values.len() <= 256)
}

pub struct HubData;
impl Packet for HubData {
    const REQUEST: u16 = 26101;
    const RESPONSE: u16 = 26102;
    type Request = Cs26101;
    type Response = Sc26102;
}

pub struct Operation;
impl Packet for Operation {
    const REQUEST: u16 = 26103;
    const RESPONSE: u16 = 26104;
    type Request = Cs26103;
    type Response = Sc26104;
}

pub struct Batch;
impl Packet for Batch {
    const REQUEST: u16 = 26105;
    const RESPONSE: u16 = 26104;
    type Request = Cs26105;
    type Response = Sc26104;

    fn valid_payload(payload: &[u8]) -> bool {
        let Some(wire) = crate::wire::WireMessage::parse(payload) else {
            return false;
        };
        wire.repeated(1).all(|value| {
            value
                .as_bytes()
                .is_some_and(|bytes| crate::wire::has_fields(bytes, Cs26103::REQUIRED))
        })
    }
}

pub struct TimeSubmit;
impl Packet for TimeSubmit {
    const REQUEST: u16 = 26110;
    const RESPONSE: u16 = 26110;
    type Request = Cs26110;
    type Response = Cs26110;
}

pub fn router(router: Router) -> Router {
    router
        .authed::<HubData, _>(hub_data)
        .authed_with_pushes::<Operation, _>(operation)
        .authed_many_with_pushes::<Batch, _>(batch)
        .authed_silent::<TimeSubmit, _>(time_submit)
}

const MAX_PLAY_TIME: u32 = 86_400;

fn record_time(state: &mut MiniGameState, game_id: u32, time: u32) -> Result<(), ()> {
    if game_id == 0
        || time > MAX_PLAY_TIME
        || (state.play_times.len() >= 512 && !state.play_times.contains_key(&game_id))
    {
        return Err(());
    }
    state.play_times.insert(game_id, time);
    Ok(())
}

fn time_submit(ctx: &Ctx<'_>, commander: Commander, req: Option<Cs26110>) {
    let Some(req) = req else { return };
    if !ctx
        .gamedata
        .is_some_and(|data| data.mini_game(req.gameid).is_some())
    {
        return;
    }
    if let Some(state) = ctx.player_state {
        let _ = state.write(Some(commander.0), |doc| {
            record_time(
                doc.mini_games.get_or_insert_with(MiniGameState::default),
                req.gameid,
                req.time,
            )
        });
    }
}

fn hubs(doc: &PlayerDocument) -> Vec<Minigamehub> {
    doc.mini_games
        .as_ref()
        .into_iter()
        .flat_map(|state| state.hubs.iter())
        .map(|(id, progress)| Minigamehub {
            id: *id,
            available_cnt: Some(progress.available_cnt),
            used_cnt: Some(progress.used_cnt),
            ultimate: Some(progress.ultimate),
            maxscores: progress
                .maxscores
                .iter()
                .map(|score| Kvdata2 {
                    key: score.game_id,
                    value1: score.first,
                    value2: score.second,
                })
                .collect(),
        })
        .collect()
}

fn hub_data(ctx: &Ctx<'_>, commander: Commander, req: Cs26101) -> Option<Sc26102> {
    let state = ctx.player_state?;
    if req.r#type != 1 {
        return Some(Sc26102 { hubs: Vec::new() });
    }
    let Some(data) = ctx.gamedata else {
        return Some(Sc26102 {
            hubs: state.read(Some(commander.0), hubs)?,
        });
    };
    let result = state.write(Some(commander.0), |doc| {
        let day = crate::meowfficer::economy::day(ctx.clock.unix_seconds(), &doc.region);
        crate::minigame::hub::refresh(
            doc.mini_games.get_or_insert_with(MiniGameState::default),
            data,
            day,
        )?;
        Ok::<_, ()>(hubs(doc))
    })?;
    result.ok().map(|hubs| Sc26102 { hubs })
}

fn operation(ctx: &Ctx<'_>, commander: Commander, req: Cs26103) -> Option<Reply<Sc26104>> {
    let hub_id = req.hubid;
    if let Some(data) = ctx
        .gamedata
        .filter(|data| data.mini_game_hub(hub_id).is_some())
    {
        let refreshed = ctx.player_state?.write(Some(commander.0), |doc| {
            let day = crate::meowfficer::economy::day(ctx.clock.unix_seconds(), &doc.region);
            crate::minigame::hub::refresh(
                doc.mini_games.get_or_insert_with(MiniGameState::default),
                data,
                day,
            )
        })?;
        if refreshed.is_err() {
            return Some(failure().into());
        }
    }
    let mut ships = Vec::new();
    let mut response = perform_operation(ctx, commander, req, &mut ships)?;
    if response.result == 0 {
        response.hub = Some(ctx.player_state?.read(Some(commander.0), |doc| {
            let progress = doc
                .mini_games
                .as_ref()
                .and_then(|state| state.hubs.get(&hub_id))
                .cloned()
                .unwrap_or_else(|| initial_hub(ctx, hub_id));
            hub_info(hub_id, &progress)
        })?);
        response.data.get_or_insert_with(Minigamedata::default);
    }
    Some(crate::activity::operations::with_ships(
        response.into(),
        ships,
    ))
}

fn initial_hub(ctx: &Ctx<'_>, hub_id: u32) -> HubProgress {
    let available_cnt = ctx
        .gamedata
        .and_then(|data| data.mini_game_hub(hub_id))
        .and_then(|config| config.get("reborn_times"))
        .and_then(|value| value.as_u64())
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or_default();
    let reward_need = ctx
        .gamedata
        .and_then(|data| data.mini_game_hub(hub_id))
        .and_then(|config| config.get("reward_need"))
        .and_then(|value| value.as_u64())
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or_default();
    HubProgress {
        available_cnt: available_cnt.min(reward_need),
        ..Default::default()
    }
}

fn hub_info(id: u32, progress: &HubProgress) -> Minigamehub {
    Minigamehub {
        id,
        available_cnt: Some(progress.available_cnt),
        used_cnt: Some(progress.used_cnt),
        ultimate: Some(progress.ultimate),
        maxscores: progress
            .maxscores
            .iter()
            .map(|score| Kvdata2 {
                key: score.game_id,
                value1: score.first,
                value2: score.second,
            })
            .collect(),
    }
}

fn perform_operation(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: Cs26103,
    ships: &mut Vec<Shipinfo>,
) -> Option<Sc26104> {
    if req.cmd == 1 {
        return complete_stage(ctx, commander, &req, ships);
    }
    if req.cmd == 2 {
        return claim_ultimate(ctx, commander, &req);
    }
    if req.cmd == 101 {
        return crate::minigame::success::route(ctx, commander, &req);
    }
    let game = req
        .args1
        .first()
        .and_then(|id| ctx.gamedata?.mini_game(*id));
    if req.cmd == 3
        && game.is_some_and(|game| game.hub_id == req.hubid && matches!(game.kind, Some(2 | 4)))
    {
        return special_elements(ctx, commander, &req, game?.kind == Some(4));
    }
    if req.cmd == 3
        && game.is_some_and(|game| game.hub_id == req.hubid && matches!(game.kind, Some(3 | 5)))
    {
        return shrine_operation(ctx, commander, &req, game?);
    }
    let rank_open = req.cmd == 100
        && req.hubid > 0
        && req.args1.len() == 2
        && req.args1[0] > 0
        && req.args1[1] == 103
        && game.is_some_and(|game| game.hub_id == req.hubid);
    if rank_open || valid_play(&req, game.map(|game| game.hub_id)) {
        let saved = ctx.player_state?.write(Some(commander.0), |doc| {
            let state = doc.mini_games.get_or_insert_with(MiniGameState::default);
            let game_id = req.args1[0];
            let count = if rank_open {
                state.rank_opens.entry(game_id).or_default()
            } else {
                &mut state.play_tracking.entry(game_id).or_default()[req.args1[1] as usize]
            };
            *count = count.saturating_add(1);
            Ok::<_, ()>(())
        })?;
        return Some(Sc26104 {
            result: u32::from(saved.is_err()),
            ..Default::default()
        });
    }
    if req.cmd != 4
        || req.hubid == 0
        || !(2..=3).contains(&req.args1.len())
        || game.is_none_or(|game| game.hub_id != req.hubid)
    {
        return Some(failure());
    }
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        let state = doc.mini_games.get_or_insert_with(MiniGameState::default);
        if state.hubs.len() >= 512 && !state.hubs.contains_key(&req.hubid) {
            return Err(());
        }
        let hub = state
            .hubs
            .entry(req.hubid)
            .or_insert_with(|| initial_hub(ctx, req.hubid));
        update_score(hub, &req.args1)?;
        Ok(())
    })?;
    Some(match result {
        Ok(()) => Sc26104 {
            result: 0,
            ..Default::default()
        },
        Err(StoreError::Rejected(())) | Err(StoreError::Persist(_)) => failure(),
    })
}

fn stage_reward(
    data: &crate::player::gamedata::GameData,
    hub_id: u32,
    args: &[u32],
    index: usize,
) -> Option<Dropinfo> {
    fn stages(game: &crate::player::gamedata::MiniGameConfig) -> Option<Vec<serde_json::Value>> {
        let config = game.simple_config_data.as_ref()?;
        config
            .get("drop_ids")
            .and_then(|v| crate::player::gamedata::value_entries_from(v.clone()).ok())
            .filter(|v| !v.is_empty())
            .or_else(|| {
                config
                    .get("drop")
                    .and_then(|v| crate::player::gamedata::value_entries_from(v.clone()).ok())
            })
    }
    let game = args
        .get(2)
        .and_then(|id| data.mini_game(*id))
        .filter(|game| game.hub_id == hub_id && stages(game).is_some_and(|s| !s.is_empty()))
        .or_else(|| {
            data.mini_games()
                .find(|game| game.hub_id == hub_id && stages(game).is_some_and(|s| !s.is_empty()))
        })?;
    let values =
        crate::player::gamedata::value_entries_from(stages(game)?.get(index)?.clone()).ok()?;
    let number = |i: usize| u32::try_from(values.get(i)?.as_u64()?).ok();
    Some(Dropinfo {
        r#type: number(0)?,
        id: number(1)?,
        number: number(2)?,
    })
}

fn complete_stage(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: &Cs26103,
    granted_ships: &mut Vec<Shipinfo>,
) -> Option<Sc26104> {
    let Some(data) = ctx.gamedata else {
        return Some(failure());
    };
    if data.mini_game_hub(req.hubid).is_none() {
        return Some(failure());
    }
    let snapshot = ctx.snapshot?;
    let inventory = crate::inventory::ledger::Inventory::from_login(
        snapshot.payload(11003)?,
        snapshot.payload(15001)?,
    )?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.mini_games.get_or_insert_with(MiniGameState::default);
        let hub = state
            .hubs
            .entry(req.hubid)
            .or_insert_with(|| initial_hub(ctx, req.hubid));
        if hub.available_cnt == 0 {
            return Err(());
        }
        let reward = stage_reward(data, req.hubid, &req.args1, hub.used_cnt as usize);
        hub.available_cnt -= 1;
        hub.used_cnt += 1;
        let awards: Vec<_> = reward.into_iter().collect();
        let ships = crate::activity::operations::grant(ctx, doc, Some(&inventory), &awards)?;
        Ok::<_, ()>((awards, ships))
    })?;
    Some(match result {
        Ok((award_list, ships)) => {
            *granted_ships = ships;
            Sc26104 {
                result: 0,
                award_list,
                ..Default::default()
            }
        }
        Err(_) => failure(),
    })
}

fn ultimate_award(
    data: &crate::player::gamedata::GameData,
    config: &serde_json::Value,
) -> Option<Vec<Dropinfo>> {
    let id = u32::try_from(config.get("reward")?.as_u64()?).ok()?;
    fn tuple(value: &serde_json::Value) -> Option<Dropinfo> {
        let n = |index| {
            u32::try_from(crate::player::gamedata::list_entry(value, index)?.as_u64()?)
                .ok()
                .filter(|&n| n > 0)
        };
        Some(Dropinfo {
            r#type: n(0)?,
            id: n(1)?,
            number: n(2)?,
        })
    }
    match id {
        0 => Some(Vec::new()),
        _ if data.world_config("drop_packs", id).is_some() => {
            let pack = data.world_config("drop_packs", id)?;
            let rows = pack
                .get("drops")
                .or_else(|| pack.get("fixed"))?
                .as_array()?;
            rows.iter().map(tuple).collect()
        }
        907552 => Some(vec![Dropinfo {
            r#type: 3,
            id: 150420,
            number: 1,
        }]),
        _ => tuple(config.get("reward_display")?)
            .filter(|item| matches!(item.r#type, 1..=3))
            .map(|item| vec![item]),
    }
}

fn claim_ultimate(ctx: &Ctx<'_>, commander: Commander, req: &Cs26103) -> Option<Sc26104> {
    let Some(config) = ctx.gamedata.and_then(|data| data.mini_game_hub(req.hubid)) else {
        return Some(failure());
    };
    let Some(need) = config.get("reward_need").and_then(|v| v.as_u64()) else {
        return Some(failure());
    };
    let Some(data) = ctx.gamedata else {
        return Some(failure());
    };
    let Some(award) = ultimate_award(data, config) else {
        return Some(failure());
    };
    let snapshot = ctx.snapshot?;
    let inventory = crate::inventory::ledger::Inventory::from_login(
        snapshot.payload(11003)?,
        snapshot.payload(15001)?,
    )?;
    let equipment = snapshot
        .payload(14001)
        .and_then(|payload| <Sc14001 as prost::Message>::decode(payload).ok());
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.mini_games.get_or_insert_with(MiniGameState::default);
        let hub = state
            .hubs
            .entry(req.hubid)
            .or_insert_with(|| initial_hub(ctx, req.hubid));
        if hub.ultimate != 0 || u64::from(hub.used_cnt) < need {
            return Err(());
        }
        hub.ultimate = 1;
        let mut ledger = doc.inventory.clone().unwrap_or_default();
        for item in &award {
            match item.r#type {
                1 | 2 => {
                    ledger = inventory
                        .grant(
                            &ledger,
                            &[crate::inventory::ledger::Drop {
                                kind: crate::inventory::ledger::DropKind::from_lua(item.r#type),
                                id: item.id,
                                count: u64::from(item.number),
                            }],
                        )
                        .map_err(|_| ())?;
                }
                3 => {
                    let count = equipment
                        .as_ref()
                        .ok_or(())?
                        .equip_list
                        .iter()
                        .filter(|equip| equip.id == item.id)
                        .map(|equip| equip.count)
                        .sum::<u32>();
                    let counts = &mut doc.equipment.get_or_insert_with(Default::default).counts;
                    let count = counts.entry(item.id).or_insert(count);
                    *count = count.checked_add(item.number).ok_or(())?;
                }
                _ => return Err(()),
            }
        }
        doc.inventory = Some(ledger);
        Ok::<_, ()>(())
    })?;
    Some(match result {
        Ok(()) => Sc26104 {
            result: 0,
            award_list: award,
            ..Default::default()
        },
        Err(_) => failure(),
    })
}

fn special_elements(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: &Cs26103,
    tower: bool,
) -> Option<Sc26104> {
    let [game_id, subcommand, rest @ ..] = req.args1.as_slice() else {
        return Some(failure());
    };
    if !matches!((*subcommand, rest.len()), (1..=4, 0..=256)) {
        return Some(failure());
    }
    let state = ctx.player_state?;
    let result = state.write(Some(commander.0), |doc| {
        let state = doc.mini_games.get_or_insert_with(MiniGameState::default);
        let datas = update_elements(state, *game_id, *subcommand, rest)?;
        if tower && matches!(subcommand, 3 | 4) && !rest.is_empty() {
            let [score, page @ 1..=3] = *rest else {
                return Err(());
            };
            let records = state.tower_scores.entry(*game_id).or_default();
            let best = &mut records[(*subcommand - 3) as usize][(page - 1) as usize];
            *best = (*best).max(score);
        }
        let date1_key_value_list = state
            .tower_scores
            .get(game_id)
            .into_iter()
            .flat_map(|records| {
                records
                    .iter()
                    .enumerate()
                    .map(|(group, scores)| Keyvaluelist {
                        key: group as u32 + 1,
                        value_list: scores
                            .iter()
                            .enumerate()
                            .map(|(page, &score)| MiniGameKeyValue {
                                key: page as u32 + 1,
                                value: if group == 0 { 0 } else { score },
                                value2: (group == 0).then_some(score),
                            })
                            .collect(),
                    })
            })
            .collect();
        Ok((datas, date1_key_value_list))
    })?;
    Some(match result {
        Ok((datas, date1_key_value_list)) => Sc26104 {
            result: 0,
            data: Some(Minigamedata {
                id: *game_id,
                datas,
                date1_key_value_list,
            }),
            ..Default::default()
        },
        Err(StoreError::Rejected(())) | Err(StoreError::Persist(_)) => failure(),
    })
}

fn shrine_operation(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: &Cs26103,
    game: &crate::player::gamedata::MiniGameConfig,
) -> Option<Sc26104> {
    let Some((cost, wishes)) = game.config_data.as_ref().and_then(|v| {
        let config = crate::player::gamedata::value_entries_from(v.clone()).ok()?;
        Some((
            config.first()?.as_u64()?,
            u32::try_from(config.get(2)?.as_u64()?).ok()?,
        ))
    }) else {
        return Some(failure());
    };
    let snapshot = ctx.snapshot?;
    let inventory = crate::inventory::ledger::Inventory::from_login(
        snapshot.payload(11003)?,
        snapshot.payload(15001)?,
    )?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let day = crate::meowfficer::economy::day(ctx.clock.unix_seconds(), &doc.region);
        let state = doc.mini_games.get_or_insert_with(MiniGameState::default);
        let shrine = state.shrines.entry(game.id).or_default();
        if shrine.day != Some(day) {
            shrine.day = Some(day);
            shrine.remaining = wishes;
        }
        let op = *req.args1.get(1).ok_or(())?;
        let kind = game.kind.ok_or(())?;
        if op != 1 {
            if !matches!((kind, op), (3, 2 | 3) | (5, 2)) || (op == 2 && shrine.remaining == 0) {
                return Err(());
            }
            if kind == 5 && req.args1.len() < 5 {
                return Err(());
            }
            if cost != 0 {
                let ledger = inventory
                    .spend(
                        &doc.inventory.clone().unwrap_or_default(),
                        &[crate::inventory::ledger::Cost {
                            kind: crate::inventory::ledger::DropKind::Resource,
                            id: 1,
                            count: cost,
                        }],
                    )
                    .map_err(|_| ())?;
                doc.inventory = Some(ledger);
            }
            if op == 2 {
                shrine.remaining -= 1;
            }
            if kind == 3 {
                shrine.gold = shrine
                    .gold
                    .saturating_add(u32::try_from(cost).unwrap_or(u32::MAX));
            } else {
                shrine.cards.insert(req.args1[3], req.args1[4]);
            }
        }
        let datas = if kind == 3 {
            if op == 1 {
                vec![shrine.remaining, shrine.gold]
            } else {
                vec![shrine.gold]
            }
        } else if op == 1 {
            vec![shrine.remaining]
        } else {
            Vec::new()
        };
        let date1_key_value_list = if kind == 5 {
            vec![Keyvaluelist {
                key: 1,
                value_list: shrine
                    .cards
                    .iter()
                    .map(|(&key, &value)| MiniGameKeyValue {
                        key,
                        value,
                        value2: None,
                    })
                    .collect(),
            }]
        } else {
            Vec::new()
        };
        Ok::<_, ()>(Minigamedata {
            id: game.id,
            datas,
            date1_key_value_list,
        })
    })?;
    Some(match result {
        Ok(data) => Sc26104 {
            result: 0,
            data: Some(data),
            ..Default::default()
        },
        Err(_) => failure(),
    })
}

fn update_elements(
    state: &mut MiniGameState,
    game_id: u32,
    subcommand: u32,
    values: &[u32],
) -> Result<Vec<u32>, ()> {
    if subcommand == 2 {
        if state.elements.len() >= 512 && !state.elements.contains_key(&game_id) {
            return Err(());
        }
        state.elements.insert(game_id, values.to_vec());
    }
    Ok(state.elements.get(&game_id).cloned().unwrap_or_default())
}

fn valid_play(req: &Cs26103, game_hub: Option<u32>) -> bool {
    req.cmd == 5
        && req.hubid > 0
        && req.args1.len() == 2
        && req.args1[1] <= 1
        && game_hub == Some(req.hubid)
}

fn update_score(hub: &mut HubProgress, args: &[u32]) -> Result<(), ()> {
    let game_id = args[0];
    let second = args.get(2).copied().unwrap_or_default();
    match hub.maxscores.iter_mut().find(|s| s.game_id == game_id) {
        Some(score) => {
            if (args[1], second) > (score.first, score.second) {
                score.first = args[1];
                score.second = second;
            }
        }
        None => {
            if hub.maxscores.len() >= 512 {
                return Err(());
            }
            hub.maxscores.push(ScorePair {
                game_id,
                first: args[1],
                second,
            });
        }
    }
    hub.maxscores.sort_by_key(|score| score.game_id);
    Ok(())
}

fn batch(ctx: &Ctx<'_>, commander: Commander, req: Cs26105) -> Option<Vec<Reply<Sc26104>>> {
    if req.combine.is_empty() {
        return Some(vec![failure().into()]);
    }
    Some(
        req.combine
            .into_iter()
            .map(|operation_request| {
                operation(ctx, commander, operation_request).unwrap_or_else(|| failure().into())
            })
            .collect(),
    )
}

fn failure() -> Sc26104 {
    Sc26104 {
        result: 1,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn play_time_persists_and_rejects_invalid_state() {
        let mut state = MiniGameState::default();
        record_time(&mut state, 7, 42).unwrap();
        record_time(&mut state, 7, 50).unwrap();
        assert!(record_time(&mut state, 0, 1).is_err());
        assert!(record_time(&mut state, 7, MAX_PLAY_TIME + 1).is_err());
        let restored: MiniGameState =
            serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        assert_eq!(restored.play_times.get(&7), Some(&50));
        assert!(valid_state(&restored));
        state.play_times.insert(0, 1);
        assert!(!valid_state(&state));
    }

    #[test]
    fn special_elements_persist_and_reload_per_game() {
        let mut state = MiniGameState::default();
        assert!(update_elements(&mut state, 4, 1, &[]).unwrap().is_empty());
        update_elements(&mut state, 4, 2, &[12, 34]).unwrap();
        update_elements(&mut state, 5, 2, &[56]).unwrap();
        let bytes = serde_json::to_vec(&state).unwrap();
        let mut loaded: MiniGameState = serde_json::from_slice(&bytes).unwrap();
        assert!(valid_state(&loaded));
        assert_eq!(update_elements(&mut loaded, 4, 1, &[]).unwrap(), [12, 34]);
        assert_eq!(update_elements(&mut loaded, 5, 1, &[]).unwrap(), [56]);
        loaded.elements.insert(6, vec![0; 257]);
        assert!(!valid_state(&loaded));
    }

    #[test]
    fn play_tracking_validates_game_hub_and_result() {
        let mut req = Cs26103 {
            hubid: 3,
            cmd: 5,
            args1: vec![7, 0],
        };
        assert!(valid_play(&req, Some(3)));
        req.args1[1] = 1;
        assert!(valid_play(&req, Some(3)));
        assert!(!valid_play(&req, Some(4)));
        assert!(!valid_play(&req, None));
        req.args1[1] = 2;
        assert!(!valid_play(&req, Some(3)));
        req.args1.pop();
        assert!(!valid_play(&req, Some(3)));
    }

    #[test]
    fn score_keeps_best_primary_and_tiebreaking_secondary() {
        let mut hub = HubProgress::default();
        update_score(&mut hub, &[8, 100, 20]).unwrap();
        update_score(&mut hub, &[8, 90, 5]).unwrap();
        assert_eq!((hub.maxscores[0].first, hub.maxscores[0].second), (100, 20));
        update_score(&mut hub, &[8, 100, 25]).unwrap();
        assert_eq!((hub.maxscores[0].first, hub.maxscores[0].second), (100, 25));
        update_score(&mut hub, &[8, 110]).unwrap();
        assert_eq!((hub.maxscores[0].first, hub.maxscores[0].second), (110, 0));
    }

    #[test]
    fn preserves_two_max_score_values_per_game() {
        let mut state = MiniGameState::default();
        state.hubs.insert(
            4,
            HubProgress {
                maxscores: vec![ScorePair {
                    game_id: 8,
                    first: 20,
                    second: 3,
                }],
                ..Default::default()
            },
        );
        let doc = PlayerDocument {
            mini_games: Some(state),
            ..Default::default()
        };
        let result = hubs(&doc);
        assert_eq!(result[0].id, 4);
        assert_eq!(result[0].maxscores[0].key, 8);
        assert_eq!(result[0].maxscores[0].value1, 20);
        assert_eq!(result[0].maxscores[0].value2, 3);
    }
}
