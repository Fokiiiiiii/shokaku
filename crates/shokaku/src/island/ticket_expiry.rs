use std::collections::BTreeSet;

use crate::packet::{Packet, Required};
use crate::proto::{Cs21425, PbSpeedupKey, PbSpeedupTicket, Sc21201, Sc21426};
use prost::Message;

const MAX_KEYS: usize = 1024;

pub struct RemoveExpiredTickets;

impl Packet for RemoveExpiredTickets {
    const REQUEST: u16 = 21425;
    const RESPONSE: u16 = 21426;
    type Request = Cs21425;
    type Response = Sc21426;

    fn valid_payload(payload: &[u8]) -> bool {
        crate::wire::WireMessage::parse(payload).is_some_and(|wire| {
            wire.repeated(1).all(|value| {
                value
                    .as_bytes()
                    .is_some_and(|bytes| crate::wire::has_fields(bytes, PbSpeedupKey::REQUIRED))
            })
        })
    }
}

fn remove(tickets: &mut Vec<PbSpeedupTicket>, keys: &[PbSpeedupKey], now: u32) -> bool {
    let mut selected = BTreeSet::new();
    if keys.is_empty()
        || keys.len() > MAX_KEYS
        || keys.iter().any(|key| {
            key.speed_id == 0
                || key.end_time == 0
                || key.end_time >= now
                || !selected.insert((key.speed_id, key.end_time))
                || !tickets
                    .iter()
                    .any(|ticket| ticket.key == *key && ticket.num > 0)
        })
    {
        return false;
    }
    tickets.retain(|ticket| !selected.contains(&(ticket.key.speed_id, ticket.key.end_time)));
    true
}

pub fn route(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: Cs21425,
) -> Option<Sc21426> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let saved = doc.island.as_mut().ok_or(())?;
        let mut snapshot = Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?;
        let private = snapshot.island.private_data.as_mut().ok_or(())?;
        if !remove(
            &mut private.speed_tickets,
            &request.ticket_keys,
            ctx.clock.unix_seconds(),
        ) {
            return Err(());
        }
        saved.snapshot = snapshot.encode_to_vec();
        if !saved.valid(commander.0) {
            return Err(());
        }
        Ok::<_, ()>(())
    })?;
    Some(Sc21426 {
        result: if result.is_ok() { 0 } else { 1 },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expiration_is_strict_and_rejection_is_atomic() {
        let key = |id, end_time| PbSpeedupKey {
            speed_id: id,
            end_time,
        };
        let mut tickets = vec![
            PbSpeedupTicket {
                key: key(1, 99),
                num: 2,
            },
            PbSpeedupTicket {
                key: key(2, 100),
                num: 1,
            },
            PbSpeedupTicket {
                key: key(3, 0),
                num: 1,
            },
        ];
        let original = tickets.clone();
        for keys in [
            vec![key(1, 99), key(2, 100)],
            vec![key(1, 99), key(1, 99)],
            vec![key(3, 0)],
            vec![key(9, 1)],
        ] {
            assert!(!remove(&mut tickets, &keys, 100));
            assert_eq!(tickets, original);
        }
        assert!(remove(&mut tickets, &[key(1, 99)], 100));
        assert_eq!(tickets, original[1..]);
    }
}
