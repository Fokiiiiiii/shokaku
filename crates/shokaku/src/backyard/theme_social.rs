use crate::{
    backyard::theme_lists::{ThemeLists, ThemeReport},
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};
use prost::Message;

const RESULT_OK: i32 = 0;
const RESULT_FAILED: i32 = 1;
const RESULT_NOT_FOUND: i32 = 20;
const TYPE_CUSTOM: i32 = 2;
const MAX_SHARED_THEMES: usize = 2;
const MAX_COLLECTIONS: usize = 30;

pub struct LegacyList;
impl Packet for LegacyList {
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

pub struct Like;
impl Packet for Like {
    const REQUEST: u16 = 19121;
    const RESPONSE: u16 = 19122;
    type Request = proto::Cs19121;
    type Response = proto::Sc19122;
}

pub fn legacy_list(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19107,
) -> Option<proto::Sc19108> {
    if request.typ != TYPE_CUSTOM {
        return Some(proto::Sc19108 {
            result: if request.typ == 0 {
                RESULT_OK
            } else {
                RESULT_FAILED
            } as u32,
            theme_list: vec![],
        });
    }
    let themes = ctx.player_state?.read(Some(commander.0), |doc| {
        doc.theme_lists
            .as_ref()
            .map(|lists| {
                lists
                    .custom
                    .values()
                    .filter_map(|bytes| proto::Dormtheme::decode(bytes.as_slice()).ok())
                    .collect()
            })
            .unwrap_or_default()
    })?;
    Some(proto::Sc19108 {
        result: RESULT_OK as u32,
        theme_list: themes,
    })
}

pub fn publish(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19111,
) -> Option<proto::Sc19112> {
    let now = ctx.clock.unix_seconds().max(1);
    let result = ctx
        .player_state?
        .write(Some(commander.0), |doc| {
            let mut lists = doc.theme_lists.clone().unwrap_or_default();
            let result = publish_theme(&mut lists, commander.0, request.pos, now);
            if result != RESULT_OK {
                return Ok::<_, ()>(result);
            }
            doc.theme_lists = Some(lists);
            Ok(RESULT_OK)
        })?
        .ok()?;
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
            let mut lists = doc.theme_lists.clone().unwrap_or_default();
            let result = collect_theme(&mut lists, &request.theme_id, request.upload_time);
            if result != RESULT_OK {
                return Ok::<_, ()>(result);
            }
            doc.theme_lists = Some(lists);
            Ok(RESULT_OK)
        })?
        .ok()?;
    Some(proto::Sc19120 { result })
}

pub fn like(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19121,
) -> Option<proto::Sc19122> {
    let result = ctx.player_state?.read(Some(commander.0), |doc| {
        let lists = doc.theme_lists.as_ref();
        let Some(theme) =
            lists.and_then(|lists| shared_theme(lists, &request.theme_id, request.upload_time))
        else {
            return RESULT_NOT_FOUND;
        };
        if theme.user_id == commander.0 {
            return RESULT_FAILED;
        }
        RESULT_NOT_FOUND
    })?;
    Some(proto::Sc19122 { result })
}

fn shared_theme(lists: &ThemeLists, id: &str, upload_time: u32) -> Option<proto::Dormtheme> {
    if id.is_empty() || id.len() > 128 || upload_time == 0 {
        return None;
    }
    lists
        .custom
        .get(id)
        .and_then(|bytes| proto::Dormtheme::decode(bytes.as_slice()).ok())
        .filter(|theme| theme.upload_time == upload_time && theme.upload_time > 0)
}

fn publish_theme(lists: &mut ThemeLists, commander: u32, pos: u32, upload_time: u32) -> i32 {
    let id = format!("{commander}{pos}");
    let Some(bytes) = lists.custom.get(&id).cloned() else {
        return RESULT_FAILED;
    };
    let Ok(mut theme) = proto::Dormtheme::decode(bytes.as_slice()) else {
        return RESULT_FAILED;
    };
    if theme.pos != pos || theme.user_id != commander || theme.upload_time > 0 {
        return RESULT_FAILED;
    }
    if lists
        .custom
        .values()
        .filter_map(|bytes| proto::Dormtheme::decode(bytes.as_slice()).ok())
        .filter(|theme| theme.user_id == commander && theme.upload_time > 0)
        .count()
        >= MAX_SHARED_THEMES
    {
        return RESULT_FAILED;
    }
    theme.upload_time = upload_time.max(1);
    lists.custom.insert(id, theme.encode_to_vec());
    if lists.valid() {
        RESULT_OK
    } else {
        RESULT_FAILED
    }
}

