use crate::network::router::Router;

pub(crate) fn register(router: Router) -> Router {
    router
        .authed::<crate::island::social::Access, _>(crate::island::social::access_route)
        .authed::<crate::island::social::Upgrade, _>(crate::island::social::upgrade_route)
        .authed::<crate::island::social::Placement, _>(crate::island::social::placement_route)
        .authed_with_pushes::<crate::island::social::SignIn, _>(
            crate::island::social::sign_in_route,
        )
        .authed::<crate::island::theme_sharing::Invite, _>(crate::island::theme_sharing::invite)
        .authed::<crate::island::theme_sharing::Tags, _>(crate::island::theme_sharing::tags)
        .authed::<crate::island::theme_sharing::SaveTheme, _>(
            crate::island::theme_sharing::save_theme,
        )
        .authed::<crate::island::theme_sharing::DeleteTheme, _>(
            crate::island::theme_sharing::delete_theme,
        )
        .authed::<crate::island::card_chat::Themes, _>(crate::island::card_chat::themes)
        .authed_with_pushes::<crate::island::card_chat::Chat, _>(crate::island::card_chat::chat)
        .authed::<crate::island::card_chat::Card, _>(crate::island::card_chat::card)
        .authed::<crate::island::card_chat::Photo, _>(crate::island::card_chat::photo)
        .authed::<crate::island::card_social::Word, _>(crate::island::card_social::word)
        .authed::<crate::island::card_social::Flags, _>(crate::island::card_social::flags)
        .authed::<crate::island::card_social::Like, _>(crate::island::card_social::like)
        .authed::<crate::island::card_social::Label, _>(crate::island::card_social::label)
        .authed::<crate::island::book::Card, _>(crate::island::book::card)
        .authed::<crate::island::book::Condition, _>(crate::island::book::condition)
        .authed_with_pushes::<crate::island::book::Unlock, _>(|ctx, commander, req| {
            super::buildings::with_pushes(ctx, commander, req, super::book::unlock)
        })
        .authed::<crate::island::book::Points, _>(crate::island::book::points)
        .authed::<crate::island::book_award::Award, _>(crate::island::book_award::award)
        .authed::<crate::island::tasks::Accept, _>(crate::island::tasks::accept)
        .authed::<crate::island::tasks::Trace, _>(crate::island::tasks::trace)
        .authed::<crate::island::tasks::Update, _>(crate::island::tasks::update)
        .authed_with_pushes::<crate::island::tasks::Submit, _>(|ctx, commander, req| {
            super::buildings::with_pushes(ctx, commander, req, super::tasks::submit)
        })
        .authed_with_pushes::<crate::island::batch_task_submission::SubmitAll, _>(
            |ctx, commander, req| {
                super::buildings::with_pushes(
                    ctx,
                    commander,
                    req,
                    super::batch_task_submission::submit_all,
                )
            },
        )
        .authed_with_pushes::<crate::island::achievements::AchievementAward, _>(
            |ctx, commander, req| {
                super::buildings::with_pushes(ctx, commander, req, super::achievements::award)
            },
        )
        .authed_silent::<crate::island::achievements::AchievementUpdate, _>(
            crate::island::achievements::update,
        )
        .authed::<crate::island::fishing_cast::Fishing, _>(crate::island::fishing_cast::fishing)
        .authed::<crate::island::fishing_exchange::Finish, _>(
            crate::island::fishing_exchange::finish,
        )
        .authed::<crate::island::fishing_exchange::Bait, _>(crate::island::fishing_exchange::bait)
        .authed::<crate::island::fishing_exchange::Exchange, _>(
            crate::island::fishing_exchange::exchange,
        )
        .authed::<crate::island::fishing_exchange::Enter, _>(crate::island::fishing_exchange::enter)
        .authed::<crate::island::action_flags_and_invites::Flags, _>(
            crate::island::action_flags_and_invites::flags,
        )
        .authed::<crate::island::action_flags_and_invites::Invite, _>(
            crate::island::action_flags_and_invites::invite,
        )
        .authed::<crate::island::overflow::IslandOverflow, _>(crate::island::overflow::route)
        .authed::<crate::island::name::IslandName, _>(crate::island::name::route)
        .authed::<crate::island::shop::IslandShop, _>(crate::island::shop::route)
        .authed::<crate::island::shop_ops::Convert, _>(crate::island::shop_ops::convert)
        .authed_with_pushes::<crate::island::shop_ops::Buy, _>(crate::island::shop_ops::buy)
        .authed::<crate::island::shop_ops::Refresh, _>(crate::island::shop_ops::refresh)
        .authed::<crate::island::season_sync::SeasonOrOrderSync, _>(
            crate::island::season_sync::season_or_order_sync,
        )
        .authed::<crate::island::warehouse_item_use::UseItem, _>(
            crate::island::warehouse_item_use::use_item,
        )
        .authed::<crate::island::random_task_offers::RefreshTasks, _>(
            crate::island::random_task_offers::refresh_tasks,
        )
        .authed::<crate::island::scene::EnterMap, _>(crate::island::scene::enter_map)
        .authed_push::<crate::island::greeting::Animation, _>(crate::island::greeting::animation)
        .authed::<crate::island::greeting::Award, _>(crate::island::greeting::award)
        .authed_silent_with_pushes::<crate::island::scene::Heartbeat, _>(
            crate::island::scene::heartbeat,
        )
        .authed_silent::<crate::island::scene::Record, _>(crate::island::scene::record)
        .authed::<crate::island::scene::Reconnect, _>(crate::island::scene::reconnect)
        .authed::<crate::island::presence::Exit, _>(crate::island::presence::exit)
        .authed::<crate::island::presence::Queue, _>(crate::island::presence::queue)
        .authed::<crate::island::presence::Control, _>(crate::island::presence::control)
        .authed_silent::<crate::island::presence::Sync, _>(crate::island::presence::sync)
        .authed::<crate::island::delegation::Ticket, _>(crate::island::delegation::ticket)
        .authed::<crate::island::delegation::Refresh, _>(crate::island::delegation::refresh)
        .authed::<crate::island::delegation::Exchange, _>(crate::island::delegation::exchange)
        .authed::<crate::island::delegation::Start, _>(crate::island::delegation::start)
        .authed::<crate::island::production::Finish, _>(crate::island::production::finish)
        .authed_with_pushes::<crate::island::production::Award, _>(|ctx, commander, req| {
            super::buildings::with_pushes(ctx, commander, req, super::production::award)
        })
        .authed::<crate::island::production::Collect, _>(crate::island::production::collect)
        .authed::<crate::island::production::Plant, _>(crate::island::production::plant)
        .authed::<crate::island::wild::Gather, _>(crate::island::wild::gather)
        .authed::<crate::island::wild::GatherSign, _>(crate::island::wild::gather_sign)
        .authed::<crate::island::wild::Collect, _>(crate::island::wild::collect)
        .authed::<crate::island::wild::CollectSign, _>(crate::island::wild::collect_sign)
        .authed::<crate::island::auto_collection::Complete, _>(
            crate::island::auto_collection::complete,
        )
        .authed::<crate::island::auto_collection::Add, _>(crate::island::auto_collection::add)
        .authed::<crate::island::auto_collection::Auto, _>(crate::island::auto_collection::auto)
        .authed::<crate::island::auto_collection::List, _>(crate::island::auto_collection::list)
        .authed::<crate::island::plant_tech::Harvest, _>(crate::island::plant_tech::harvest)
        .authed::<crate::island::plant_tech::Stop, _>(crate::island::plant_tech::stop)
        .authed_with_pushes::<crate::island::plant_tech::Unlock, _>(|ctx, commander, req| {
            super::buildings::with_pushes(ctx, commander, req, super::plant_tech::unlock)
        })
        .authed::<crate::island::plant_tech::Finish, _>(crate::island::plant_tech::finish)
        .authed::<crate::island::order_manage::Load, _>(crate::island::order_manage::load_route)
        .authed::<crate::island::order_manage::Open, _>(crate::island::order_manage::open_route)
        .authed::<crate::island::order_manage::Close, _>(crate::island::order_manage::close_route)
        .authed::<crate::island::order_manage::Ticket, _>(crate::island::order_manage::ticket_route)
        .authed_with_pushes::<crate::island::order_submit::Submit, _>(
            crate::island::order_submit::submit,
        )
        .authed::<crate::island::order_submit::Replace, _>(
            crate::island::order_submit::replace_route,
        )
        .authed::<crate::island::order_submit::SubmitUrgent, _>(
            crate::island::order_submit::submit_urgent_route,
        )
        .authed::<crate::island::order_ops::Ship, _>(crate::island::order_ops::ship)
        .authed::<crate::island::order_ops::Tendency, _>(crate::island::order_ops::tendency)
        .authed::<crate::island::order_ops::Favor, _>(crate::island::order_ops::favor)
        .authed_with_pushes::<crate::island::order_ops::Firm, _>(crate::island::order_ops::firm)
        .authed::<crate::island::trade::Trade, _>(crate::island::trade::trade)
        .authed::<crate::island::trade::Price, _>(crate::island::trade::price)
        .authed::<crate::island::trade::Invite, _>(crate::island::trade::invite)
        .authed::<crate::island::trade::Access, _>(crate::island::trade::access)
        .authed_with_pushes::<crate::island::snapshot::IslandSnapshot, _>(
            crate::island::snapshot::route_with_pushes,
        )
        .authed::<crate::island::ticket_expiry::RemoveExpiredTickets, _>(
            crate::island::ticket_expiry::route,
        )
        .authed::<crate::island::upgrade::IslandUpgrade, _>(crate::island::upgrade::route)
        .authed::<crate::island::prosperity::IslandProsperity, _>(crate::island::prosperity::route)
        .authed::<crate::island::storage::IslandStorage, _>(crate::island::storage::route)
        .authed::<crate::island::season_award::SeasonAward, _>(crate::island::season_award::route)
        .authed::<crate::island::dress::ShipDress, _>(crate::island::dress::ship_dress)
        .authed::<crate::island::dress::SkinColor, _>(crate::island::dress::skin_color)
        .authed::<crate::island::dress::CommanderDress, _>(crate::island::dress::commander_dress)
        .authed::<crate::island::dress::DressColor, _>(crate::island::dress::dress_color)
        .authed::<crate::island::roles::CommanderRead, _>(crate::island::roles::commander_read)
        .authed::<crate::island::roles::RoleRead, _>(crate::island::roles::role_read)
        .authed::<crate::island::roles::Follower, _>(crate::island::roles::follower)
        .authed::<crate::island::ship_care::Attr, _>(crate::island::ship_care::attr)
        .authed::<crate::island::ship_care::Exp, _>(crate::island::ship_care::exp)
        .authed::<crate::island::ship_care::Skill, _>(crate::island::ship_care::skill)
        .authed::<crate::island::ship_care::Gift, _>(crate::island::ship_care::gift)
        .authed::<crate::island::ship_growth::Invite, _>(crate::island::ship_growth::invite)
        .authed::<crate::island::ship_growth::Breakout, _>(crate::island::ship_growth::breakout)
        .authed::<crate::island::ship_growth::Unlock, _>(crate::island::ship_growth::unlock)
}
