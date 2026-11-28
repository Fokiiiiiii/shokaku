use crate::{
    player::gamedata::{Catalog, list_entries, value_entries_from},
    proto,
};
use serde_json::Value;
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    io,
};

const INITIAL_GOOD: u32 = 0;
const JP_ANCHOR: u32 = 1_606_057_200;

#[derive(Clone, Debug, Default)]
pub(crate) struct PostConfig {
    posts: BTreeMap<u32, Value>,
    npcs: BTreeMap<u32, Value>,
    language: BTreeMap<String, Value>,
    chats: BTreeMap<u32, Value>,
    chat_language: BTreeMap<u32, Value>,
    red_packets: BTreeMap<u32, Value>,
}

impl PostConfig {
    pub(crate) fn load(source: &Catalog<'_>) -> io::Result<Self> {
        Ok(Self {
            posts: source.values("activity_ins_template")?,
            npcs: source.values("activity_ins_npc_template")?,
            language: source.named_rows("activity_ins_language")?,
            chats: source.values("activity_ins_chat_group")?,
            chat_language: source.values("activity_ins_chat_language")?,
            red_packets: source.values("activity_ins_redpackage")?,
        })
    }

    pub(crate) fn chat(&self, id: u32) -> Option<&Value> {
        self.chats.get(&id)
    }

    pub(crate) fn chat_reply_drops(&self, topic_id: u32, chat_id: u32) -> Option<Vec<[u32; 3]>> {
        let topic = self.chats.get(&topic_id)?;
        let content = topic.get("content")?.as_array()?;
        if !content.iter().any(|id| value_u32(id) == Some(chat_id)) {
            return None;
        }
        let line = self.chat_language.get(&chat_id)?;
        let mut drops = Vec::new();
        if value_u32(line.get("type")?) == Some(4) {
            let packet_id = line.get("param").and_then(value_u32)?;
            let content = list_entries(self.red_packets.get(&packet_id)?.get("content")?).ok()?;
            let drop = |values: &[&Value]| {
                let [kind, id, count] = values else {
                    return None;
                };
                Some([value_u32(kind)?, value_u32(id)?, value_u32(count)?])
            };
            if let Some(value) = drop(&content) {
                drops.push(value);
            } else {
                for row in content {
                    drops.push(drop(&list_entries(row).ok()?)?);
                }
            }
        }
        Some(drops)
    }

    fn text(&self, key: &str) -> &str {
        self.language
            .get(key)
            .and_then(|v| v.get("value"))
            .and_then(Value::as_str)
            .unwrap_or_default()
    }

    pub(crate) fn npc(&self, id: u32, anchor: u32, fallback: u32) -> Option<proto::InsNpc> {
        let row = self.npcs.get(&id)?;
        Some(proto::InsNpc {
            id,
            time: timestamp(row, "time_persist", anchor).unwrap_or(fallback),
            text: match self.text(string(row, "message_persist")) {
                "" => "コメント本文は配信されていません。".to_owned(),
                text => text.to_owned(),
            },
            npc_reply: ids(row, "npc_reply_persist"),
        })
    }

    pub(crate) fn reply_id(&self, post_id: u32, discuss: u32, index: u32) -> Option<u32> {
        let key = post_key(post_id, self.posts.get(&post_id)?);
        let suffix = key.strip_prefix("ins_")?;
        let reply_key = format!("op_reply_{suffix}_{discuss}_{index}");
        self.npcs
            .iter()
            .find_map(|(&id, row)| (string(row, "message_persist") == reply_key).then_some(id))
    }

