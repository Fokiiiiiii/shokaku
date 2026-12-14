use crate::{
    inventory::ledger::{Cost, Drop, DropKind, Inventory},
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    proto::{self, Sc13001},
};
use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

const CAMPAIGN: u32 = 1;
const WORLD: u32 = 2;
const BOSS: u32 = 3;
const RUSH: u32 = 4;
const MAX_SORTIES: u32 = 20;
const MAX_SAVED_SORTIES: usize = 20;
const MAX_DELEGATED_MAPS: usize = 2_000;
const DAILY_TIME_LIMIT: u32 = 28_800;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AutoOps {
    pub day: u64,
    pub time_used: u32,
    pub oil: u32,
    #[serde(deserialize_with = "deserialize_battles")]
    pub battles: Vec<AutoBattle>,
    #[serde(deserialize_with = "deserialize_delegated_maps")]
    pub delegated_maps: BTreeSet<u32>,
}

fn deserialize_battles<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<AutoBattle>, D::Error> {
    let battles = Vec::<AutoBattle>::deserialize(deserializer)?;
    if battles.len() > MAX_SAVED_SORTIES {
        return Err(serde::de::Error::custom("too many auto sorties"));
    }
    Ok(battles)
}

fn deserialize_delegated_maps<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeSet<u32>, D::Error> {
    let maps = BTreeSet::<u32>::deserialize(deserializer)?;
    if maps.len() > MAX_DELEGATED_MAPS || maps.contains(&0) {
        return Err(serde::de::Error::custom("invalid delegated map state"));
    }
    Ok(maps)
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AutoBattle {
    pub kind: u32,
    pub id: u32,
    pub finish_at: u32,
    pub ticket_time: u32,
    pub seconds: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    remaster_spent: Option<u32>,
}

impl AutoBattle {
    fn packet(&self) -> proto::ChapterAutoBattle {
        proto::ChapterAutoBattle {
            r#type: self.kind,
            id: self.id,
            time: self.finish_at,
            ticket_time: self.ticket_time,
            seconds: self.seconds,
        }
    }
}

pub struct Flush;
impl Packet for Flush {
    const REQUEST: u16 = 13009;
    const RESPONSE: u16 = 13010;
    type Request = proto::Cs13009;
    type Response = proto::Sc13010;
}

pub struct Start;
impl Packet for Start {
    const REQUEST: u16 = 13012;
    const RESPONSE: u16 = 13013;
    type Request = proto::Cs13012;
    type Response = proto::Sc13013;
}

pub struct End;
impl Packet for End {
    const REQUEST: u16 = 13014;
    const RESPONSE: u16 = 13015;
    type Request = proto::Cs13014;
    type Response = proto::Sc13015;
}

pub struct StartWorld;
impl Packet for StartWorld {
    const REQUEST: u16 = 13018;
    const RESPONSE: u16 = 13019;
    type Request = proto::Cs13018;
    type Response = proto::Sc13019;
}

fn number(row: &Value, key: &str) -> Option<u32> {
    u32::try_from(row.get(key)?.as_u64()?).ok()
}

fn campaign_config(data: &crate::player::gamedata::GameData, kind: u32, id: u32) -> Option<&Value> {
    match kind {
        CAMPAIGN => data.chapter_auto_statistics.get(&id),
        BOSS => data.world_config("expedition_auto_statistics", id),
        RUSH => data.world_config("activity_series_enemy_auto", id),
        _ => None,
    }
}

fn campaign_seconds(record: u32, row: &Value) -> u32 {
    let rate = row.get("time_rate").and_then(Value::as_f64).unwrap_or(1.0);
    let correction = number(row, "time_correction").unwrap_or(0);
    ((f64::from(record) * rate).floor() as u32)
        .saturating_add(correction)
        .max(1)
}

fn world_class_exp(row: Option<&Value>) -> u32 {
    row.and_then(|row| number(row, "drop_expbook")).unwrap_or(0)
}

fn valid_map_batch(ids: &[u32]) -> bool {
    !ids.is_empty()
        && ids.len() <= MAX_SORTIES as usize
        && ids.iter().copied().collect::<BTreeSet<_>>().len() == ids.len()
}

fn initial(ctx: &Ctx<'_>, now: u32, region: &str) -> Option<AutoOps> {
    let login = Sc13001::decode(ctx.snapshot?.payload(13001)?).ok()?;
    let delegated_maps = ctx
        .snapshot?
        .payload(33001)
        .and_then(|payload| proto::Sc33001::decode(payload).ok())
        .and_then(|state| state.world)
        .map(|world| world.random_map_id_list_by_auto.into_iter().collect())
        .unwrap_or_default();
    Some(AutoOps {
        day: crate::meowfficer::economy::day(now, region),
        time_used: login.time_acc,
        oil: login.oil,
        battles: login
            .chapter_auto_battle_list
            .into_iter()
            .map(|battle| AutoBattle {
                kind: battle.r#type,
                id: battle.id,
                finish_at: battle.time,
                ticket_time: battle.ticket_time,
                seconds: battle.seconds,
                remaster_spent: None,
            })
            .collect(),
        delegated_maps,
    })
}

fn current(ctx: &Ctx<'_>, state: Option<&AutoOps>, now: u32, region: &str) -> Option<AutoOps> {
    let mut state = state.cloned().or_else(|| initial(ctx, now, region))?;
    let day = crate::meowfficer::economy::day(now, region);
    if state.day != day {
        state.day = day;
        state.time_used = 0;
    }
    (state.battles.len() <= MAX_SAVED_SORTIES).then_some(state)
}

pub fn project(payload: &[u8], state: &AutoOps, now: u32, region: &str) -> Option<Vec<u8>> {
    let mut login = Sc13001::decode(payload).ok()?;
    apply(&mut login, state, now, region)?;
    Some(login.encode_to_vec())
}

pub(crate) fn apply(login: &mut Sc13001, state: &AutoOps, now: u32, region: &str) -> Option<()> {
    login.chapter_auto_battle_list = state.battles.iter().map(AutoBattle::packet).collect();
    let day = crate::meowfficer::economy::day(now, region);
    login.time_acc = if state.day == day { state.time_used } else { 0 };
    login.oil = state.oil;
    Some(())
}

pub fn flush(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs13009,
) -> Option<Reply<proto::Sc13010>> {
    if request.r#type != 0 {
        return Some(
            proto::Sc13010 {
                result: 1,
                collection_list: Vec::new(),
            }
            .into(),
        );
    }
    let snapshot = ctx.snapshot?;
    let player = ctx.player_state?;
    let payload = snapshot.payload(13002)?;
    let project = |doc: &crate::player::document::PlayerDocument| {
        let bytes = crate::operations::commission_run::projected_events(payload, doc)?;
        proto::Sc13002::decode(bytes.as_slice()).ok()
    };
    let (state, slots_changed) = if let Some(data) = ctx.gamedata {
        player
            .write(Some(commander.0), |doc| {
                let old_slots = project(doc).ok_or(())?.max_team;
                let state = crate::operations::commission_run::refresh(
                    snapshot,
                    data,
                    doc,
                    ctx.clock.unix_seconds(),
                )
                .ok_or(())?;
                let slots_changed = state.max_team != old_slots;
                Ok::<_, ()>((state, slots_changed))
            })?
            .ok()?
    } else {
        (player.read(Some(commander.0), project)??, false)
    };
    let mut reply = Reply::from(proto::Sc13010 {
        result: 0,
        collection_list: state.collection_list.clone(),
    });
    if slots_changed {
        reply = reply.with_push(13002, &state);
    }
    Some(reply)
}

