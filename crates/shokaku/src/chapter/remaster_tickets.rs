use prost::Message;
use serde::{Deserialize, Serialize};
use shokaku_core::proto::{Cs13503, ReactchapterInfo, Sc13001, Sc13504};

const DAILY_TICKETS: u32 = 20;
const MAX_TICKETS: u32 = 300;

pub struct Claim;
impl crate::packet::Packet for Claim {
    const REQUEST: u16 = 13503;
    const RESPONSE: u16 = 13504;
    type Request = Cs13503;
    type Response = Sc13504;
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tickets {
    #[serde(deserialize_with = "deserialize_count")]
    count: u32,
    #[serde(default = "default_daily_tickets")]
    daily_tickets: u32,
    claimed_day: u64,
}

fn deserialize_count<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    let count = u32::deserialize(deserializer)?;
    if count > 1_000_000 {
        return Err(serde::de::Error::custom("invalid remaster ticket count"));
    }
    Ok(count)
}

fn default_daily_tickets() -> u32 {
    DAILY_TICKETS
}

fn rules(data: Option<&crate::player::gamedata::GameData>) -> (u32, u32) {
    let value = |name, fallback| {
        data.and_then(|data| data.gameset(name))
            .and_then(|entry| u32::try_from(entry.key_value).ok())
            .unwrap_or(fallback)
    };
    (
        value("reactivity_ticket_daily", DAILY_TICKETS),
        value("reactivity_ticket_max", MAX_TICKETS),
    )
}

fn claim(state: &mut Tickets, day: u64, daily: u32, max: u32) -> bool {
    if state.claimed_day == day {
        return false;
    }
    state.count = state.count.saturating_add(daily).min(max);
    state.claimed_day = day;
    state.daily_tickets = daily;
    true
}

pub fn project(payload: &[u8], state: &Tickets, now: u32, region: &str) -> Option<Vec<u8>> {
    let mut message = Sc13001::decode(payload).ok()?;
    let info = message.react_chapter.get_or_insert(ReactchapterInfo {
        count: 0,
        active_timestamp: 0,
        active_id: 0,
        daily_count: 0,
    });
    info.count = state.count;
    info.daily_count = if state.claimed_day == crate::meowfficer::economy::day(now, region) {
        state.daily_tickets
    } else {
        0
    };
    Some(message.encode_to_vec())
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs13503,
) -> Option<Sc13504> {
    let snapshot = Sc13001::decode(ctx.snapshot?.payload(13001)?).ok()?;
    let initial = snapshot.react_chapter.unwrap_or(ReactchapterInfo {
        count: 0,
        active_timestamp: 0,
        active_id: 0,
        daily_count: 0,
    });
    let now = ctx.clock.unix_seconds();
    let (daily, max) = rules(ctx.gamedata);
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let day = crate::meowfficer::economy::day(now, &doc.region);
        let state = doc.remaster_tickets.get_or_insert(Tickets {
            count: initial.count.min(max),
            daily_tickets: daily,
            claimed_day: u64::MAX,
        });
        if request.r#type != 0 || !claim(state, day, daily, max) {
            return Err(());
        }
        Ok(())
    })?;
    Some(Sc13504 {
        result: u32::from(result.is_err()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configured_limits_are_used_for_claim_and_projection() {
        let mut state = Tickets {
            count: 48,
            claimed_day: 1,
            daily_tickets: 20,
        };
        assert!(claim(&mut state, 2, 7, 50));
        assert_eq!(state.count, 50);
        let projected =
            project(&Sc13001::default().encode_to_vec(), &state, 2 * 86400, "").unwrap();
        let info = Sc13001::decode(projected.as_slice())
            .unwrap()
            .react_chapter
            .unwrap();
        assert_eq!((info.count, info.daily_count), (50, 7));
    }

    #[test]
    fn daily_claim_persists_and_projects() {
        let mut state = Tickets {
            count: 290,
            daily_tickets: 20,
            claimed_day: 8,
        };
        assert!(claim(&mut state, 9, 20, 300));
        assert_eq!(state.count, 300);
        assert!(!claim(&mut state, 9, 20, 300));
        let state: Tickets = serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
        let message = Sc13001::decode(
            project(&Sc13001::default().encode_to_vec(), &state, 9 * 86400, "")
                .unwrap()
                .as_slice(),
        )
        .unwrap();
        assert_eq!(message.react_chapter.unwrap().count, 300);
        assert!(claim(&mut state.clone(), 10, 20, 300));
    }
}
