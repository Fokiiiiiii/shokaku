use crate::network::router::Router;

pub(crate) fn register(router: Router) -> Router {
    router
        .authed::<crate::shop::street::ShopStreet, _>(crate::shop::street::route)
        .authed::<crate::shop::charge_list::ChargeList, _>(crate::shop::charge_list::route)
        .authed::<crate::shop::protocols::Requisition, _>(crate::shop::protocols::requisition)
        .authed::<crate::shop::protocols::SkinPreview, _>(crate::shop::protocols::skin_preview)
        .authed_with_pushes::<crate::shop::charge::Charge, _>(crate::shop::charge::charge)
        .authed::<crate::shop::charge::Confirm, _>(crate::shop::charge::confirm)
        .authed::<crate::shop::charge::ClickMingShi, _>(crate::shop::charge::click_ming_shi)
        .authed_with_pushes::<crate::shop::charge::ExchangeCode, _>(
            crate::shop::charge::exchange_code,
        )
        .authed_silent::<crate::shop::charge::ChargeFailed, _>(crate::shop::charge::charge_failed)
        .authed_with_pushes::<crate::shop::charge::RefundCharge, _>(
            crate::shop::charge::refund_charge,
        )
        .authed::<crate::shop::charge::ChangeCgPainting, _>(crate::shop::charge::change_cg_painting)
        .authed::<crate::shop::arena::MilitaryShop, _>(crate::shop::arena::route)
        .authed::<crate::shop::medal_catalog::MedalShop, _>(
            crate::shop::protocols::medal_shop_response,
        )
        .authed_with_pushes::<crate::shop::protocols::MedalPurchase, _>(
            crate::shop::protocols::medal_purchase,
        )
        .authed::<crate::shop::arena_refresh::Refresh, _>(crate::shop::arena_refresh::route)
        .authed_with_pushes::<crate::shop::normal::Purchase, _>(crate::shop::normal::purchase)
        .authed_with_pushes::<crate::shop::month_shop::ActivityPurchase, _>(
            crate::shop::month_shop::activity_purchase,
        )
        .authed::<crate::shop::refund_info::RefundInfo, _>(crate::shop::refund_info::route)
}
