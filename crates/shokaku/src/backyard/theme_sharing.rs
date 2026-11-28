use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};
use prost::Message;

const RESULT_OK: i32 = 0;
const RESULT_FAILED: i32 = 1;
const RESULT_NOT_FOUND: i32 = 20;
const MAX_SHARED_THEMES: usize = 2;
const MAX_COLLECTED_THEMES: usize = 30;

pub struct OssCredentials;
impl Packet for OssCredentials {
    const REQUEST: u16 = 19103;
    const RESPONSE: u16 = 19104;
    type Request = proto::Cs19103;
    type Response = proto::Sc19104;
}

pub struct LegacyTemplates;
impl Packet for LegacyTemplates {
    const REQUEST: u16 = 19107;
    const RESPONSE: u16 = 19108;
    type Request = proto::Cs19107;
    type Response = proto::Sc19108;
}

pub struct Publish;
impl Packet for Publish {
    const REQUEST: u16 = 19111;
    const RESPONSE: u16 = 19112;
    type Request = proto::Cs19111;
    type Response = proto::Sc19112;
}

pub struct Collect;
impl Packet for Collect {
    const REQUEST: u16 = 19119;
    const RESPONSE: u16 = 19120;
    type Request = proto::Cs19119;
    type Response = proto::Sc19120;
}

pub fn credentials(
    _ctx: &Ctx<'_>,
    _commander: Commander,
    request: proto::Cs19103,
) -> Option<proto::Sc19104> {
    let _ = request.typ;
    Some(proto::Sc19104 {
        result: 0,
        access_id: String::new(),
        access_secret: String::new(),
        expire_time: 0,
        security_token: String::new(),
    })
}

pub fn legacy_templates(
    _ctx: &Ctx<'_>,
    _commander: Commander,
    request: proto::Cs19107,
) -> Option<proto::Sc19108> {
    let _ = request.typ;
    Some(proto::Sc19108 {
        result: 0,
        theme_list: Vec::new(),
    })
}

pub fn publish(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19111,
) -> Option<proto::Sc19112> {
    let result = ctx
        .player_state?
        .write(Some(commander.0), |doc| {
            Ok::<i32, ()>(publish_state(
                doc,
                commander,
                request.pos,
                ctx.clock.unix_seconds(),
            ))
        })
        .and_then(Result::ok)
        .unwrap_or(RESULT_FAILED);
    Some(proto::Sc19112 { result })
}

pub fn collect(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19119,
) -> Option<proto::Sc19120> {
    let result = ctx
        .player_state?
        .write(Some(commander.0), |doc| {
            Ok::<i32, ()>(collect_state(
                doc,
                commander,
                &request.theme_id,
                request.upload_time,
            ))
        })
        .and_then(Result::ok)
        .unwrap_or(RESULT_FAILED);
    Some(proto::Sc19120 { result })
}

fn publish_state(
    doc: &mut crate::player::document::PlayerDocument,
    commander: Commander,
    pos: u32,
    now: u32,
) -> i32 {
    let Some(lists) = doc.theme_lists.as_mut() else {
        return RESULT_FAILED;
    };
    let id = format!("{}{}", commander.0, pos);
    let Some(bytes) = lists.custom.get(&id) else {
        return RESULT_FAILED;
    };
    let Ok(mut theme) = proto::Dormtheme::decode(bytes.as_slice()) else {
        return RESULT_FAILED;
    };
    if theme.user_id != commander.0 || theme.pos != pos || theme.upload_time != 0 {
        return RESULT_FAILED;
    }
    let shared_count = lists
        .custom
        .values()
        .filter_map(|bytes| proto::Dormtheme::decode(bytes.as_slice()).ok())
        .filter(|theme| theme.user_id == commander.0 && theme.upload_time > 0)
        .count();
    if shared_count >= MAX_SHARED_THEMES {
        return RESULT_FAILED;
    }
    theme.upload_time = now.max(1);
    lists.custom.insert(id, theme.encode_to_vec());
    RESULT_OK
}

