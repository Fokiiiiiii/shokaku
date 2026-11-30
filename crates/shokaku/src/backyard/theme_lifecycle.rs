use crate::{
    backyard::theme_lists::ThemeLists,
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};
use prost::Message;
use serde::{Deserialize, Serialize};

const RESULT_OK: i32 = 0;
const RESULT_FAILED: i32 = 1;
const MAX_TEMPLATE_POS: u32 = 10;
const MAX_THEME_ID_BYTES: usize = 128;
const MAX_REPORT_NAME_BYTES: usize = 128;
const MAX_REPORTS: usize = 1000;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeReports {
    pub reports: Vec<ThemeReport>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeReport {
    pub target_id: u32,
    pub target_name: String,
    pub theme_id: String,
    pub theme_name: String,
    pub reason: u32,
}

impl ThemeReports {
    pub fn valid(&self) -> bool {
        self.reports.len() <= MAX_REPORTS
            && self.reports.iter().all(|r| {
                report_result(&proto::Cs19129 {
                    target_id: r.target_id,
                    target_name: r.target_name.clone(),
                    theme_id: r.theme_id.clone(),
                    theme_name: r.theme_name.clone(),
                    reason: r.reason,
                }) == RESULT_OK
            })
    }
}

pub struct Delete;
impl Packet for Delete {
    const REQUEST: u16 = 19123;
    const RESPONSE: u16 = 19124;
    type Request = proto::Cs19123;
    type Response = proto::Sc19124;
}

pub struct Report;
impl Packet for Report {
    const REQUEST: u16 = 19129;
    const RESPONSE: u16 = 19130;
    type Request = proto::Cs19129;
    type Response = proto::Sc19130;
}

pub fn delete(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19123,
) -> Option<proto::Sc19124> {
    let result = update_lists(ctx, commander, |lists| {
        delete_template(lists, commander.0, request.pos)
    })?;
    Some(proto::Sc19124 { result })
}

pub fn report(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19129,
) -> Option<proto::Sc19130> {
    let result = report_result(&request);
    if result != RESULT_OK {
        return Some(proto::Sc19130 { result });
    }
    ctx.player_state?
        .write(Some(commander.0), |doc| {
            let reports = doc.theme_reports.get_or_insert_with(ThemeReports::default);
            if reports.reports.len() >= MAX_REPORTS {
                reports.reports.remove(0);
            }
            reports.reports.push(ThemeReport {
                target_id: request.target_id,
                target_name: request.target_name,
                theme_id: request.theme_id,
                theme_name: request.theme_name,
                reason: request.reason,
            });
            Ok::<_, ()>(())
        })?
        .ok()?;
    Some(proto::Sc19130 { result })
}

fn report_result(request: &proto::Cs19129) -> i32 {
    if request.target_id > 0
        && !request.theme_id.is_empty()
        && request.theme_id.len() <= MAX_THEME_ID_BYTES
        && !request.target_name.is_empty()
        && request.target_name.len() <= MAX_REPORT_NAME_BYTES
        && !request.theme_name.is_empty()
        && request.theme_name.len() <= MAX_REPORT_NAME_BYTES
        && request.reason > 0
    {
        RESULT_OK
    } else {
        RESULT_FAILED
    }
}

fn update_lists(
    ctx: &Ctx<'_>,
    commander: Commander,
    update: impl FnOnce(&mut ThemeLists) -> i32,
) -> Option<i32> {
    ctx.player_state?
        .write(Some(commander.0), |doc| {
            let mut lists = doc.theme_lists.clone().unwrap_or_default();
            let result = update(&mut lists);
            if result != RESULT_OK {
                return Ok::<_, ()>(result);
            }
            if !lists.valid() {
                return Ok(RESULT_FAILED);
            }
            doc.theme_lists = Some(lists);
            Ok(RESULT_OK)
        })?
        .ok()
}

fn template_id(commander: u32, pos: u32) -> String {
    format!("{commander}{pos}")
}

fn delete_template(lists: &mut ThemeLists, commander: u32, pos: u32) -> i32 {
    if !(1..=MAX_TEMPLATE_POS).contains(&pos) {
        return RESULT_FAILED;
    }
    let id = template_id(commander, pos);
    let Some(bytes) = lists.custom.get(&id) else {
        return RESULT_FAILED;
    };
    let Ok(theme) = proto::Dormtheme::decode(bytes.as_slice()) else {
        return RESULT_FAILED;
    };
    if theme.user_id != commander || theme.pos != pos {
        return RESULT_FAILED;
    }
    lists.custom.remove(&id);
    lists.collected.remove(&id);
    lists.liked.remove(&id);
    RESULT_OK
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn theme(id: &str, owner: u32, pos: u32, upload_time: u32) -> Vec<u8> {
        proto::Dormtheme {
            id: id.to_owned(),
            name: "Room".to_owned(),
            user_id: owner,
            pos,
            upload_time,
            like_count: 3,
            fav_count: 2,
            ..Default::default()
        }
        .encode_to_vec()
    }

    fn lists() -> ThemeLists {
        ThemeLists {
            custom: BTreeMap::from([("71".to_owned(), theme("71", 7, 1, 100))]),
            collected: BTreeMap::from([("71".to_owned(), 100), ("81".to_owned(), 200)]),
            ..Default::default()
        }
    }

    #[test]
    fn deleting_template_removes_owned_template_and_local_collection_reference() {
        let mut value = lists();
        let result = delete_template(&mut value, 7, 1);
        assert_eq!(result, RESULT_OK);
        assert!(!value.custom.contains_key("71"));
        assert!(!value.collected.contains_key("71"));
        assert!(value.collected.contains_key("81"));
    }

    #[test]
    fn valid_theme_report_is_accepted_for_the_client_callback() {
        let request = proto::Cs19129 {
            target_id: 8,
            target_name: "Commander".to_owned(),
            theme_id: "71".to_owned(),
            theme_name: "Room".to_owned(),
            reason: 1,
        };
        assert_eq!(report_result(&request), RESULT_OK);
        assert_eq!(
            report_result(&proto::Cs19129 {
                reason: 0,
                ..request
            }),
            RESULT_FAILED
        );
    }
}

pub mod alternative {
    use crate::{
        network::router::{Commander, Ctx},
        packet::Packet,
        proto,
    };
    use prost::Message;

    const RESULT_OK: i32 = 0;
    const RESULT_FAILED: i32 = 1;
    const RESULT_NOT_FOUND: i32 = 20;
    pub struct Like;
    impl Packet for Like {
        const REQUEST: u16 = 19121;
        const RESPONSE: u16 = 19122;
        type Request = proto::Cs19121;
        type Response = proto::Sc19122;
    }

    pub fn like(
        ctx: &Ctx<'_>,
        commander: Commander,
        request: proto::Cs19121,
    ) -> Option<proto::Sc19122> {
        let result = ctx
            .player_state?
            .write(Some(commander.0), |doc| {
                Ok::<i32, ()>(like_state(doc, &request.theme_id, request.upload_time))
            })
            .and_then(Result::ok)
            .unwrap_or(RESULT_FAILED);
        Some(proto::Sc19122 { result })
    }

    fn like_state(
        doc: &mut crate::player::document::PlayerDocument,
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
        let Ok(mut theme) = proto::Dormtheme::decode(bytes.as_slice()) else {
            return RESULT_NOT_FOUND;
        };
        if theme.upload_time != upload_time {
            return RESULT_NOT_FOUND;
        }
        if lists.liked.contains(theme_id) {
            return RESULT_FAILED;
        }
        theme.like_count = theme.like_count.saturating_add(1);
        lists
            .custom
            .insert(theme_id.to_owned(), theme.encode_to_vec());
        lists.liked.insert(theme_id.to_owned());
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
        fn liking_a_shared_theme_is_once_only_and_keeps_the_count() {
            let mut doc = crate::player::document::PlayerDocument::default();
            let mut lists = crate::backyard::theme_lists::ThemeLists::default();
            lists.custom.insert(
                "other".to_owned(),
                theme("other", 9, 1, 123).encode_to_vec(),
            );
            doc.theme_lists = Some(lists);
            assert_eq!(like_state(&mut doc, "other", 123), RESULT_OK);
            assert_eq!(like_state(&mut doc, "other", 123), RESULT_FAILED);
            let lists = doc.theme_lists.unwrap();
            let saved = proto::Dormtheme::decode(lists.custom["other"].as_slice()).unwrap();
            assert_eq!(saved.like_count, 1);
            assert!(lists.liked.contains("other"));
        }
    }
}