fn collect_theme(lists: &mut ThemeLists, id: &str, upload_time: u32) -> i32 {
    let Some(mut theme) = shared_theme(lists, id, upload_time) else {
        return RESULT_NOT_FOUND;
    };
    if lists.collected.contains_key(id) {
        return RESULT_FAILED;
    }
    if lists.collected.len() >= MAX_COLLECTIONS {
        return RESULT_FAILED;
    }
    theme.fav_count = theme.fav_count.saturating_add(1);
    lists.custom.insert(id.to_owned(), theme.encode_to_vec());
    lists.collected.insert(id.to_owned(), upload_time);
    RESULT_OK
}
use std::collections::BTreeSet;

const MAX_REPORTS: usize = 128;
const MAX_REPORT_NAME_CHARS: usize = 64;
const MAX_THEME_ID_BYTES: usize = 128;

pub struct Unshare;
impl Packet for Unshare {
    const REQUEST: u16 = 19125;
    const RESPONSE: u16 = 19126;
    type Request = proto::Cs19125;
    type Response = proto::Sc19126;
}

pub struct Uncollect;
impl Packet for Uncollect {
    const REQUEST: u16 = 19127;
    const RESPONSE: u16 = 19128;
    type Request = proto::Cs19127;
    type Response = proto::Sc19128;
}

pub struct Report;
impl Packet for Report {
    const REQUEST: u16 = 19129;
    const RESPONSE: u16 = 19130;
    type Request = proto::Cs19129;
    type Response = proto::Sc19130;
}

pub struct PreviewMd5;
impl Packet for PreviewMd5 {
    const REQUEST: u16 = 19131;
    const RESPONSE: u16 = 19132;
    type Request = proto::Cs19131;
    type Response = proto::Sc19132;
}

pub fn unshare(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19125,
) -> Option<proto::Sc19126> {
    let result = ctx
        .player_state?
        .write(Some(commander.0), |doc| {
            let Some(lists) = doc.theme_lists.as_mut() else {
                return Ok::<i32, ()>(RESULT_FAILED);
            };
            let theme_id = format!("{}{}", commander.0, request.pos);
            let Some(bytes) = lists.custom.get_mut(&theme_id) else {
                return Ok(RESULT_FAILED);
            };
            let Ok(mut theme) = proto::Dormtheme::decode(bytes.as_slice()) else {
                return Ok(RESULT_FAILED);
            };
            if theme.user_id != commander.0 || theme.pos != request.pos || theme.upload_time == 0 {
                return Ok(RESULT_FAILED);
            }
            theme.upload_time = 0;
            theme.like_count = 0;
            theme.fav_count = 0;
            *bytes = theme.encode_to_vec();
            lists.collected.remove(&theme_id);
            lists.liked.remove(&theme_id);
            Ok(RESULT_OK)
        })
        .and_then(Result::ok)
        .unwrap_or(RESULT_FAILED);
    Some(proto::Sc19126 { result })
}

pub fn uncollect(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19127,
) -> Option<proto::Sc19128> {
    let result = if valid_theme_id(&request.theme_id) {
        ctx.player_state
            .and_then(|state| {
                state
                    .write(Some(commander.0), |doc| {
                        let Some(lists) = doc.theme_lists.as_mut() else {
                            return Ok::<i32, ()>(RESULT_FAILED);
                        };
                        let Some(upload_time) = lists.collected.remove(&request.theme_id) else {
                            return Ok(RESULT_FAILED);
                        };
                        if let Some(mut theme) = shared_theme(lists, &request.theme_id, upload_time)
                        {
                            theme.fav_count = theme.fav_count.saturating_sub(1);
                            lists
                                .custom
                                .insert(request.theme_id.clone(), theme.encode_to_vec());
                        }
                        Ok(RESULT_OK)
                    })
                    .and_then(Result::ok)
            })
            .unwrap_or(RESULT_FAILED)
    } else {
        RESULT_FAILED
    };
    Some(proto::Sc19128 { result })
}

pub fn report(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19129,
) -> Option<proto::Sc19130> {
    let result = if valid_report(&request) {
        ctx.player_state
            .and_then(|state| {
                state
                    .write(Some(commander.0), |doc| {
                        let mut lists = doc.theme_lists.clone().unwrap_or_default();
                        if lists.reports.len() >= MAX_REPORTS {
                            return Ok::<i32, ()>(RESULT_FAILED);
                        }
                        lists.reports.push(ThemeReport {
                            target_id: request.target_id,
                            target_name: request.target_name.clone(),
                            theme_id: request.theme_id.clone(),
                            theme_name: request.theme_name.clone(),
                            reason: request.reason,
                        });
                        if lists.valid() {
                            doc.theme_lists = Some(lists);
                            Ok(RESULT_OK)
                        } else {
                            Ok(RESULT_FAILED)
                        }
                    })
                    .and_then(Result::ok)
            })
            .unwrap_or(RESULT_FAILED)
    } else {
        RESULT_FAILED
    };
    Some(proto::Sc19130 { result })
}

