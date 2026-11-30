use crate::{
    network::router::{Commander, Ctx},
    packet::{Packet, Required},
    proto,
};
use prost::Message;

const RESULT_OK: i32 = 0;
const RESULT_FAILED: i32 = 1;
const MAX_TEMPLATES: u32 = 10;
const MAX_NAME_CHARS: usize = 20;
const MAX_FURNITURE: usize = 512;
const MAX_HASH_CHARS: usize = 32;

pub struct Save;
impl Packet for Save {
    const REQUEST: u16 = 19109;
    const RESPONSE: u16 = 19110;
    type Request = proto::Cs19109;
    type Response = proto::Sc19110;

    fn valid_payload(payload: &[u8]) -> bool {
        crate::wire::WireMessage::parse(payload).is_some_and(|wire| {
            wire.repeated(3).all(|value| {
                value.as_bytes().is_some_and(|bytes| {
                    crate::wire::has_fields(bytes, proto::Furnitureputinfo::REQUIRED)
                        && crate::wire::WireMessage::parse(bytes).is_some_and(|item| {
                            item.repeated(5).all(|child| {
                                child.as_bytes().is_some_and(|child| {
                                    crate::wire::has_fields(child, proto::Childinfo::REQUIRED)
                                })
                            })
                        })
                })
            })
        })
    }
}

pub fn save(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19109,
) -> Option<proto::Sc19110> {
    let result = if valid(&request) {
        ctx.player_state
            .and_then(|state| {
                state.write(Some(commander.0), |doc| {
                    let id = format!("{}{}", commander.0, request.pos);
                    let mut lists = doc.theme_lists.clone().unwrap_or_default();
                    if !lists.custom.contains_key(&id)
                        && lists.custom.len() >= MAX_TEMPLATES as usize
                    {
                        return Ok::<i32, ()>(RESULT_FAILED);
                    }
                    lists.collected.remove(&id);
                    lists.liked.remove(&id);
                    lists.custom.insert(
                        id.clone(),
                        proto::Dormtheme {
                            id,
                            name: request.name.clone(),
                            furniture_put_list: request.furniture_put_list.clone(),
                            user_id: commander.0,
                            pos: request.pos,
                            like_count: 0,
                            fav_count: 0,
                            upload_time: 0,
                            icon_image_md5: request.icon_image_md5.clone(),
                            image_md5: request.image_md5.clone(),
                        }
                        .encode_to_vec(),
                    );
                    if lists.valid() {
                        doc.theme_lists = Some(lists);
                        Ok(RESULT_OK)
                    } else {
                        Ok(RESULT_FAILED)
                    }
                })
            })
            .and_then(|result| result.ok())
            .unwrap_or(RESULT_FAILED)
    } else {
        RESULT_FAILED
    };
    Some(proto::Sc19110 { result })
}

fn valid(request: &proto::Cs19109) -> bool {
    (1..=MAX_TEMPLATES).contains(&request.pos)
        && !request.name.trim().is_empty()
        && request.name.chars().count() <= MAX_NAME_CHARS
        && !request.name.chars().any(char::is_control)
        && request.furniture_put_list.len() <= MAX_FURNITURE
        && valid_hash(&request.icon_image_md5)
        && valid_hash(&request.image_md5)
        && request.furniture_put_list.iter().all(|furniture| {
            furniture.id.parse::<u32>().is_ok_and(|id| id != 0)
                && furniture
                    .child
                    .iter()
                    .all(|child| child.id.parse::<u32>().is_ok_and(|id| id != 0))
                && furniture.child.len() <= MAX_FURNITURE
        })
}

fn valid_hash(value: &str) -> bool {
    value.is_empty()
        || (value.len() == MAX_HASH_CHARS && value.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> proto::Cs19109 {
        proto::Cs19109 {
            pos: 1,
            name: "テーマ".to_owned(),
            furniture_put_list: vec![proto::Furnitureputinfo {
                id: "1001".to_owned(),
                x: 0,
                y: 0,
                dir: 0,
                child: vec![],
                parent: 0,
                ship_id: 1,
            }],
            icon_image_md5: String::new(),
            image_md5: String::new(),
        }
    }

    #[test]
    fn custom_template_validation_enforces_client_limits_and_furniture_ids() {
        let mut value = request();
        assert!(valid(&value));
        value.pos = 0;
        assert!(!valid(&value));
        value = request();
        value.name = "   ".to_owned();
        assert!(!valid(&value));
        value = request();
        value.image_md5 = "not-md5".to_owned();
        assert!(!valid(&value));
        value = request();
        value.furniture_put_list[0].id = "0".to_owned();
        assert!(!valid(&value));
    }
}
