use crate::network::router::Router;

pub(crate) fn register(router: Router) -> Router {
    router
        .authed::<crate::guild::creation::CreateGuild, _>(crate::guild::creation::create)
        .authed::<crate::guild::application_inbox::GuildRequests, _>(
            crate::guild::application_inbox::requests,
        )
        .authed::<crate::guild::search_shop::Search, _>(crate::guild::search_shop::search)
        .authed::<crate::guild::search_shop::GetShop, _>(crate::guild::search_shop::get_shop)
        .authed_with_pushes::<crate::guild::search_shop::BuyShop, _>(
            crate::guild::search_shop::buy_shop,
        )
        .authed::<crate::guild::member_packets::Apply, _>(crate::guild::member_packets::apply)
        .authed::<crate::guild::member_packets::SetDuty, _>(crate::guild::member_packets::set_duty)
        .authed::<crate::guild::member_packets::Fire, _>(crate::guild::member_packets::fire)
        .authed::<crate::guild::member_packets::Impeach, _>(crate::guild::member_packets::impeach)
        .authed::<crate::guild::member_lifecycle::Quit, _>(crate::guild::member_lifecycle::quit)
        .authed_with_pushes::<crate::guild::member_lifecycle::AcceptRequest, _>(
            crate::guild::member_lifecycle::accept_request,
        )
        .authed::<crate::guild::member_lifecycle::RejectRequest, _>(
            crate::guild::member_lifecycle::reject_request,
        )
        .authed::<crate::guild::member_lifecycle::GuildList, _>(
            crate::guild::member_lifecycle::guild_list,
        )
        .authed::<crate::guild::dissolution::DissolveGuild, _>(crate::guild::dissolution::dissolve)
        .authed::<crate::guild::contribution_ranking::GuildRank, _>(
            crate::guild::contribution_ranking::rank,
        )
        .authed_with_pushes::<crate::guild::modify::ModifyGuild, _>(crate::guild::modify::route)
        .authed::<crate::guild::chat::SendGuildChat, _>(crate::guild::chat::send)
        .authed::<crate::guild::chat::GuildChatList, _>(crate::guild::chat::list)
        .authed::<crate::guild::public::PublicGuildTechnology, _>(crate::guild::public::route)
        .authed::<crate::guild::public_user::PublicGuildUserInfo, _>(
            crate::guild::public_user::route,
        )
        .authed::<crate::guild::requests::Inform, _>(crate::guild::requests::inform)
        .authed::<crate::guild::requests::ThemeAuthor, _>(crate::guild::requests::theme_author)
        .authed::<crate::guild::requests::ActivateOperation, _>(
            crate::guild::requests::activate_operation,
        )
        .authed::<crate::guild::requests::AssaultFleet, _>(crate::guild::requests::assault_fleet)
        .authed::<crate::guild::requests::ActivationEvent, _>(
            crate::guild::requests::activation_event,
        )
        .authed::<crate::guild::requests::JoinMission, _>(crate::guild::requests::join_mission)
        .authed::<crate::guild::requests::MyAssaultFleet, _>(
            crate::guild::requests::my_assault_fleet,
        )
        .authed::<crate::guild::requests::GetAssaultFleet, _>(
            crate::guild::requests::get_assault_fleet,
        )
        .authed::<crate::guild::event_queries::RefreshMission, _>(
            crate::guild::event_queries::refresh_mission,
        )
        .authed::<crate::guild::event_queries::UpdateNodeAnimation, _>(
            crate::guild::event_queries::update_node_animation,
        )
        .authed::<crate::guild::event_queries::BossInfo, _>(crate::guild::event_queries::boss_info)
        .authed::<crate::guild::event_queries::BossRank, _>(crate::guild::event_queries::boss_rank)
        .authed::<crate::guild::boss_reports::BossFleets, _>(
            crate::guild::boss_reports::boss_fleets,
        )
        .authed::<crate::guild::boss_reports::OperationState, _>(
            crate::guild::boss_reports::operation_state,
        )
        .authed::<crate::guild::boss_reports::Reports, _>(crate::guild::boss_reports::reports)
        .authed::<crate::guild::boss_reports::SubmitReports, _>(
            crate::guild::boss_reports::submit_reports,
        )
        .authed::<crate::guild::assault_recommendations::JoinEvent, _>(
            crate::guild::assault_recommendations::join_event,
        )
        .authed::<crate::guild::assault_recommendations::RecommendShip, _>(
            crate::guild::assault_recommendations::recommend_ship,
        )
        .authed::<crate::guild::assault_recommendations::RefreshRecommendations, _>(
            crate::guild::assault_recommendations::refresh_recommendations,
        )
        .authed::<crate::guild::assault_recommendations::ReportRank, _>(
            crate::guild::assault_recommendations::report_rank,
        )
        .authed_with_pushes::<crate::guild::logistics::Donate, _>(crate::guild::logistics::donate)
        .authed_with_pushes::<crate::guild::logistics::BuySupply, _>(
            crate::guild::logistics::buy_supply,
        )
        .authed::<crate::guild::logistics::GetSupplyAward, _>(
            crate::guild::logistics::get_supply_award,
        )
        .authed::<crate::guild::logistics::CapitalLog, _>(crate::guild::logistics::capital_log)
        .authed::<crate::guild::capital::GuildCapital, _>(crate::guild::capital::capital)
        .authed_with_pushes::<crate::guild::weekly_technology::SelectWeeklyTask, _>(
            crate::guild::weekly_technology::select_weekly_task,
        )
        .authed::<crate::guild::weekly_technology::UpgradeTechnology, _>(
            crate::guild::weekly_technology::upgrade_technology,
        )
        .authed_with_pushes::<crate::guild::weekly_technology::StartTechnologyGroup, _>(
            crate::guild::weekly_technology::start_technology_group,
        )
        .authed::<crate::guild::weekly_technology::CancelTechnology, _>(
            crate::guild::weekly_technology::cancel_technology,
        )
        .authed::<crate::guild::weekly_technology::WeeklyTaskProgress, _>(
            crate::guild::weekly_technology::weekly_task_progress,
        )
}
