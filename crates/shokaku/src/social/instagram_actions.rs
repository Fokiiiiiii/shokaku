use crate::{packet::Packet, proto};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const INVALID: u32 = 1;
const MAX_POSTS: usize = 10000;
const MAX_COMMENTS: usize = 100;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PostState {
    posts: BTreeMap<u32, Post>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Post {
    liked: bool,
    read: bool,
    comments: BTreeMap<u32, Selection>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    index: u32,
    time: u32,
}

impl PostState {
    pub fn valid(&self) -> bool {
        self.posts.len() <= MAX_POSTS
            && self.posts.iter().all(|(&id, post)| {
                id != 0
                    && post.comments.len() <= MAX_COMMENTS
                    && post
                        .comments
                        .iter()
                        .all(|(&id, choice)| id != 0 && choice.index != 0)
            })
    }

    pub(crate) fn apply(
        &self,
        message: &mut proto::InsMessage,
        config: &crate::social::instagram_posts::PostConfig,
        anchor: u32,
    ) {
        let Some(post) = self.posts.get(&message.id) else {
            return;
        };
        message.is_good = u32::from(post.liked);
        message.good = message.good.saturating_add(message.is_good);
        message.is_read = u32::from(post.read);
        for comment in &mut message.player_discuss {
            if let Some(choice) = post.comments.get(&comment.id)
                && let Some(text) = choice
                    .index
                    .checked_sub(1)
                    .and_then(|i| comment.text_list.get(i as usize))
                    .cloned()
            {
                comment.text = text;
                comment.text_list.clear();
                comment.time = choice.time;
                if let Some(id) = config.reply_id(message.id, comment.id, choice.index) {
                    comment.npc_reply = vec![id];
                    let mut pending = vec![id];
                    while let Some(id) = pending.pop() {
                        if message.npc_reply.iter().any(|reply| reply.id == id) {
                            continue;
                        }
                        if let Some(reply) = config.npc(id, anchor, choice.time) {
                            pending.extend(reply.npc_reply.iter().copied());
                            message.npc_reply.push(reply);
                        }
                    }
                }
            }
        }
    }
}

pub struct Action;
impl Packet for Action {
    const REQUEST: u16 = 11701;
    const RESPONSE: u16 = 11702;
    type Request = proto::Cs11701;
    type Response = proto::Sc11702;
}

pub struct Comment;
impl Packet for Comment {
    const REQUEST: u16 = 11703;
    const RESPONSE: u16 = 11704;
    type Request = proto::Cs11703;
    type Response = proto::Sc11704;
}

fn message(ctx: &crate::network::router::Ctx<'_>, id: u32, now: u32) -> Option<proto::InsMessage> {
    let data = ctx.gamedata?;
    data.instagram
        .range(&[id], now, crate::social::instagram_data::anchor(ctx))
        .ins_message_list
        .pop()
}

pub fn action(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs11701,
) -> Option<proto::Sc11702> {
    let now = ctx.clock.unix_seconds();
    if !matches!(request.cmd, 1 | 3..=5) {
        return Some(proto::Sc11702 {
            result: INVALID,
            data: None,
        });
    }
    let config = &ctx.gamedata?.instagram;
    let Some(mut message) = message(ctx, request.id, now) else {
        return Some(proto::Sc11702 {
            result: INVALID,
            data: None,
        });
    };
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.instagram_posts.get_or_insert_with(PostState::default);
        if !state.posts.contains_key(&request.id) && state.posts.len() >= MAX_POSTS {
            return Err(());
        }
        let post = state.posts.entry(request.id).or_default();
        match request.cmd {
            3 if post.liked => return Err(()),
            3 => post.liked = true,
            5 => post.read = true,
            _ => (),
        }
        state.apply(
            &mut message,
            config,
            crate::social::instagram_data::anchor(ctx),
        );
        Ok(())
    })?;
    Some(proto::Sc11702 {
        result: if result.is_ok() { 0 } else { INVALID },
        data: result.is_ok().then_some(message),
    })
}

pub fn comment(
    ctx: &crate::network::router::Ctx<'_>,
    commander: crate::network::router::Commander,
    request: proto::Cs11703,
) -> Option<proto::Sc11704> {
    let now = ctx.clock.unix_seconds();
    let Some(mut message) = message(ctx, request.id, now) else {
        return Some(proto::Sc11704 {
            result: INVALID,
            data: None,
        });
    };
    let valid = message
        .player_discuss
        .iter()
        .find(|c| c.id == request.discuss)
        .is_some_and(|c| request.index > 0 && (request.index as usize) <= c.text_list.len());
    if !valid {
        return Some(proto::Sc11704 {
            result: INVALID,
            data: None,
        });
    }
    let config = &ctx.gamedata?.instagram;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let state = doc.instagram_posts.get_or_insert_with(PostState::default);
        if !state.posts.contains_key(&request.id) && state.posts.len() >= MAX_POSTS {
            return Err(());
        }
        let post = state.posts.entry(request.id).or_default();
        if post.comments.contains_key(&request.discuss) || post.comments.len() >= MAX_COMMENTS {
            return Err(());
        }
        post.comments.insert(
            request.discuss,
            Selection {
                index: request.index,
                time: now,
            },
        );
        state.apply(
            &mut message,
            config,
            crate::social::instagram_data::anchor(ctx),
        );
        Ok(())
    })?;
    Some(proto::Sc11704 {
        result: if result.is_ok() { 0 } else { INVALID },
        data: result.is_ok().then_some(message),
    })
}