pub fn preview_md5(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19131,
) -> Option<proto::Sc19132> {
    let list = ctx.player_state?.read(Some(commander.0), |doc| {
        let Some(themes) = doc.theme_lists.as_ref() else {
            return Vec::new();
        };
        let ids: BTreeSet<_> = request
            .id_list
            .iter()
            .filter(|id| valid_theme_id(id))
            .collect();
        ids.into_iter()
            .filter_map(|id| {
                themes.custom.get(id.as_str()).and_then(|bytes| {
                    proto::Dormtheme::decode(bytes.as_slice())
                        .ok()
                        .map(|theme| proto::ThemeMd5 {
                            id: id.clone(),
                            md5: theme.icon_image_md5,
                        })
                })
            })
            .collect()
    })?;
    Some(proto::Sc19132 { list })
}

fn valid_theme_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= MAX_THEME_ID_BYTES && !id.chars().any(char::is_control)
}

fn valid_report(request: &proto::Cs19129) -> bool {
    request.target_id != 0
        && !request.target_name.trim().is_empty()
        && request.target_name.chars().count() <= MAX_REPORT_NAME_CHARS
        && valid_theme_id(&request.theme_id)
        && !request.theme_name.trim().is_empty()
        && request.theme_name.chars().count() <= MAX_REPORT_NAME_CHARS
        && request.reason != 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn lists() -> ThemeLists {
        let theme = proto::Dormtheme {
            id: "7-1".to_owned(),
            name: "test".to_owned(),
            user_id: 7,
            pos: 1,
            upload_time: 100,
            ..Default::default()
        };
        ThemeLists {
            custom: BTreeMap::from([(theme.id.clone(), theme.encode_to_vec())]),
            collected: BTreeMap::new(),
            ..Default::default()
        }
    }

    fn report_request() -> proto::Cs19129 {
        proto::Cs19129 {
            target_id: 42,
            target_name: "司令官".to_owned(),
            theme_id: "4201".to_owned(),
            theme_name: "テーマ".to_owned(),
            reason: 1,
        }
    }

    #[test]
    fn published_theme_lookup_checks_upload_generation() {
        let values = lists();
        assert!(shared_theme(&values, "7-1", 100).is_some());
        assert!(shared_theme(&values, "7-1", 99).is_none());
        assert!(shared_theme(&values, "missing", 100).is_none());
    }

    #[test]
    fn publish_updates_saved_template_and_obeys_active_share_limit() {
        let mut values = lists();
        let initial = proto::Dormtheme {
            id: "71".to_owned(),
            name: "draft".to_owned(),
            user_id: 7,
            pos: 1,
            ..Default::default()
        };
        values
            .custom
            .insert(initial.id.clone(), initial.encode_to_vec());
        assert_eq!(publish_theme(&mut values, 7, 1, 200), RESULT_OK);
        assert_eq!(shared_theme(&values, "71", 200).unwrap().upload_time, 200);
        assert_eq!(publish_theme(&mut values, 7, 1, 201), RESULT_FAILED);
        let second = proto::Dormtheme {
            id: "72".to_owned(),
            user_id: 7,
            pos: 2,
            upload_time: 202,
            ..Default::default()
        };
        let third = proto::Dormtheme {
            id: "73".to_owned(),
            user_id: 7,
            pos: 3,
            ..Default::default()
        };
        values
            .custom
            .insert(second.id.clone(), second.encode_to_vec());
        values
            .custom
            .insert(third.id.clone(), third.encode_to_vec());
        assert_eq!(publish_theme(&mut values, 7, 3, 203), RESULT_FAILED);
    }

    #[test]
    fn collection_checks_timestamp_and_duplicates() {
        let mut values = lists();
        assert_eq!(collect_theme(&mut values, "7-1", 100), RESULT_OK);
        assert_eq!(collect_theme(&mut values, "7-1", 100), RESULT_FAILED);
        assert_eq!(collect_theme(&mut values, "7-1", 99), RESULT_NOT_FOUND);
    }

    #[test]
    fn report_accepts_client_report_and_rejects_empty_target_or_reason() {
        let mut request = report_request();
        assert!(valid_report(&request));
        request.target_id = 0;
        assert!(!valid_report(&request));
        request = report_request();
        request.reason = 0;
        assert!(!valid_report(&request));
    }

    #[test]
    fn theme_ids_are_bounded_and_nonempty() {
        assert!(valid_theme_id("4201"));
        assert!(!valid_theme_id(""));
        assert!(!valid_theme_id(&"x".repeat(MAX_THEME_ID_BYTES + 1)));
    }
}