pub fn start(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs13012,
) -> Option<proto::Sc13013> {
    let now = ctx.clock.unix_seconds();
    let snapshot = Sc13001::decode(ctx.snapshot?.payload(13001)?).ok()?;
    let config = ctx.gamedata?;
    let inventory = Inventory::starting(ctx.snapshot?)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = current(ctx, doc.chapter_auto_ops.as_ref(), now, &doc.region).ok_or(())?;
        let row = campaign_config(config, request.r#type, request.id).ok_or(())?;
        let record = (request.r#type == CAMPAIGN)
            .then(|| doc.chapter_auto_records.get(&request.id).copied())
            .flatten()
            .or_else(|| {
                snapshot
                    .chapter_auto_record_list
                    .iter()
                    .find(|r| r.r#type == request.r#type && r.id == request.id)
                    .map(|r| r.seconds)
            })
            .ok_or(())?;
        let cleared = request.r#type != CAMPAIGN
            || doc
                .chapter_progress
                .get(&request.id)
                .and_then(|bytes| proto::Chapterinfo::decode(bytes.as_slice()).ok())
                .or_else(|| {
                    snapshot
                        .chapter_list
                        .iter()
                        .find(|chapter| chapter.id == request.id)
                        .cloned()
                })
                .is_some_and(|chapter| chapter.progress >= 100);
        if !cleared
            || request.num == 0
            || request.num > MAX_SORTIES
            || request.ticket_num > request.num
            || record == 0
            || !state.battles.is_empty()
        {
            return Err(());
        }
        let mut auto_time = doc
            .chapter_auto_time
            .clone()
            .or_else(|| crate::chapter::auto_time::initial(&snapshot, state.day))
            .ok_or(())?;
        let mut tickets: Vec<_> = auto_time
            .tickets
            .iter_mut()
            .filter(|ticket| ticket.kind == 1 && ticket.expires >= now && ticket.count > 0)
            .collect();
        tickets.sort_by_key(|ticket| ticket.expires);
        if tickets.iter().map(|ticket| ticket.count).sum::<u32>() < request.ticket_num {
            return Err(());
        }
        let mut ticket_count = request.ticket_num;
        let mut expiries = Vec::new();
        for ticket in tickets {
            let used = ticket.count.min(ticket_count);
            expiries.extend(std::iter::repeat_n(ticket.expires, used as usize));
            ticket.count -= used;
            ticket_count -= used;
            if ticket_count == 0 {
                break;
            }
        }
        auto_time.tickets.retain(|ticket| ticket.count > 0);
        let oil_cost = number(row, "oil_limit")
            .ok_or(())?
            .checked_mul(request.ticket_num)
            .ok_or(())?;
        let reserved_oil = oil_cost.min(state.oil);
        let resource_oil = oil_cost.saturating_sub(reserved_oil);
        let ledger = doc.inventory.clone().unwrap_or_default();
        let ledger = if resource_oil == 0 {
            ledger
        } else {
            inventory
                .spend(
                    &ledger,
                    &[Cost {
                        kind: DropKind::Resource,
                        id: 2,
                        count: u64::from(resource_oil),
                    }],
                )
                .map_err(|_| ())?
        };
        let remaster_cost = match request.r#type {
            CAMPAIGN => super::remaster_tickets::campaign_cost(config, request.id),
            RUSH => super::remaster_tickets::rush_cost(
                config,
                number(row, "link_id").unwrap_or(0),
                request.id,
            ),
            _ => 0,
        };
        super::remaster_tickets::spend(
            doc,
            &snapshot,
            config,
            now,
            remaster_cost.checked_mul(request.ticket_num).ok_or(())?,
        )?;
        let seconds = campaign_seconds(record, row).max(1);
        let requested = seconds.saturating_mul(request.num);
        let extra = if doc
            .chapter_auto_time
            .as_ref()
            .is_some_and(|time| time.day == state.day)
        {
            doc.chapter_auto_time.as_ref().map_or(0, |time| time.extra)
        } else {
            0
        };
        let remaining = DAILY_TIME_LIMIT
            .saturating_add(extra)
            .saturating_sub(state.time_used);
        if remaining == 0
            || remaining <= seconds.saturating_mul(request.num.saturating_sub(1))
            || requested > MAX_SORTIES * DAILY_TIME_LIMIT
        {
            return Err(());
        }
        let mut battles = Vec::new();
        for seq in 0..request.num {
            battles.push(AutoBattle {
                kind: request.r#type,
                id: request.id,
                finish_at: now.saturating_add(seconds.saturating_mul(seq + 1)),
                ticket_time: expiries.get(seq as usize).copied().unwrap_or(0),
                seconds,
                remaster_spent: Some(if seq < request.ticket_num {
                    remaster_cost
                } else {
                    0
                }),
            });
        }
        state.time_used = state.time_used.saturating_add(requested);
        state.oil -= reserved_oil;
        state.battles = battles.clone();
        doc.inventory = Some(ledger);
        doc.chapter_auto_time = Some(auto_time);
        doc.chapter_auto_ops = Some(state);
        Ok::<_, ()>(battles)
    });
    let (result, chapter_auto_battle_list) = match result? {
        Ok(list) => (0, list.into_iter().map(|battle| battle.packet()).collect()),
        Err(_) => (1, Vec::new()),
    };
    Some(proto::Sc13013 {
        result,
        chapter_auto_battle_list,
    })
}