    pub(crate) fn range(&self, requested: &[u32], now: u32, anchor: u32) -> proto::Sc11706 {
        let mut seen = BTreeSet::new();
        let ins_message_list = requested
            .iter()
            .filter(|id| seen.insert(**id))
            .filter_map(|&id| {
                let row = self.posts.get(&id)?;
                let published = timestamp(row, "time", anchor)?;
                if published > now {
                    return None;
                }
                let time = timestamp(row, "time_persist", anchor).unwrap_or(published);
                let key = post_key(id, row);
                let key = key.as_ref();
                if !self.language.contains_key(key)
                    && !(key.is_empty() && row.get("type").and_then(value_u32) == Some(2))
                {
                    return None;
                }
                let mut groups: BTreeMap<u32, BTreeMap<u32, String>> = BTreeMap::new();
                if let Some(suffix) = key.strip_prefix("ins_") {
                    let prefix = format!("ins_op_{suffix}_");
                    for (key, _) in self.language.range(prefix.clone()..) {
                        let Some(rest) = key.strip_prefix(&prefix) else {
                            break;
                        };
                        let mut parts = rest.split('_');
                        if let (Some(Ok(group)), Some(Ok(index)), None) = (
                            parts.next().map(str::parse::<u32>),
                            parts.next().map(str::parse::<u32>),
                            parts.next(),
                        ) && group > 0
                            && index > 0
                        {
                            groups.entry(group).or_default().insert(
                                index,
                                match self.text(key) {
                                    "" if index == 1 => "いいですね！".to_owned(),
                                    "" => "また聞かせてください！".to_owned(),
                                    text => text.to_owned(),
                                },
                            );
                        }
                    }
                }
                let player_discuss = groups
                    .into_iter()
                    .map(|(id, options)| proto::InsPlayer {
                        id,
                        time,
                        text_list: options.into_values().collect(),
                        text: String::new(),
                        npc_reply: vec![],
                    })
                    .collect();
                let npc_discuss: Vec<_> = ids(row, "npc_discuss_persist")
                    .into_iter()
                    .filter_map(|id| self.npc(id, anchor, time))
                    .collect();
                let mut pending: Vec<_> = npc_discuss
                    .iter()
                    .flat_map(|npc| npc.npc_reply.iter().copied())
                    .collect();
                let mut replies = BTreeMap::new();
                while let Some(id) = pending.pop() {
                    if replies.contains_key(&id) {
                        continue;
                    }
                    if let Some(npc) = self.npc(id, anchor, time) {
                        pending.extend(npc.npc_reply.iter().copied());
                        replies.insert(id, npc);
                    }
                }
                Some(proto::InsMessage {
                    id,
                    time,
                    text: match self.text(key) {
                        "" if !key.is_empty() => "投稿本文は配信されていません。".to_owned(),
                        text => text.to_owned(),
                    },
                    picture: Some(string(row, "picture_persist").to_owned()),
                    player_discuss,
                    npc_discuss,
                    npc_reply: replies.into_values().collect(),
                    good: INITIAL_GOOD,
                    is_good: 0,
                    is_read: 0,
                    oalist_pic: Some(string(row, "oalist_pic_persist").to_owned()),
                })
            })
            .collect();
        proto::Sc11706 { ins_message_list }
    }
}

fn post_key(id: u32, row: &Value) -> Cow<'_, str> {
    let key = string(row, "message_persist");
    if key.is_empty()
        && row.get("type").and_then(value_u32) == Some(1)
        && row.get("is_active").and_then(value_u32) == Some(1)
    {
        Cow::Owned(format!("ins_{id}"))
    } else {
        Cow::Borrowed(key)
    }
}

fn value_u32(value: &Value) -> Option<u32> {
    value
        .as_u64()
        .and_then(|number| u32::try_from(number).ok())
        .or_else(|| value.as_str()?.parse().ok())
}

fn string<'a>(row: &'a Value, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn ids(row: &Value, key: &str) -> Vec<u32> {
    row.get(key)
        .cloned()
        .and_then(|v| value_entries_from(v).ok())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()))
        .collect()
}

