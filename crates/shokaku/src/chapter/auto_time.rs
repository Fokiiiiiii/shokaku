use prost::Message;
use serde::{Deserialize, Serialize};
use shokaku_core::proto::{Cs13016, Sc13001, Sc13017};

const SECONDS_PER_TICKET: u32 = 3600;
const TYPE_3_VISIBLE: bool = false;
const MAX_TICKET_GROUPS: usize = 1024;

pub struct AddTime;
impl crate::packet::Packet for AddTime {
    const REQUEST: u16 = 13016;
    const RESPONSE: u16 = 13017;
    type Request = Cs13016;
    type Response = Sc13017;
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ticket {
    pub(crate) kind: u32,
    pub(crate) expires: u32,
    pub(crate) count: u32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AutoTime {
    pub(crate) day: u64,
    pub(crate) extra: u32,
    #[serde(deserialize_with = "deserialize_tickets")]
    pub(crate) tickets: Vec<Ticket>,
}

fn deserialize_tickets<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<Ticket>, D::Error> {
    let tickets = Vec::<Ticket>::deserialize(deserializer)?;
    if tickets.len() > MAX_TICKET_GROUPS
        || tickets
            .iter()
            .any(|t| !(1..=3).contains(&t.kind) || t.count == 0)
    {
        return Err(serde::de::Error::custom("invalid auto battle tickets"));
    }
    Ok(tickets)
}

pub(crate) fn initial(snapshot: &Sc13001, day: u64) -> Option<AutoTime> {
    if snapshot.chapter_auto_ticket_list.len() > MAX_TICKET_GROUPS {
        return None;
    }
    Some(AutoTime {
        day,
        extra: snapshot.extra_time_max,
        tickets: snapshot
            .chapter_auto_ticket_list
            .iter()
            .filter(|t| t.num > 0)
            .map(|t| Ticket {
                kind: t.r#type,
                expires: t.time,
                count: t.num,
            })
            .collect(),
    })
}

fn add_time(state: &mut AutoTime, request: &Cs13016, now: u32, day: u64) -> bool {
    if (request.ticket_num_1 == 0 && request.ticket_num_3 == 0)
        || (!TYPE_3_VISIBLE && request.ticket_num_3 != 0)
    {
        return false;
    }
    let Some(extra) = request
        .ticket_num_1
        .checked_add(request.ticket_num_3)
        .and_then(|n| n.checked_mul(SECONDS_PER_TICKET))
    else {
        return false;
    };
    let current = if state.day == day { state.extra } else { 0 };
    let Some(total) = current.checked_add(extra) else {
        return false;
    };
    for (kind, count) in [(1, request.ticket_num_1), (3, request.ticket_num_3)] {
        let available: u64 = state
            .tickets
            .iter()
            .filter(|t| t.kind == kind && t.expires >= now)
            .map(|t| u64::from(t.count))
            .sum();
        if available < u64::from(count) {
            return false;
        }
    }
    state.tickets.sort_by_key(|t| t.expires);
    for (kind, mut count) in [(1, request.ticket_num_1), (3, request.ticket_num_3)] {
        for ticket in state
            .tickets
            .iter_mut()
            .filter(|t| t.kind == kind && t.expires >= now)
        {
            let used = count.min(ticket.count);
            ticket.count -= used;
            count -= used;
        }
    }
    state.tickets.retain(|t| t.count > 0);
    state.day = day;
    state.extra = total;
    true
}

pub fn project(payload: &[u8], state: &AutoTime, now: u32, region: &str) -> Option<Vec<u8>> {
    let mut message = Sc13001::decode(payload).ok()?;
    apply(&mut message, state, now, region)?;
    Some(message.encode_to_vec())
}

pub(crate) fn apply(message: &mut Sc13001, state: &AutoTime, now: u32, region: &str) -> Option<()> {
    message.chapter_auto_ticket_list = state
        .tickets
        .iter()
        .map(|t| shokaku_core::proto::ChapterAutoTicket {
            r#type: t.kind,
            time: t.expires,
            num: t.count,
        })
        .collect();
    message.extra_time_max = if state.day == crate::meowfficer::economy::day(now, region) {
        state.extra
    } else {
        0
    };
    Some(())
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs13016,
) -> Option<Sc13017> {
    let snapshot = Sc13001::decode(ctx.snapshot?.frame(13001)?.payload.as_slice()).ok()?;
    let now = ctx.clock.unix_seconds();
    let result = ctx
        .player_state?
        .write(Some(commander.0), |doc| {
            let day = crate::meowfficer::economy::day(now, &doc.region);
            let Some(mut state) = doc
                .chapter_auto_time
                .clone()
                .or_else(|| initial(&snapshot, day))
            else {
                return Ok::<_, ()>(1);
            };
            if !add_time(&mut state, &request, now, day) {
                return Ok(1);
            }
            doc.chapter_auto_time = Some(state);
            Ok(0)
        })?
        .unwrap_or(1);
    Some(Sc13017 { result })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_time_consumes_earliest_valid_tickets_and_resets_daily_extra() {
        let mut state = AutoTime {
            day: 1,
            extra: 77,
            tickets: vec![
                Ticket {
                    kind: 1,
                    expires: 300,
                    count: 2,
                },
                Ticket {
                    kind: 1,
                    expires: 200,
                    count: 1,
                },
                Ticket {
                    kind: 1,
                    expires: 99,
                    count: 8,
                },
            ],
        };
        assert!(add_time(
            &mut state,
            &Cs13016 {
                ticket_num_1: 2,
                ticket_num_3: 0
            },
            100,
            2
        ));
        assert_eq!(state.extra, 7200);
        assert_eq!(
            state
                .tickets
                .iter()
                .find(|t| t.expires == 300)
                .unwrap()
                .count,
            1
        );
        assert!(state.tickets.iter().all(|t| t.expires != 200));
        assert!(!add_time(
            &mut state,
            &Cs13016 {
                ticket_num_1: 2,
                ticket_num_3: 0
            },
            100,
            2
        ));
        assert_eq!(state.extra, 7200);
    }
    #[test]
    fn auto_time_projection_persists_consumption_and_resets_at_next_day() {
        let mut snapshot = Sc13001::default();
        snapshot
            .chapter_auto_ticket_list
            .push(shokaku_core::proto::ChapterAutoTicket {
                r#type: 1,
                time: u32::MAX,
                num: 3,
            });
        let now = 1_000_000;
        let day = crate::meowfficer::economy::day(now, "JP");
        let mut state = initial(&snapshot, day).unwrap();
        assert!(add_time(
            &mut state,
            &Cs13016 {
                ticket_num_1: 2,
                ticket_num_3: 0
            },
            now,
            day
        ));
        let payload = project(&snapshot.encode_to_vec(), &state, now, "JP").unwrap();
        let projected = Sc13001::decode(payload.as_slice()).unwrap();
        assert_eq!(projected.chapter_auto_ticket_list[0].num, 1);
        assert_eq!(projected.extra_time_max, 7200);
        let next = project(&payload, &state, now + 86400, "JP").unwrap();
        assert_eq!(Sc13001::decode(next.as_slice()).unwrap().extra_time_max, 0);
        let encoded = serde_json::to_vec(&state).unwrap();
        assert!(serde_json::from_slice::<AutoTime>(&encoded).is_ok());
        assert!(
            serde_json::from_str::<AutoTime>(
                r#"{"day":1,"extra":0,"tickets":[{"kind":9,"expires":0,"count":1}]}"#
            )
            .is_err()
        );
    }
}
