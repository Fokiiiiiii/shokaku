use crate::network::router::Router;

pub(crate) fn register(router: Router) -> Router {
    router
        .authed::<crate::login::account_creation::Create, _>(crate::login::account_creation::route)
        .authed::<crate::login::secondary_password::KeyGroup, _>(
            crate::login::secondary_password::key_group,
        )
        .authed::<crate::login::secondary_password::EmojiInfo, _>(
            crate::login::secondary_password::emoji_info,
        )
        .authed::<crate::login::secondary_password::Fetch, _>(
            crate::login::secondary_password::fetch,
        )
        .authed::<crate::login::secondary_password::Set, _>(crate::login::secondary_password::set)
        .authed::<crate::login::secondary_password::Settings, _>(
            crate::login::secondary_password::settings,
        )
        .authed::<crate::login::secondary_password::Confirm, _>(
            crate::login::secondary_password::confirm,
        )
        .authed::<crate::login::reflux::Data, _>(crate::login::reflux::data)
        .authed::<crate::login::reflux::Sign, _>(crate::login::reflux::sign)
        .authed::<crate::login::reflux::PointAward, _>(crate::login::reflux::point_award)
}
