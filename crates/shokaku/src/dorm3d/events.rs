use crate::{
    network::router::{Commander, Ctx, Reply},
    packet::Packet,
    player::document::Dorm3dState,
    proto::*,
};
use prost::Message;
use std::collections::{BTreeMap, BTreeSet};

const MAX_GROUPS: usize = 512;
const MAX_EVENTS: usize = 32;
const MAX_PROGRESS: u32 = 1_000_000;

pub struct Events;
impl Packet for Events {
    const REQUEST: u16 = 28023;
    const RESPONSE: u16 = 28024;
    type Request = Cs28023;
    type Response = Sc28024;
    fn valid_payload(payload: &[u8]) -> bool {
        use crate::packet::Required;
        crate::wire::WireMessage::parse(payload).is_some_and(|wire| {
            wire.repeated(1).all(|v| {
                v.as_bytes()
                    .is_some_and(|b| crate::wire::has_fields(b, ApaEventInfo::REQUIRED))
            })
        })
    }
}

pub fn valid_state(state: &BTreeMap<u32, BTreeMap<u32, u32>>) -> bool {
    state.len() <= MAX_GROUPS
        && state.iter().all(|(group, events)| {
            *group != 0
                && events.len() <= MAX_EVENTS
                && events
                    .iter()
                    .all(|(kind, value)| valid_kind(*kind) && *value <= MAX_PROGRESS)
        })
}

fn valid_kind(kind: u32) -> bool {
    (110..=119).contains(&kind) || matches!(kind, 155 | 156 | 158..=161)
}

fn number(row: &serde_json::Value, name: &str) -> Option<u32> {
    u32::try_from(row.get(name)?.as_u64()?).ok()
}

fn add_content(ins: &mut ApartmentIns, kind: u32, id: u32, now: u32) -> bool {
    match kind {
        1 if !ins.comm_list.iter().any(|v| v.id == id) => ins.comm_list.push(CommInfo {
            id,
            time: now,
            ..Default::default()
        }),
        2 if !ins.phone_list.iter().any(|v| v.id == id) => ins.phone_list.push(PhoneInfo {
            id,
            time: now,
            ..Default::default()
        }),
        3 if !ins.friend_list.iter().any(|v| v.id == id) => {
            ins.friend_list.push(FriendCircleInfo {
                id,
                time: now,
                ..Default::default()
            })
        }
        _ => return false,
    }
    true
}

pub(crate) fn with_unlocks<T>(reply: T, list: Vec<ActInfo>) -> Reply<T> {
    let reply = Reply::from(reply);
    if list.is_empty() {
        reply
    } else {
        reply.with_push(28025, &Sc28025 { list })
    }
}

pub(crate) fn unlock(
    ctx: &Ctx<'_>,
    state: &mut Dorm3dState,
    group: u32,
    event: Option<(u32, u32)>,
) -> Vec<ActInfo> {
    let Some(data) = ctx.gamedata else {
        return vec![];
    };
    let Some(rows) = data.dorm3d_rows("ins_unlock") else {
        return vec![];
    };
    let Some(ship) = super::room_and_favor_progress::owned_ship(ctx, state, group) else {
        return vec![];
    };
    let now = ctx.clock.unix_seconds();
    let room = data
        .dorm3d("dorm_template", group)
        .and_then(|row| number(row, "bind_room"));
    let mut ins = super::settings::ins(ctx, state, group).unwrap_or(ApartmentIns {
        ship_group: group,
        ..Default::default()
    });
    let mut unlocked = Vec::new();
    for row in rows.values() {
        let (Some(kind), Some(id), Some(trigger), Some(threshold)) = (
            number(row, "type"),
            number(row, "content"),
            number(row, "trigger_type"),
            number(row, "trigger_num"),
        ) else {
            continue;
        };
        let table = match kind {
            1 => "ins_chat_group",
            2 => "ins_telephone_group",
            3 => "ins_template",
            _ => continue,
        };
        if data
            .dorm3d(table, id)
            .and_then(|row| number(row, "ship_group"))
            != Some(group)
        {
            continue;
        }
        let progress = match trigger {
            101 => ship.favor_lv,
            151 | 152 => state
                .visit_days
                .get(&group)
                .copied()
                .unwrap_or(u32::from(ship.visit_time != 0)),
            153 => room
                .and_then(|id| super::room_and_favor_progress::owned_room(ctx, state, id))
                .map_or(0, |room| room.collections.len() as u32),
            157 => state.gifts_given.get(&group).copied().unwrap_or_default(),
            _ => event
                .filter(|(kind, _)| *kind == trigger)
                .map_or(0, |(_, count)| count),
        };
        if progress >= threshold && add_content(&mut ins, kind, id, now) {
            unlocked.push(ActInfo {
                ship_id: group,
                r#type: kind,
                act_id: id,
                time: now,
            });
        }
    }
    if !unlocked.is_empty() {
        state.ins.insert(group, ins.encode_to_vec());
    }
    unlocked
}

pub fn route(ctx: &Ctx<'_>, commander: Commander, req: Cs28023) -> Option<Reply<Sc28024>> {
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        ctx.gamedata
            .and_then(|data| data.dorm3d_rows("ins_unlock"))
            .ok_or(())?;
        let mut state = doc.dorm3d.clone().unwrap_or_default();
        let mut progress = doc.dorm3d_events.clone();
        let mut seen = BTreeSet::new();
        let mut unlocked = Vec::new();
        if req.event_list.len() > MAX_EVENTS {
            return Err(());
        }
        for event in &req.event_list {
            if !valid_kind(event.event_type)
                || event.value == 0
                || event.value
                    > if event.event_type == 159 {
                        MAX_PROGRESS
                    } else {
                        1
                    }
                || !seen.insert((event.ship_id, event.event_type))
                || crate::dorm3d::room_and_favor_progress::owned_ship(ctx, &state, event.ship_id)
                    .is_none()
            {
                return Err(());
            }
            let counts = progress.entry(event.ship_id).or_default();
            let count = counts.entry(event.event_type).or_default();
            *count = if event.event_type == 159 {
                (*count).max(event.value)
            } else {
                count.saturating_add(event.value).min(MAX_PROGRESS)
            };
            unlocked.extend(unlock(
                ctx,
                &mut state,
                event.ship_id,
                Some((event.event_type, *count)),
            ));
        }
        if !valid_state(&progress) || !crate::dorm3d::overview::valid_state(&state) {
            return Err(());
        }
        doc.dorm3d = Some(state);
        doc.dorm3d_events = progress;
        Ok::<_, ()>(unlocked)
    })?;
    match result {
        Ok(list) => Some(with_unlocks(Sc28024 { result: 0 }, list)),
        Err(_) => Some(Reply::from(Sc28024 { result: 1 })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn event_unlock_is_idempotent_and_progress_bounded() {
        let mut ins = ApartmentIns {
            ship_group: 20220,
            ..Default::default()
        };
        assert!(add_content(&mut ins, 1, 20220101, 42));
        assert!(!add_content(&mut ins, 1, 20220101, 50));
        assert_eq!(ins.comm_list[0].time, 42);
        assert!(valid_state(&BTreeMap::from([(
            20220,
            BTreeMap::from([(156, 2)])
        )])));
        assert!(!valid_state(&BTreeMap::from([(
            20220,
            BTreeMap::from([(157, 1)])
        )])));
    }
}
