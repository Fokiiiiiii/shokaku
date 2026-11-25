use crate::{
    gamedata::{read_optional, value_entries_from},
    proto,
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    path::Path,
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
    pub(crate) fn load(dir: &Path) -> io::Result<Self> {
        Ok(Self {
            posts: read_optional(dir.join("activity_ins_template.json"))?.unwrap_or_default(),
            npcs: read_optional(dir.join("activity_ins_npc_template.json"))?.unwrap_or_default(),
            language: read_optional(dir.join("activity_ins_language.json"))?.unwrap_or_default(),
            chats: read_optional(dir.join("activity_ins_chat_group.json"))?.unwrap_or_default(),
            chat_language: read_optional(dir.join("activity_ins_chat_language.json"))?
                .unwrap_or_default(),
            red_packets: read_optional(dir.join("activity_ins_redpackage.json"))?
                .unwrap_or_default(),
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
            let content = self
                .red_packets
                .get(&packet_id)?
                .get("content")?
                .as_array()?;
            for drop in content {
                let values = drop.as_array()?;
                let [kind, id, count] = values.as_slice() else {
                    return None;
                };
                drops.push([value_u32(kind)?, value_u32(id)?, value_u32(count)?]);
            }
        }
        Some(drops)
    }

    fn text(&self, key: &str) -> String {
        self.language
            .get(key)
            .and_then(|v| v.get("value"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    }

    pub(crate) fn npc(&self, id: u32, anchor: u32, fallback: u32) -> Option<proto::InsNpc> {
        let row = self.npcs.get(&id)?;
        Some(proto::InsNpc {
            id,
            time: timestamp(row, "time_persist", anchor).unwrap_or(fallback),
            text: self.text(string(row, "message_persist")),
            npc_reply: ids(row, "npc_reply_persist"),
        })
    }

    pub(crate) fn reply_id(&self, post_id: u32, discuss: u32, index: u32) -> Option<u32> {
        let key = string(self.posts.get(&post_id)?, "message_persist").strip_prefix("ins_")?;
        let reply_key = format!("op_reply_{key}_{discuss}_{index}");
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
                let key = string(row, "message_persist");
                if !self.language.contains_key(key) {
                    return None;
                }
                let mut groups: BTreeMap<u32, BTreeMap<u32, String>> = BTreeMap::new();
                if let Some(suffix) = key.strip_prefix("ins_") {
                    let prefix = format!("ins_op_{suffix}_");
                    for (key, value) in self.language.range(prefix.clone()..) {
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
                                value
                                    .get("value")
                                    .and_then(Value::as_str)
                                    .unwrap_or_default()
                                    .to_owned(),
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
                    text: self.text(key),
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
    crate::island_config::timestamp(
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