pub fn start_world(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs13018,
) -> Option<proto::Sc13019> {
    let now = ctx.clock.unix_seconds();
    let config = ctx.gamedata?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = current(ctx, doc.chapter_auto_ops.as_ref(), now, &doc.region).ok_or(())?;
        let world = doc.world.as_mut().ok_or(())?;
        if !valid_map_batch(&request.map_id_list) || !state.battles.is_empty() {
            return Err(());
        }
        let mut seen = BTreeSet::new();
        let mut total_cost = 0u32;
        let mut battles = Vec::new();
        let mut finish = now;
        for id in &request.map_id_list {
            let row = config.world_auto_statistics.get(id).ok_or(())?;
            if !seen.insert(*id) || state.delegated_maps.contains(id) {
                return Err(());
            }
            let cost = number(row, "oil_limit").ok_or(())?;
            let seconds = number(row, "time_correction").ok_or(())?;
            total_cost = total_cost.checked_add(cost).ok_or(())?;
            finish = finish.saturating_add(seconds);
            battles.push(AutoBattle {
                kind: WORLD,
                id: *id,
                finish_at: finish,
                ticket_time: 0,
                seconds,
                remaster_spent: None,
            });
        }
        let reserve_spent = world.action_power_extra.min(total_cost);
        let normal_spent = total_cost - reserve_spent;
        if world.action_power < normal_spent {
            return Err(());
        }
        world.action_power_extra -= reserve_spent;
        world.action_power -= normal_spent;
        state.battles = battles.clone();
        doc.chapter_auto_ops = Some(state);
        Ok::<_, ()>(battles)
    });
    let (result, chapter_auto_battle_list) = match result? {
        Ok(list) => (0, list.into_iter().map(|battle| battle.packet()).collect()),
        Err(_) => (1, Vec::new()),
    };
    Some(proto::Sc13019 {
        result,
        chapter_auto_battle_list,
    })
}

