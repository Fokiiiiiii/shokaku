use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};

const INVALID: u32 = 1;

pub struct Favorite;
impl Packet for Favorite {
    const REQUEST: u16 = 11716;
    const RESPONSE: u16 = 11717;
    type Request = proto::Cs11716;
    type Response = proto::Sc11717;
}

pub struct Topic;
impl Packet for Topic {
    const REQUEST: u16 = 11718;
    const RESPONSE: u16 = 11719;
    type Request = proto::Cs11718;
    type Response = proto::Sc11719;
}

pub fn favorite(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs11716,
) -> Option<proto::Sc11717> {
    let result = ctx.player_state.and_then(|state| {
        state.write(Some(commander.0), |doc| {
            if request.value > 1 {
                return Err(());
            }
            let group = doc
                .instagram_chat
                .as_mut()
                .and_then(|chat| chat.groups.get_mut(&request.group_id))
                .ok_or(())?;
            group.favorite = request.value == 1;
            Ok::<_, ()>(())
        })
    });
    Some(proto::Sc11717 {
        result: if matches!(result, Some(Ok(()))) {
            0
        } else {
            INVALID
        },
    })
}

pub fn topic(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs11718,
) -> Option<proto::Sc11719> {
    let result = ctx.player_state.and_then(|state| {
        state.write(Some(commander.0), |doc| {
            let group = doc
                .instagram_chat
                .as_mut()
                .and_then(|chat| {
                    chat.groups
                        .values_mut()
                        .find(|group| group.topics.contains_key(&request.chat_group_id))
                })
                .ok_or(())?;
            group.current_topic = request.chat_group_id;
            Ok::<_, ()>(())
        })
    });
    Some(proto::Sc11719 {
        result: if matches!(result, Some(Ok(()))) {
            0
        } else {
            INVALID
        },
    })
}