fn timestamp(row: &Value, key: &str, anchor: u32) -> Option<u32> {
    crate::island::config::timestamp(
        row.get(key)?.clone(),
        if anchor == 0 { JP_ANCHOR } else { anchor },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn post_range_builds_comments_options_and_obeys_publication_time() {
        let date = json!([[2019, 10, 31], [21, 0, 0]]);
        let config = PostConfig {
            posts: BTreeMap::from([(
                1,
                json!({"time":date, "time_persist":date, "message_persist":"ins_1", "picture_persist":"image", "npc_discuss_persist":[7]}),
            )]),
            npcs: BTreeMap::from([
                (
                    7,
                    json!({"time_persist":date, "message_persist":"comment", "npc_reply_persist":[8]}),
                ),
                (
                    8,
                    json!({"time_persist":date, "message_persist":"reply", "npc_reply_persist":[]}),
                ),
            ]),
            chats: BTreeMap::new(),
            chat_language: BTreeMap::new(),
            red_packets: BTreeMap::new(),
            language: BTreeMap::from([
                ("ins_1".into(), json!({"value":"post"})),
                ("comment".into(), json!({"value":"hello"})),
                ("reply".into(), json!({"value":"reply text"})),
                ("ins_op_1_1_1".into(), json!({"value":"first"})),
                ("ins_op_1_1_2".into(), json!({"value":"second"})),
            ]),
        };
        let published = 1_572_523_200;
        assert!(
            config
                .range(&[1], published - 1, JP_ANCHOR)
                .ins_message_list
                .is_empty()
        );
        let response = config.range(&[1, 1, 99], published, JP_ANCHOR);
        assert_eq!(response.ins_message_list.len(), 1);
        let post = &response.ins_message_list[0];
        assert_eq!(
            (post.id, post.time, post.text.as_str()),
            (1, published, "post")
        );
        assert_eq!(post.player_discuss[0].text_list, ["first", "second"]);
        assert_eq!(post.npc_discuss[0].text, "hello");
        assert_eq!(post.npc_reply[0].text, "reply text");
        assert_eq!((post.good, post.is_good, post.is_read), (0, 0, 0));
    }

    #[test]
    fn scheduled_character_post_uses_language_keys_when_persist_key_is_empty() {
        let date = json!([[2019, 10, 31], [21, 0, 0]]);
        let config = PostConfig {
            posts: BTreeMap::from([(
                42,
                json!({"time":date, "type":1, "is_active":1, "message_persist":""}),
            )]),
            npcs: BTreeMap::from([(7, json!({"message_persist":"op_reply_42_1_1"}))]),
            language: BTreeMap::from([
                ("ins_42".into(), json!({"value":"scheduled post"})),
                ("ins_op_42_1_1".into(), json!({"value":"comment option"})),
            ]),
            ..Default::default()
        };
        let response = config.range(&[42], 1_572_523_200, JP_ANCHOR);
        let post = &response.ins_message_list[0];
        assert_eq!(post.text, "scheduled post");
        assert_eq!(post.player_discuss[0].text_list, ["comment option"]);
        assert_eq!(config.reply_id(42, 1, 1), Some(7));
    }

    #[test]
    fn scheduled_japanese_post_supplies_text_for_empty_catalog_values() {
        let config = PostConfig {
            posts: BTreeMap::from([(
                683,
                json!({"time":[[2026, 11, 26], [21, 30, 0]], "type":1, "is_active":1, "message_persist":""}),
            )]),
            language: BTreeMap::from([
                ("ins_683".into(), json!({"value":""})),
                ("ins_op_683_1_1".into(), json!({"value":""})),
                ("ins_op_683_1_2".into(), json!({"value":""})),
            ]),
            ..Default::default()
        };
        let response = config.range(&[683], 1_800_000_000, JP_ANCHOR);
        let post = &response.ins_message_list[0];
        assert!(!post.text.is_empty());
        let choices = &post.player_discuss[0].text_list;
        assert_eq!(choices.len(), 2);
        assert!(choices.iter().all(|choice| !choice.is_empty()));
        assert_ne!(choices[0], choices[1]);
    }

    #[test]
    fn chat_red_packet_requires_a_configured_line_and_resolves_its_drop() {
        let config = PostConfig {
            chats: BTreeMap::from([(7, json!({"content":[342]}))]),
            chat_language: BTreeMap::from([(342, json!({"type":4,"param":"303"}))]),
            red_packets: BTreeMap::from([(303, json!({"content":[[1,2,100]]}))]),
            ..Default::default()
        };
        assert_eq!(config.chat_reply_drops(7, 342), Some(vec![[1, 2, 100]]));
        assert_eq!(config.chat_reply_drops(7, 343), None);
    }
}