pub fn end(
    ctx: &Ctx<'_>,
    commander: Commander,
    _request: proto::Cs13014,
) -> Option<proto::Sc13015> {
    let now = ctx.clock.unix_seconds();
    let gamedata = ctx.gamedata?;
    let login = Sc13001::decode(ctx.snapshot?.payload(13001)?).ok()?;
    let inventory = Inventory::starting(ctx.snapshot?)?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let mut state = current(ctx, doc.chapter_auto_ops.as_ref(), now, &doc.region).ok_or(())?;
        if state.battles.is_empty() {
            return Err(());
        }
        let mut class_exp = 0u32;
        let mut book_count = 0u32;
        let mut seconds = 0u32;
        let mut oil = 0u32;
        let mut world_ap = 0u32;
        let mut remaster_refund = 0u32;
        let mut ticket_refunds = std::collections::BTreeMap::<u32, u32>::new();
        for battle in &state.battles {
            if battle.finish_at <= now {
                if let Some(row) = campaign_config(gamedata, battle.kind, battle.id) {
                    class_exp =
                        class_exp.saturating_add(number(row, "base_class_exp").unwrap_or(0));
                    if battle.ticket_time != 0 {
                        book_count =
                            book_count.saturating_add(number(row, "drop_expbook").unwrap_or(0));
                    }
                    if battle.kind == CAMPAIGN || battle.kind == RUSH {
                        let act = if battle.kind == RUSH {
                            number(row, "link_id").unwrap_or(0)
                        } else {
                            0
                        };
                        super::remaster_award::record_clear(doc, gamedata, act, battle.id, 1);
                    }
                } else if battle.kind == WORLD {
                    class_exp = class_exp.saturating_add(world_class_exp(
                        gamedata.world_auto_statistics.get(&battle.id),
                    ));
                    state.delegated_maps.insert(battle.id);
                }
            } else {
                seconds = seconds.saturating_add(battle.seconds);
                if battle.kind == WORLD {
                    world_ap = world_ap.saturating_add(
                        gamedata
                            .world_auto_statistics
                            .get(&battle.id)
                            .and_then(|row| number(row, "oil_limit"))
                            .unwrap_or(0),
                    );
                } else if battle.ticket_time != 0 {
                    oil = oil.saturating_add(
                        campaign_config(gamedata, battle.kind, battle.id)
                            .and_then(|row| number(row, "oil_limit"))
                            .unwrap_or(0),
                    );
                    remaster_refund =
                        remaster_refund.saturating_add(battle.remaster_spent.unwrap_or(0));
                    if battle.ticket_time >= now {
                        *ticket_refunds.entry(battle.ticket_time).or_default() += 1;
                    }
                }
            }
        }
        let finished = state.battles.iter().any(|battle| battle.finish_at <= now);
        state.time_used = state.time_used.saturating_sub(seconds);
        state.oil = state.oil.saturating_add(oil);
        state.battles.clear();
        let mut chapter_auto_ticket_list = Vec::new();
        if !ticket_refunds.is_empty() {
            let mut auto_time = doc
                .chapter_auto_time
                .clone()
                .or_else(|| crate::chapter::auto_time::initial(&login, state.day))
                .ok_or(())?;
            for (expiry, count) in ticket_refunds {
                if let Some(ticket) = auto_time
                    .tickets
                    .iter_mut()
                    .find(|ticket| ticket.kind == 1 && ticket.expires == expiry)
                {
                    ticket.count = ticket.count.saturating_add(count);
                } else {
                    auto_time.tickets.push(crate::chapter::auto_time::Ticket {
                        kind: 1,
                        expires: expiry,
                        count,
                    });
                }
                chapter_auto_ticket_list.push(proto::ChapterAutoTicket {
                    r#type: 1,
                    time: expiry,
                    num: count,
                });
            }
            doc.chapter_auto_time = Some(auto_time);
        }
        if world_ap != 0
            && let Some(world) = doc.world.as_mut()
        {
            let max = crate::world::state::WORLD_MAX_STAMINA;
            let total = world
                .action_power
                .saturating_add(world.action_power_extra)
                .saturating_add(world_ap);
            world.action_power = total.min(max);
            world.action_power_extra = total.saturating_sub(max);
        }
        doc.chapter_auto_ops = Some(state);
        super::remaster_tickets::refund(doc, gamedata, remaster_refund);
        if class_exp != 0
            && let Some(academy) = ctx
                .snapshot
                .and_then(|s| proto::Sc22001::decode(s.payload(22001)?).ok())
        {
            let entry = doc.academy.get_or_insert_with(Default::default);
            let cap = gamedata
                .world_config("class_upgrade_template", academy.class_lv)
                .and_then(|row| number(row, "store"))
                .unwrap_or(u32::MAX);
            let current = entry.auto_proficiency.unwrap_or(academy.class.proficiency);
            entry.auto_proficiency = Some(current.saturating_add(class_exp).min(cap.max(current)));
        }
        let mut drops = Vec::new();
        if book_count > 0 {
            let drop = proto::Dropinfo {
                r#type: 2,
                id: 16501,
                number: book_count,
            };
            let ledger = doc.inventory.clone().unwrap_or_default();
            doc.inventory = Some(
                inventory
                    .grant(
                        &ledger,
                        &[Drop {
                            kind: DropKind::Item,
                            id: 16501,
                            count: u64::from(book_count),
                        }],
                    )
                    .map_err(|_| ())?,
            );
            drops.push(drop);
        }
        Ok::<_, ()>((
            finished,
            seconds,
            oil,
            world_ap,
            class_exp,
            drops,
            chapter_auto_ticket_list,
        ))
    });
    let (result, seconds, oil, world_ap, class_exp, drop_list, chapter_auto_ticket_list) =
        match result? {
            Ok((_finished, seconds, oil, world_ap, class_exp, drop_list, tickets)) => {
                (0, seconds, oil, world_ap, class_exp, drop_list, tickets)
            }
            Err(_) => (1, 0, 0, 0, 0, Vec::new(), Vec::new()),
        };
    Some(proto::Sc13015 {
        result,
        drop_list,
        chapter_auto_ticket_list,
        oil,
        seconds,
        world_ap,
        class_exp,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campaign_time_uses_table_multiplier_and_correction() {
        let row = serde_json::json!({"time_rate": 1.25, "time_correction": 12});
        assert_eq!(campaign_seconds(100, &row), 137);
    }

    #[test]
    fn completed_world_sortie_uses_configured_class_exp() {
        let row = serde_json::json!({"drop_expbook": 120});
        assert_eq!(world_class_exp(Some(&row)), 120);
        assert_eq!(world_class_exp(None), 0);
    }

    #[test]
    fn world_request_rejects_duplicate_maps_and_empty_batch() {
        assert!(!valid_map_batch(&[]));
        assert!(!valid_map_batch(&[11, 11]));
        assert!(valid_map_batch(&[11, 12]));
    }

    #[test]
    fn pending_sorties_round_trip_in_player_state() {
        let state = AutoOps {
            day: 7,
            time_used: 300,
            oil: 25,
            battles: vec![AutoBattle {
                kind: CAMPAIGN,
                id: 101,
                finish_at: 500,
                ticket_time: 450,
                seconds: 300,
                remaster_spent: Some(5),
            }],
            delegated_maps: BTreeSet::from([11, 12]),
        };
        let bytes = serde_json::to_vec(&state).unwrap();
        let loaded: AutoOps = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(loaded.battles[0].finish_at, 500);
        assert_eq!(loaded.delegated_maps, BTreeSet::from([11, 12]));
    }
}
