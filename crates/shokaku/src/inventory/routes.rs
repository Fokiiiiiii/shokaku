use crate::network::router::Router;

pub(crate) fn register(router: Router) -> Router {
    router
        .authed::<crate::inventory::item_operations::Compose, _>(
            crate::inventory::item_operations::compose,
        )
        .authed::<crate::inventory::item_operations::Sell, _>(
            crate::inventory::item_operations::sell,
        )
        .authed::<crate::inventory::item_operations::ExchangeRing, _>(
            crate::inventory::item_operations::exchange_ring,
        )
        .authed::<crate::inventory::item_operations::QuickExchangeBlueprint, _>(
            crate::inventory::item_operations::quick_exchange_blueprint,
        )
        .authed::<crate::inventory::item_transform_packets::TransformEquipment, _>(
            crate::inventory::item_transform_packets::transform_equipment,
        )
        .authed::<crate::inventory::item_transform_packets::UseItem, _>(
            crate::inventory::item_transform_packets::use_item,
        )
        .authed_silent::<crate::inventory::item_transform_packets::UseItemNotice, _>(
            crate::inventory::item_transform_packets::use_item_notice,
        )
}
