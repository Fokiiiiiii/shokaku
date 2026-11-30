use crate::network::router::Router;

pub(crate) fn register(router: Router) -> Router {
    router
        .authed::<crate::backyard::theme_lists::Custom, _>(crate::backyard::theme_lists::custom)
        .authed::<crate::backyard::theme_lists::Collected, _>(
            crate::backyard::theme_lists::collected,
        )
        .authed::<crate::backyard::theme_social::LegacyList, _>(
            crate::backyard::theme_social::legacy_list,
        )
        .authed::<crate::backyard::theme_social::Publish, _>(crate::backyard::theme_social::publish)
        .authed::<crate::backyard::theme_social::Collect, _>(crate::backyard::theme_social::collect)
        .authed::<crate::backyard::theme_lifecycle::alternative::Like, _>(
            crate::backyard::theme_lifecycle::alternative::like,
        )
        .authed::<crate::backyard::theme_lifecycle::Delete, _>(
            crate::backyard::theme_lifecycle::delete,
        )
        .authed::<crate::backyard::public_themes::Theme, _>(crate::backyard::public_themes::theme)
        .authed::<crate::backyard::public_themes::Shop, _>(crate::backyard::public_themes::shop)
        .authed::<crate::backyard::overview::Themes, _>(crate::backyard::overview::themes)
        .authed::<crate::backyard::overview::Visitor, _>(crate::backyard::overview::visitor)
        .authed::<crate::backyard::furniture_shop::BuyFurniture, _>(
            crate::backyard::furniture_shop::buy_furniture,
        )
        .authed::<crate::backyard::ship_experience::ShipExp, _>(
            crate::backyard::ship_experience::ship_exp,
        )
        .authed::<crate::backyard::visit::Visit, _>(crate::backyard::visit::visit)
        .authed::<crate::backyard::oss_credentials::Oss, _>(crate::backyard::oss_credentials::oss)
        .authed::<crate::backyard::theme_template::Save, _>(crate::backyard::theme_template::save)
        .authed::<crate::backyard::theme_social::Unshare, _>(crate::backyard::theme_social::unshare)
        .authed::<crate::backyard::theme_social::Uncollect, _>(
            crate::backyard::theme_social::uncollect,
        )
        .authed::<crate::backyard::theme_lifecycle::Report, _>(
            crate::backyard::theme_lifecycle::report,
        )
        .authed::<crate::backyard::theme_social::PreviewMd5, _>(
            crate::backyard::theme_social::preview_md5,
        )
        .authed::<crate::backyard::dorm_state::AddShip, _>(crate::backyard::dorm_state::add_ship)
        .authed::<crate::backyard::harvest::HarvestIntimacy, _>(
            crate::backyard::harvest::harvest_intimacy,
        )
        .authed::<crate::backyard::harvest::HarvestMoney, _>(
            crate::backyard::harvest::harvest_money,
        )
        .authed::<crate::backyard::dorm_state::Rename, _>(crate::backyard::dorm_state::rename)
        .authed::<crate::backyard::pop::PopEvents, _>(crate::backyard::pop::route)
        .authed_with_pushes::<crate::backyard::layout::RemoveShip, _>(
            crate::backyard::layout::remove_ship,
        )
        .authed_silent_with_pushes::<crate::backyard::layout::PutFurniture, _>(
            crate::backyard::layout::put_furniture,
        )
        .authed::<crate::backyard::layout::SaveTheme, _>(crate::backyard::layout::save_theme)
        .authed::<crate::backyard::layout::DeleteTheme, _>(crate::backyard::layout::delete_theme)
}
