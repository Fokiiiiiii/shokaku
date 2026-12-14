use prost::Message;
use serde::{Deserialize, Serialize};
use shokaku_core::proto::{ChapterAutoBattle, ChapterAutoTicket, Sc13001};

const CAMPAIGN: u32 = 1;
const MAX_SORTIES: u32 = 30;
const WORLD: u32 = 2;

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

pub fn project(payload: &[u8], state: &AutoRun) -> Option<Vec<u8>> {
    let mut response = Sc13001::decode(payload).ok()?;
    apply(&mut response, state)?;
    Some(response.encode_to_vec())
}

pub(crate) fn apply(response: &mut Sc13001, state: &AutoRun) -> Option<()> {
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
    Some(())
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
