use prost::Message;
use serde::{Deserialize, Serialize};
use shokaku_core::proto::{
    ChapterAutoBattle, ChapterAutoTicket, Cs13012, Cs13014, Sc13001, Sc13013, Sc13015,
};

const CAMPAIGN: u32 = 1;
const MAX_SORTIES: u32 = 30;
const OIL_COST_PER_TICKET: u32 = 0;
const CLASS_EXP_PER_SORTIE: u32 = 0;
const WORLD: u32 = 2;

pub struct Start;
impl crate::packet::Packet for Start {
    const REQUEST: u16 = 13012;
    const RESPONSE: u16 = 13013;
    type Request = Cs13012;
    type Response = Sc13013;
}

pub struct End;
impl crate::packet::Packet for End {
    const REQUEST: u16 = 13014;
    const RESPONSE: u16 = 13015;
    type Request = Cs13014;
    type Response = Sc13015;
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AutoRun {
    battles: Vec<Battle>,
    tickets: Vec<Ticket>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Battle {
    kind: u32,
    id: u32,
    finish: u32,
    ticket_time: u32,
    seconds: u32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Ticket {
    kind: u32,
    time: u32,
    num: u32,
}

pub fn valid(state: Option<&AutoRun>) -> bool {
    state.is_none_or(|state| {
        state.battles.len() <= MAX_SORTIES as usize
            && state.battles.iter().all(|battle| {
                matches!(battle.kind, CAMPAIGN | WORLD)
                    && battle.id > 0
                    && battle.finish > 0
                    && battle.seconds > 0
            })
            && state.tickets.len() <= 1024
            && state
                .tickets
                .iter()
                .all(|ticket| (1..=3).contains(&ticket.kind) && ticket.num > 0)
    })
}

pub struct WorldStart;
impl crate::packet::Packet for WorldStart {
    const REQUEST: u16 = 13018;
    const RESPONSE: u16 = 13019;
    type Request = shokaku_core::proto::Cs13018;
    type Response = shokaku_core::proto::Sc13019;
}

pub fn start_world(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: shokaku_core::proto::Cs13018,
) -> Option<shokaku_core::proto::Sc13019> {
    use shokaku_core::proto::{ChapterAutoBattle, Sc13001, Sc13019};

    let fail = || Sc13019 {
        result: 1,
        chapter_auto_battle_list: Vec::new(),
    };
    let snapshot = ctx.snapshot?;
    let campaign = Sc13001::decode(snapshot.payload(13001)?).ok()?;
    let world = ctx
        .player_state?
        .read(Some(commander.0), |doc| doc.world.clone())??;
    let configs = ctx.gamedata?;
    let now = ctx.clock.unix_seconds();
    let Some(map_limit) = configs
        .gameset("world_auto_battle_map_limit")
        .and_then(|entry| usize::try_from(entry.key_value).ok())
    else {
        return Some(fail());
    };
    if request.map_id_list.is_empty()
        || request.map_id_list.len() > map_limit
        || !campaign.chapter_auto_battle_list.is_empty()
        || world.map_id == 0
        || world.global_flags.first().copied().unwrap_or(0) == 0
    {
        return Some(fail());
    }
    let mut unique = std::collections::BTreeSet::new();
    let mut cost = 0u32;
    let mut seconds = Vec::new();
    for id in &request.map_id_list {
        if !unique.insert(*id) {
            return Some(fail());
        }
        let Some(row) = configs.world_config("world_auto_statistics", *id) else {
            return Some(fail());
        };
        let Some(oil) = row
            .get("oil_limit")
            .and_then(serde_json::Value::as_u64)
            .and_then(|v| u32::try_from(v).ok())
        else {
            return Some(fail());
        };
        let Some(duration) = row
            .get("time_correction")
            .and_then(serde_json::Value::as_u64)
            .and_then(|v| u32::try_from(v).ok())
        else {
            return Some(fail());
        };
        cost = cost.saturating_add(oil);
        seconds.push((oil, duration));
    }
    if cost > world.action_power {
        return Some(fail());
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let run = doc.chapter_auto_run.get_or_insert(AutoRun {
            battles: Vec::new(),
            tickets: Vec::new(),
        });
        if !run.battles.is_empty() {
            return Ok::<_, ()>(None);
        }
        let Some(progress) = doc.world.as_mut() else {
            return Ok(None);
        };
        if progress.map_id == 0 || progress.action_power < cost {
            return Ok(None);
        }
        progress.action_power -= cost;
        let mut finish = now;
        let mut list = Vec::new();
        for (id, (_, duration)) in request.map_id_list.iter().zip(seconds.iter()) {
            finish = finish.saturating_add(*duration);
            let battle = Battle {
                kind: WORLD,
                id: *id,
                finish,
                ticket_time: 0,
                seconds: *duration,
            };
            list.push(ChapterAutoBattle {
                r#type: WORLD,
                id: *id,
                time: finish,
                ticket_time: 0,
                seconds: *duration,
            });
            run.battles.push(battle);
        }
        Ok(Some(list))
    })?;
    match result.ok().flatten() {
        Some(chapter_auto_battle_list) => Some(Sc13019 {
            result: 0,
            chapter_auto_battle_list,
        }),
        None => Some(fail()),
    }
}

pub fn project(payload: &[u8], state: &AutoRun) -> Option<Vec<u8>> {
    let mut response = Sc13001::decode(payload).ok()?;
    response.chapter_auto_battle_list = state.battles.iter().map(to_proto_battle).collect();
    response.chapter_auto_ticket_list = state
        .tickets
        .iter()
        .map(|ticket| ChapterAutoTicket {
            r#type: ticket.kind,
            time: ticket.time,
            num: ticket.num,
        })
        .collect();
    Some(response.encode_to_vec())
}

fn to_proto_battle(battle: &Battle) -> ChapterAutoBattle {
    ChapterAutoBattle {
        r#type: battle.kind,
        id: battle.id,
        time: battle.finish,
        ticket_time: battle.ticket_time,
        seconds: battle.seconds,
    }
}

pub fn start(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs13012,
) -> Option<Sc13013> {
    let fail = || Sc13013 {
        result: 1,
        chapter_auto_battle_list: Vec::new(),
    };
    let snapshot = ctx.snapshot?;
    let campaign = Sc13001::decode(snapshot.payload(13001)?).ok()?;
    let record = campaign
        .chapter_auto_record_list
        .iter()
        .find(|row| row.r#type == request.r#type && row.id == request.id && row.seconds > 0);
    if request.r#type != CAMPAIGN
        || !campaign.chapter_auto_battle_list.is_empty()
        || record.is_none()
        || request.num == 0
        || request.num > MAX_SORTIES
        || request.ticket_num > request.num
    {
        return Some(fail());
    }
    let now = ctx.clock.unix_seconds();
    let seconds = record?.seconds;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        if doc
            .chapter_auto_run
            .as_ref()
            .is_some_and(|run| !run.battles.is_empty())
        {
            return Ok::<_, ()>(None);
        }
        let mut tickets: Vec<Ticket> = campaign
            .chapter_auto_ticket_list
            .iter()
            .filter(|ticket| ticket.num > 0)
            .map(|ticket| Ticket {
                kind: ticket.r#type,
                time: ticket.time,
                num: ticket.num,
            })
            .collect();
        let mut remaining = request.ticket_num;
        let mut expiries = Vec::new();
        tickets.sort_by_key(|ticket| ticket.time);
        for ticket in tickets
            .iter_mut()
            .filter(|ticket| ticket.kind == 1 && ticket.time >= now)
        {
            let used = remaining.min(ticket.num);
            ticket.num -= used;
            remaining -= used;
            expiries.extend(std::iter::repeat_n(ticket.time, used as usize));
        }
        if remaining > 0 {
            return Ok(None);
        }
        tickets.retain(|ticket| ticket.num > 0);
        let battles = (0..request.num)
            .map(|index| Battle {
                kind: CAMPAIGN,
                id: request.id,
                finish: now.saturating_add(seconds.saturating_mul(index.saturating_add(1))),
                ticket_time: expiries.get(index as usize).copied().unwrap_or(0),
                seconds,
            })
            .collect::<Vec<_>>();
        let list = battles.iter().map(to_proto_battle).collect();
        doc.chapter_auto_run = Some(AutoRun { battles, tickets });
        Ok(Some(list))
    })?;
    match result.unwrap_or(None) {
        Some(chapter_auto_battle_list) => Some(Sc13013 {
            result: 0,
            chapter_auto_battle_list,
        }),
        None => Some(fail()),
    }
}

pub fn end(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    _request: Cs13014,
) -> Option<Sc13015> {
    let fail = || Sc13015 {
        result: 1,
        drop_list: Vec::new(),
        chapter_auto_ticket_list: Vec::new(),
        oil: 0,
        seconds: 0,
        world_ap: 0,
        class_exp: 0,
    };
    let now = ctx.clock.unix_seconds();
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let Some(mut state) = doc.chapter_auto_run.take() else {
            return Ok::<_, ()>(None);
        };
        let mut completed = 0;
        let mut seconds = 0u32;
        let mut refunds = Vec::new();
        for battle in state.battles.drain(..) {
            if battle.finish <= now {
                completed += 1;
            } else {
                seconds = seconds.saturating_add(battle.seconds);
                if battle.ticket_time > 0 && battle.ticket_time >= now {
                    refunds.push(ChapterAutoTicket {
                        r#type: 1,
                        time: battle.ticket_time,
                        num: 1,
                    });
                    if let Some(ticket) = state
                        .tickets
                        .iter_mut()
                        .find(|ticket| ticket.kind == 1 && ticket.time == battle.ticket_time)
                    {
                        ticket.num = ticket.num.saturating_add(1);
                    } else {
                        state.tickets.push(Ticket {
                            kind: 1,
                            time: battle.ticket_time,
                            num: 1,
                        });
                    }
                }
            }
        }
        state.tickets.retain(|ticket| ticket.num > 0);
        state.battles.clear();
        doc.chapter_auto_run = Some(state);
        Ok(Some((completed, seconds, refunds)))
    })?;
    let Some((completed, seconds, refunds)) = result.unwrap_or(None) else {
        return Some(fail());
    };
    Some(Sc13015 {
        result: 0,
        drop_list: Vec::new(),
        chapter_auto_ticket_list: refunds,
        oil: OIL_COST_PER_TICKET.saturating_mul(completed),
        seconds,
        world_ap: 0,
        class_exp: CLASS_EXP_PER_SORTIE.saturating_mul(completed),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_run_projection_restores_battles_and_spent_permits() {
        let state = AutoRun {
            battles: vec![Battle {
                kind: CAMPAIGN,
                id: 12,
                finish: 500,
                ticket_time: 900,
                seconds: 60,
            }],
            tickets: vec![Ticket {
                kind: 1,
                time: 900,
                num: 2,
            }],
        };
        let initial = Sc13001 {
            time_acc: 120,
            ..Default::default()
        };
        let projected = Sc13001::decode(
            project(&initial.encode_to_vec(), &state)
                .unwrap()
                .as_slice(),
        )
        .unwrap();
        assert_eq!(projected.chapter_auto_battle_list.len(), 1);
        assert_eq!(projected.chapter_auto_battle_list[0].time, 500);
        assert_eq!(projected.chapter_auto_ticket_list[0].num, 2);
        assert_eq!(projected.time_acc, 120);
    }

    #[test]
    fn saved_auto_run_rejects_invalid_rows() {
        assert!(!valid(Some(&AutoRun {
            battles: vec![Battle {
                kind: 0,
                id: 12,
                finish: 500,
                ticket_time: 0,
                seconds: 60,
            }],
            tickets: Vec::new(),
        })));
        assert!(valid(Some(&AutoRun {
            battles: Vec::new(),
            tickets: Vec::new(),
        })));
    }
}
