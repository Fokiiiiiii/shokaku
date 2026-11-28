use super::theme_lists::ThemeLists;
use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
};
use prost::Message;
use std::{
    cmp::Reverse,
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
};

const RESULT_OK: i32 = 0;
const RESULT_FAILED: i32 = 1;
const RESULT_NOT_FOUND: i32 = 20;
const SHOP_TYPE_OLDEST: i32 = 1;
const SHOP_TYPE_NEWEST: i32 = 2;
const SHOP_TYPE_HOTTEST: i32 = 3;
const SHOP_TYPE_COLDEST: i32 = 4;
const SHOP_TYPE_RANDOM: i32 = 5;
const SHOP_PAGE_SIZE: i32 = 6;
const MAX_SHOP_PAGE: i32 = 10;

pub struct Theme;
impl Packet for Theme {
    const REQUEST: u16 = 19113;
    const RESPONSE: u16 = 19114;
    type Request = proto::Cs19113;
    type Response = proto::Sc19114;
}

pub struct Shop;
impl Packet for Shop {
    const REQUEST: u16 = 19117;
    const RESPONSE: u16 = 19118;
    type Request = proto::Cs19117;
    type Response = proto::Sc19118;
}

pub fn theme(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19113,
) -> Option<proto::Sc19114> {
    if request.theme_id.is_empty() || request.theme_id.len() > 128 {
        return Some(missing_theme(RESULT_FAILED));
    }
    ctx.player_state?.read(Some(commander.0), |doc| {
        doc.theme_lists
            .as_ref()
            .map(|lists| theme_detail(lists, &request.theme_id))
            .unwrap_or_else(|| missing_theme(RESULT_NOT_FOUND))
    })
}

pub fn shop(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: proto::Cs19117,
) -> Option<proto::Sc19118> {
    let valid = matches!(
        request.typ,
        SHOP_TYPE_OLDEST
            | SHOP_TYPE_NEWEST
            | SHOP_TYPE_HOTTEST
            | SHOP_TYPE_COLDEST
            | SHOP_TYPE_RANDOM
    ) && (1..=MAX_SHOP_PAGE).contains(&request.page)
        && (1..=SHOP_PAGE_SIZE).contains(&request.num);
    if !valid {
        return Some(proto::Sc19118 {
            result: RESULT_FAILED,
            theme_id_list: Vec::new(),
        });
    }
    let theme_id_list = if let Some(state) = ctx.player_state {
        state.read(Some(commander.0), |doc| {
            doc.theme_lists
                .as_ref()
                .map(|lists| shop_page(lists, &request, ctx.clock.unix_seconds() / 86_400))
                .unwrap_or_default()
        })?
    } else {
        Vec::new()
    };
    Some(proto::Sc19118 {
        result: RESULT_OK,
        theme_id_list,
    })
}

fn published_theme(bytes: &[u8]) -> Option<proto::Dormtheme> {
    proto::Dormtheme::decode(bytes)
        .ok()
        .filter(|theme| theme.upload_time > 0)
}

fn theme_detail(lists: &ThemeLists, id: &str) -> proto::Sc19114 {
    let Some(theme) = lists
        .custom
        .get(id)
        .and_then(|bytes| published_theme(bytes))
    else {
        return missing_theme(RESULT_NOT_FOUND);
    };
    proto::Sc19114 {
        result: RESULT_OK,
        has_fav: lists.collected.get(id) == Some(&theme.upload_time),
        has_like: lists.liked.contains(id),
        theme,
    }
}

fn shop_page(lists: &ThemeLists, request: &proto::Cs19117, day: u32) -> Vec<String> {
    let mut themes: Vec<_> = lists
        .custom
        .values()
        .filter_map(|bytes| published_theme(bytes))
        .collect();
    match request.typ {
        SHOP_TYPE_OLDEST => themes.sort_by_key(|theme| theme.upload_time),
        SHOP_TYPE_NEWEST => themes.sort_by_key(|theme| Reverse(theme.upload_time)),
        SHOP_TYPE_HOTTEST => themes.sort_by_key(|theme| Reverse(theme.like_count)),
        SHOP_TYPE_COLDEST => themes.sort_by_key(|theme| theme.like_count),
        SHOP_TYPE_RANDOM => themes.sort_by_cached_key(|theme| {
            let mut hash = DefaultHasher::new();
            (day, &theme.id).hash(&mut hash);
            hash.finish()
        }),
        _ => unreachable!(),
    }
    themes
        .into_iter()
        .skip(((request.page - 1) * request.num) as usize)
        .take(request.num as usize)
        .map(|theme| theme.id)
        .collect()
}

fn missing_theme(result: i32) -> proto::Sc19114 {
    proto::Sc19114 {
        result,
        theme: proto::Dormtheme::default(),
        has_fav: false,
        has_like: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_pages_and_search_exclude_drafts_and_restore_reactions() {
        let mut lists = ThemeLists::default();
        for (id, upload_time) in [("new", 2), ("old", 1), ("draft", 0)] {
            lists.custom.insert(
                id.into(),
                proto::Dormtheme {
                    id: id.into(),
                    upload_time,
                    ..Default::default()
                }
                .encode_to_vec(),
            );
        }
        lists.collected.insert("new".into(), 2);
        lists.liked.insert("new".into());
        let mut request = proto::Cs19117 {
            typ: SHOP_TYPE_NEWEST,
            page: 1,
            num: 1,
        };
        assert_eq!(shop_page(&lists, &request, 0), ["new"]);
        request.page = 2;
        assert_eq!(shop_page(&lists, &request, 0), ["old"]);
        request.page = 3;
        assert!(shop_page(&lists, &request, 0).is_empty());
        assert_eq!(theme_detail(&lists, "draft").result, RESULT_NOT_FOUND);
        let detail = theme_detail(&lists, "new");
        assert_eq!(detail.result, RESULT_OK);
        assert!(detail.has_fav && detail.has_like);
        assert!(!theme_detail(&lists, "old").has_fav);
        assert!(!theme_detail(&lists, "old").has_like);
    }

    #[test]
    fn shop_page_matches_client_request_and_returns_no_unpublished_themes() {
        let response = shop(
            &Ctx {
                player_state: None,
                grant: None,
                snapshot: None,
                gamedata: None,
                clock: &crate::network::router::FixedClock(1),
            },
            Commander(1),
            proto::Cs19117 {
                typ: SHOP_TYPE_NEWEST,
                page: 1,
                num: SHOP_PAGE_SIZE,
            },
        )
        .unwrap();
        assert_eq!(response.result, RESULT_OK);
        assert!(response.theme_id_list.is_empty());
    }

    #[test]
    fn shop_rejects_invalid_sort_and_page_values() {
        for request in [
            proto::Cs19117 {
                typ: 0,
                page: 1,
                num: 6,
            },
            proto::Cs19117 {
                typ: 1,
                page: 0,
                num: 6,
            },
            proto::Cs19117 {
                typ: 1,
                page: 1,
                num: 7,
            },
        ] {
            let response = shop(
                &Ctx {
                    player_state: None,
                    grant: None,
                    snapshot: None,
                    gamedata: None,
                    clock: &crate::network::router::FixedClock(1),
                },
                Commander(1),
                request,
            )
            .unwrap();
            assert_eq!(response.result, RESULT_FAILED);
        }
    }
}
