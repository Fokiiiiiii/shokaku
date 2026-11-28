use crate::network::router::Router;

pub(crate) fn register(router: Router) -> Router {
    router
        .authed::<crate::equipment::revert::Revert, _>(crate::equipment::revert::route)
        .authed::<crate::equipment::compose::Compose, _>(crate::equipment::compose::route)
        .authed::<crate::equipment::destroy::Destroy, _>(crate::equipment::destroy::route)
        .authed::<crate::equipment::upgrade::Upgrade, _>(crate::equipment::upgrade::route)
        .authed::<crate::equipment::spweapon::Equip, _>(crate::equipment::spweapon::equip)
        .authed::<crate::equipment::spweapon::Upgrade, _>(crate::equipment::spweapon::upgrade)
        .authed::<crate::equipment::spweapon::Reforge, _>(crate::equipment::spweapon::reforge)
        .authed::<crate::equipment::spweapon::ConfirmReforge, _>(
            crate::equipment::spweapon::confirm,
        )
        .authed::<crate::equipment::spweapon::Craft, _>(crate::equipment::spweapon::craft)
}