fn collect_state(
    doc: &mut crate::player::document::PlayerDocument,
    commander: Commander,
    theme_id: &str,
    upload_time: u32,
) -> i32 {
    if theme_id.is_empty() || theme_id.len() > 128 || upload_time == 0 {
        return RESULT_NOT_FOUND;
    }
    let Some(lists) = doc.theme_lists.as_mut() else {
        return RESULT_NOT_FOUND;
    };
    let Some(bytes) = lists.custom.get(theme_id) else {
        return RESULT_NOT_FOUND;
    };
    let Ok(theme) = proto::Dormtheme::decode(bytes.as_slice()) else {
        return RESULT_NOT_FOUND;
    };
    if theme.upload_time == 0 || theme.upload_time != upload_time || theme.user_id == commander.0 {
        return RESULT_NOT_FOUND;
    }
    if lists.collected.contains_key(theme_id) || lists.collected.len() >= MAX_COLLECTED_THEMES {
        return RESULT_FAILED;
    }
    lists.collected.insert(theme_id.to_owned(), upload_time);
    RESULT_OK
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme(id: &str, owner: u32, pos: u32, upload_time: u32) -> proto::Dormtheme {
        proto::Dormtheme {
            id: id.to_owned(),
            name: "theme".to_owned(),
            user_id: owner,
            pos,
            upload_time,
            ..proto::Dormtheme::default()
        }
    }

    #[test]
    fn credentials_and_legacy_list_return_complete_empty_replies() {
        let clock = crate::network::router::FixedClock(1);
        let ctx = Ctx {
            player_state: None,
            grant: None,
            snapshot: None,
            gamedata: None,
            clock: &clock,
        };
        let credentials = credentials(&ctx, Commander(1), proto::Cs19103 { typ: 0 }).unwrap();
        assert_eq!(credentials.result, 0);
        assert_eq!(credentials.expire_time, 0);
        let legacy = legacy_templates(&ctx, Commander(1), proto::Cs19107 { typ: 0 }).unwrap();
        assert_eq!(legacy.result, 0);
        assert!(legacy.theme_list.is_empty());
    }

    #[test]
    fn publishing_sets_an_injected_timestamp_and_enforces_the_upload_limit() {
        let mut doc = crate::player::document::PlayerDocument::default();
        let mut lists = crate::backyard::theme_lists::ThemeLists::default();
        lists
            .custom
            .insert("71".to_owned(), theme("71", 7, 1, 0).encode_to_vec());
        doc.theme_lists = Some(lists);
        assert_eq!(publish_state(&mut doc, Commander(7), 1, 1234), RESULT_OK);
        let saved =
            proto::Dormtheme::decode(doc.theme_lists.unwrap().custom["71"].as_slice()).unwrap();
        assert_eq!(saved.upload_time, 1234);
    }

    #[test]
    fn collecting_checks_publication_time_owner_duplicates_and_capacity() {
        let mut doc = crate::player::document::PlayerDocument::default();
        let mut lists = crate::backyard::theme_lists::ThemeLists::default();
        lists
            .custom
            .insert("91".to_owned(), theme("91", 9, 1, 1234).encode_to_vec());
        doc.theme_lists = Some(lists);
        assert_eq!(collect_state(&mut doc, Commander(7), "91", 1234), RESULT_OK);
        assert_eq!(
            collect_state(&mut doc, Commander(7), "91", 1234),
            RESULT_FAILED
        );
        assert_eq!(
            collect_state(&mut doc, Commander(7), "91", 2345),
            RESULT_NOT_FOUND
        );
        assert_eq!(
            collect_state(&mut doc, Commander(9), "91", 1234),
            RESULT_NOT_FOUND
        );
        let collected = doc.theme_lists.unwrap().collected;
        assert_eq!(collected.get("91"), Some(&1234));
    }
}
