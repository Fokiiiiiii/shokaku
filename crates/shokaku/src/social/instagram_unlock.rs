use crate::{packet::Packet, proto};
use prost::Message;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const INVALID: u32 = 1;
const MAX_TOPICS: usize = 10000;

pub struct Unlock;
impl Packet for Unlock {
    const REQUEST: u16 = 11722;
    const RESPONSE: u16 = 11723;
    type Request = proto::Cs11722;
    type Response = proto::Sc11723;
}

fn number(row: &Value, key: &str) -> Option<u32> {
    let v = row.get(key)?;
    v.as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .or_else(|| v.as_str()?.parse().ok())
}

fn eligible(
    ctx: &crate::network::router::Ctx<'_>,
    row: &Value,
    now: u32,
    groups: &BTreeMap<u32, (u32, bool)>,
) -> bool {
    let Some(kind) = number(row, "trigger_type") else {
        return false;
    };
    let group = number(row, "group_ii")
        .filter(|n| *n != 0)
        .or_else(|| number(row, "ship_group"))
        .unwrap_or(0);
    let param = row.get("trigger_param");
    let param_number = || {
        param.and_then(|v| {
            v.as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .or_else(|| v.as_str()?.parse().ok())
        })
    };
    match kind {
        1 => groups.contains_key(&group),
        2 => groups.get(&group).is_some_and(|(intimacy, _)| {
            param_number().is_some_and(|n| *intimacy >= n.saturating_mul(100))
        }),
        3 => {
            let Some(times) = param
                .cloned()
                .and_then(|v| crate::player::gamedata::value_entries_from(v).ok())
            else {
                return false;
            };
            let parsed: Vec<_> = times
                .into_iter()
                .filter_map(|v| {
                    crate::island::config::timestamp(v, crate::social::instagram_data::anchor(ctx))
                })
                .collect();
            matches!(parsed.as_slice(), [start] if *start <= now)
                || matches!(parsed.as_slice(), [start, end] if *start <= now && now <= *end)
        }
        4 => ctx
            .snapshot
            .and_then(|s| proto::Sc11003::decode(s.payload(11003)?).ok())
            .is_some_and(|v| param_number().is_some_and(|id| v.story_list.contains(&id))),
        5 => ctx
            .snapshot
            .and_then(|s| proto::Sc13001::decode(s.payload(13001)?).ok())
            .is_some_and(|v| {
                v.chapter_list
                    .iter()
                    .any(|chapter| Some(chapter.id) == param_number() && chapter.progress >= 100)
            }),
        6 => ctx
            .snapshot
            .and_then(|s| proto::Sc20001::decode(s.payload(20001)?).ok())
            .is_some_and(|v| {
                v.info
                    .iter()
                    .any(|task| Some(task.id) == param_number() && task.submit_time != 0)
            }),
        7 => groups.get(&group).is_some_and(|(_, married)| *married),
        _ => false,
    }
}

pub fn unlock(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs11722,
) -> Option<proto::Sc11723> {
    if request.chat_group_id_list.len() > MAX_TOPICS {
        return None;
    }
    let data = ctx.gamedata?;
    let config = &data.instagram;
    let now = ctx.clock.unix_seconds();
    let snapshot = ctx.snapshot?;
    let mut groups = BTreeMap::new();
    if let Some(collection) = snapshot
        .payload(17001)
        .and_then(|v| proto::Sc17001::decode(v).ok())
    {
        for ship in collection.ship_info_list {
            groups.insert(ship.id, (ship.intimacy_max, ship.marry_flag == 1));
        }
    }
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let roster = crate::login::roster::Roster::new(snapshot, ctx.grant, doc).with_ship_index();
        for ship in roster
            .owned_ids()
            .iter()
            .filter_map(|id| roster.ship_bytes(*id))
            .filter_map(|bytes| proto::Shipinfo::decode(bytes.as_slice()).ok())
        {
            if let Some(template) = data.ship_template(ship.template_id) {
                let entry = groups.entry(template.group_type).or_insert((0, false));
                entry.0 = entry.0.max(ship.intimacy);
                entry.1 |= ship.propose == 1;
            }
        }
        let state = doc.instagram_chat.get_or_insert_with(Default::default);
        let mut seen = BTreeSet::new();
        let mut results = Vec::with_capacity(request.chat_group_id_list.len());
        for &id in &request.chat_group_id_list {
            let row = config.chat(id);
            let group_id = row.and_then(|r| number(r, "ship_group")).unwrap_or(0);
            let valid = seen.insert(id)
                && group_id != 0
                && row.is_some_and(|r| eligible(ctx, r, now, &groups))
                && !state
                    .groups
                    .values()
                    .any(|group| group.topics.contains_key(&id))
                && (state.groups.contains_key(&group_id) || state.groups.len() < MAX_TOPICS);
            if !valid {
                results.push(INVALID);
                continue;
            }
            let group = state.groups.entry(group_id).or_insert_with(|| {
                crate::social::instagram_data::ChatGroup {
                    current_topic: id,
                    ..Default::default()
                }
            });
            if group.topics.len() >= MAX_TOPICS {
                results.push(INVALID);
                continue;
            }
            group.topics.insert(
                id,
                crate::social::instagram_data::ChatTopic {
                    operation_time: now,
                    read: false,
                    replies: vec![],
                },
            );
            results.push(0);
        }
        Ok::<_, ()>(results)
    })?;
    Some(proto::Sc11723 {
        result_list: result.ok()?,
        op_time: now,
    })
}
