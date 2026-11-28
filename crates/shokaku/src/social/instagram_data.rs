use crate::{packet::Packet, proto};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChatState {
    pub groups: BTreeMap<u32, ChatGroup>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChatGroup {
    pub skin_id: u32,
    pub favorite: bool,
    pub current_topic: u32,
    pub topics: BTreeMap<u32, ChatTopic>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChatTopic {
    pub operation_time: u32,
    pub read: bool,
    pub replies: Vec<(u32, u32)>,
}

impl ChatState {
    pub fn valid(&self) -> bool {
        let mut ids = BTreeSet::new();
        self.groups.len() <= 10000
            && self.groups.iter().all(|(&id, group)| {
                id != 0
                    && !group.topics.is_empty()
                    && group.topics.len() <= 10000
                    && group.topics.contains_key(&group.current_topic)
                    && group.topics.iter().all(|(&topic_id, topic)| {
                        topic_id != 0
                            && ids.insert(topic_id)
                            && topic.replies.len() <= 10000
                            && topic
                                .replies
                                .iter()
                                .all(|&(key, value)| key != 0 && value != 0)
                    })
            })
    }

    fn response(&self) -> proto::Sc11711 {
        proto::Sc11711 {
            groups: self
                .groups
                .iter()
                .map(|(&id, group)| proto::JuusGroup {
                    id,
                    skin_id: group.skin_id,
                    favorite: u32::from(group.favorite),
                    cur_chat_group: group.current_topic,
                    chat_group_list: group
                        .topics
                        .iter()
                        .map(|(&id, topic)| proto::JuusChatGroup {
                            id,
                            op_time: topic.operation_time,
                            read_flag: u32::from(topic.read),
                            reply_list: topic
                                .replies
                                .iter()
                                .map(|&(key, value)| proto::Keyvalue { key, value })
                                .collect(),
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}

pub struct ReadTip;
impl Packet for ReadTip {
    const REQUEST: u16 = 11720;
    const RESPONSE: u16 = 11721;
    type Request = proto::Cs11720;
    type Response = proto::Sc11721;
}

pub struct ChatReply;
impl Packet for ChatReply {
    const REQUEST: u16 = 11_712;
    const RESPONSE: u16 = 11_713;
    type Request = proto::Cs11712;
    type Response = proto::Sc11713;
}

pub fn chat_reply(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs11712,
) -> Option<proto::Sc11713> {
    let now = ctx.clock.unix_seconds();
    let configured_drops = match ctx.gamedata {
        Some(data) => match data
            .instagram
            .chat_reply_drops(request.chat_group_id, request.chat_id)
        {
            Some(drops) => drops
                .into_iter()
                .map(|[kind, id, count]| crate::inventory::ledger::Drop {
                    kind: crate::inventory::ledger::DropKind::from_lua(kind),
                    id,
                    count: u64::from(count),
                })
                .collect::<Vec<_>>(),
            None => {
                return Some(proto::Sc11713 {
                    result: 1,
                    op_time: now,
                    drop_list: Vec::new(),
                });
            }
        },
        None => Vec::new(),
    };
    let Some(state) = ctx.player_state else {
        return Some(proto::Sc11713 {
            result: 1,
            op_time: now,
            drop_list: Vec::new(),
        });
    };
    let result = state.write(Some(commander.0), |doc| {
        let Some(chat) = doc.instagram_chat.as_mut() else {
            return Err(());
        };
        let Some(topic) = chat
            .groups
            .values_mut()
            .find_map(|group| group.topics.get_mut(&request.chat_group_id))
        else {
            return Err(());
        };
        if request.chat_id == 0
            || request.value == 0
            || topic.replies.iter().any(|(id, _)| *id == request.chat_id)
        {
            return Err(());
        }
        if !configured_drops.is_empty() {
            let ledger = doc.inventory.get_or_insert_with(Default::default);
            let next = crate::inventory::ledger::Inventory::default()
                .grant(ledger, &configured_drops)
                .map_err(|_| ())?;
            *ledger = next;
        }
        topic.replies.push((request.chat_id, request.value));
        topic.operation_time = now;
        topic.read = false;
        Ok(())
    })?;
    let success = result.is_ok();
    let drop_list = if success {
        configured_drops
            .iter()
            .map(|drop| proto::Dropinfo {
                r#type: match drop.kind {
                    crate::inventory::ledger::DropKind::Resource => 1,
                    crate::inventory::ledger::DropKind::Item => 2,
                    crate::inventory::ledger::DropKind::Unsupported(_) => 0,
                },
                id: drop.id,
                number: u32::try_from(drop.count).unwrap_or(u32::MAX),
            })
            .collect()
    } else {
        Vec::new()
    };
    Some(proto::Sc11713 {
        result: u32::from(!success),
        op_time: now,
        drop_list,
    })
}

pub fn read_tip(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs11720,
) -> Option<proto::Sc11721> {
    if request.chat_group_id_list.len() > 10000 {
        return Some(proto::Sc11721 { result: 1 });
    }
    let ids: BTreeSet<u32> = request.chat_group_id_list.iter().copied().collect();
    if ids.contains(&0) {
        return Some(proto::Sc11721 { result: 1 });
    }
    let Some(state) = ctx.player_state else {
        return Some(proto::Sc11721 { result: 1 });
    };
    let result = state.write(Some(commander.0), |doc| {
        let Some(chat) = doc.instagram_chat.as_mut() else {
            return if ids.is_empty() { Ok(()) } else { Err(()) };
        };
        if !ids
            .iter()
            .all(|id| chat.groups.values().any(|g| g.topics.contains_key(id)))
        {
            return Err(());
        }
        for group in chat.groups.values_mut() {
            for (&id, topic) in &mut group.topics {
                if ids.is_empty() || ids.contains(&id) {
                    topic.read = true;
                }
            }
        }
        Ok(())
    });
    Some(proto::Sc11721 {
        result: u32::from(!matches!(result, Some(Ok(())))),
    })
}

pub struct MessageRange;

impl Packet for MessageRange {
    const REQUEST: u16 = 11_705;
    const RESPONSE: u16 = 11_706;
    type Request = proto::Cs11705;
    type Response = proto::Sc11706;
}

pub struct ChatData;

impl Packet for ChatData {
    const REQUEST: u16 = 11_710;
    const RESPONSE: u16 = 11_711;
    type Request = proto::Cs11710;
    type Response = proto::Sc11711;
}

pub fn message_range(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs11705,
) -> Option<proto::Sc11706> {
    if request.id_list.len() > 30 {
        return None;
    }
    let Some(data) = ctx.gamedata else {
        return Some(proto::Sc11706::default());
    };
    let anchor = anchor(ctx);
    let mut response = data
        .instagram
        .range(&request.id_list, ctx.clock.unix_seconds(), anchor);
    if let Some(state) = ctx.player_state {
        state.read(Some(commander.0), |doc| {
            if let Some(posts) = &doc.instagram_posts {
                for message in &mut response.ins_message_list {
                    posts.apply(message, &data.instagram, anchor);
                }
            }
        })?;
    }
    Some(response)
}

pub(crate) fn anchor(ctx: &crate::network::router::Ctx<'_>) -> u32 {
    ctx.snapshot
        .and_then(|snapshot| snapshot.frame(11000))
        .and_then(|frame| {
            use prost::Message;
            proto::Sc11000::decode(frame.payload.as_slice()).ok()
        })
        .map_or(1_606_057_200, |time| time.monday_0oclock_timestamp)
}

pub fn chat_data(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs11710,
) -> Option<proto::Sc11711> {
    if request.r#type != 0 {
        return None;
    }
    match ctx.player_state {
        Some(state) => state.read(Some(commander.0), |doc| {
            doc.instagram_chat
                .as_ref()
                .map(ChatState::response)
                .unwrap_or_default()
        }),
        None => Some(proto::Sc11711::default()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_tip_returns_failure_when_state_is_unavailable_or_request_is_oversized() {
        let clock = crate::network::router::FixedClock(0);
        let ctx = crate::network::router::Ctx {
            player_state: None,
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        for ids in [vec![], vec![1; 10001]] {
            assert_eq!(
                read_tip(
                    &ctx,
                    crate::network::router::Commander(1),
                    proto::Cs11720 {
                        chat_group_id_list: ids
                    },
                )
                .unwrap()
                .result,
                1
            );
        }
    }

    #[test]
    fn screen_data_requests_return_empty_results_and_validate_lua_limits() {
        let clock = crate::network::router::FixedClock(0);
        let ctx = crate::network::router::Ctx {
            player_state: None,
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let commander = crate::network::router::Commander(1);
        assert!(
            message_range(&ctx, commander, proto::Cs11705::default())
                .unwrap()
                .ins_message_list
                .is_empty()
        );
        assert!(
            message_range(
                &ctx,
                commander,
                proto::Cs11705 {
                    id_list: vec![1; 30]
                }
            )
            .is_some()
        );
        assert!(
            message_range(
                &ctx,
                commander,
                proto::Cs11705 {
                    id_list: vec![1; 31]
                }
            )
            .is_none()
        );
        assert!(
            chat_data(&ctx, commander, proto::Cs11710 { r#type: 0 })
                .unwrap()
                .groups
                .is_empty()
        );
        assert!(chat_data(&ctx, commander, proto::Cs11710 { r#type: 1 }).is_none());
    }
}
