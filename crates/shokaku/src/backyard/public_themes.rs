use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto,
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
    let theme = ctx.player_state?.read(Some(commander.0), |doc| {
        doc.theme_lists.as_ref().and_then(|lists| {
            lists
                .custom
                .get(&request.theme_id)
                .and_then(|bytes| prost::Message::decode(bytes.as_slice()).ok())
        })
    })?;
    match theme {
        Some(theme) => Some(proto::Sc19114 {
            result: RESULT_OK,
            theme,
            has_fav: false,
            has_like: false,
        }),
        None => Some(missing_theme(RESULT_NOT_FOUND)),
    }
}

pub fn shop(
    _ctx: &Ctx<'_>,
    _commander: Commander,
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
    Some(proto::Sc19118 {
        result: if valid { RESULT_OK } else { RESULT_FAILED },
        theme_id_list: Vec::new(),
    })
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
