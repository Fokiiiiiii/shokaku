use crate::network::router::Router;

pub(crate) fn register(router: Router) -> Router {
    let router = router
        .authed::<crate::minigame::playroom::RoomList, _>(crate::minigame::playroom::room_list)
        .authed::<crate::minigame::playroom::RoomInfo, _>(crate::minigame::playroom::room_info)
        .authed::<crate::minigame::playroom::CreateRoom, _>(crate::minigame::playroom::create_room)
        .authed::<crate::minigame::playroom::JoinRoom, _>(crate::minigame::playroom::join_room)
        .authed::<crate::minigame::playroom::SwitchViewer, _>(
            crate::minigame::playroom::switch_viewer,
        )
        .authed::<crate::minigame::playroom::ExitRoom, _>(crate::minigame::playroom::exit_room)
        .authed::<crate::minigame::playroom::Kick, _>(crate::minigame::playroom::kick)
        .authed::<crate::minigame::playroom::Ready, _>(crate::minigame::playroom::ready)
        .authed_with_pushes::<crate::minigame::playroom_actions::StartGame, _>(
            crate::minigame::playroom_actions::start_game,
        )
        .authed_with_pushes::<crate::minigame::playroom_actions::MatchReady, _>(
            crate::minigame::playroom_actions::match_ready,
        )
        .authed::<crate::minigame::playroom_actions::Invite, _>(
            crate::minigame::playroom_actions::invite,
        )
        .authed_with_pushes::<crate::minigame::playroom_actions::SendChat, _>(
            crate::minigame::playroom_actions::send_chat,
        )
        .authed::<crate::minigame::playroom_extended::Rank, _>(
            crate::minigame::playroom_extended::rank,
        )
        .authed_with_pushes::<crate::minigame::playroom_extended::SceneLoad, _>(
            crate::minigame::playroom_extended::scene_load,
        )
        .authed::<crate::minigame::playroom_extended::ChangeViewDress, _>(
            crate::minigame::playroom_extended::change_view_dress,
        )
        .authed_with_pushes::<crate::minigame::playroom_extended::CheaterSolo, _>(
            crate::minigame::playroom_extended::cheater_solo,
        )
        .authed::<crate::minigame::playroom_extended::CheaterEndSolo, _>(
            crate::minigame::playroom_extended::cheater_end_solo,
        )
        .authed_with_pushes::<crate::minigame::playroom_extended::CheaterOperate, _>(
            crate::minigame::playroom_extended::cheater_operate,
        )
        .authed::<crate::minigame::playroom_extended::CheaterReconnect, _>(
            crate::minigame::playroom_extended::cheater_reconnect,
        )
        .authed_with_pushes::<crate::minigame::playroom_extended::CheaterCancelDelegate, _>(
            crate::minigame::playroom_extended::cheater_cancel_delegate,
        )
        .authed_with_pushes::<crate::minigame::auctiongame_packets::SelectEvent, _>(
            crate::minigame::auctiongame_packets::select_event,
        )
        .authed_with_pushes::<crate::minigame::auctiongame_packets::Bid, _>(
            crate::minigame::auctiongame_packets::bid,
        )
        .authed::<crate::minigame::auctiongame_economy::PreorderBox, _>(
            crate::minigame::auctiongame_economy::preorder_box,
        )
        .authed::<crate::minigame::auctiongame_economy::OpenBox, _>(
            crate::minigame::auctiongame_economy::open_box,
        )
        .authed::<crate::minigame::auctiongame_economy::ShowMatchWarning, _>(
            crate::minigame::auctiongame_economy::show_match_warning,
        )
        .authed::<crate::minigame::auctiongame_economy::GetRelief, _>(
            crate::minigame::auctiongame_economy::get_relief,
        )
        .authed_with_pushes::<crate::minigame::auctiongame_social::Forfeit, _>(
            crate::minigame::auctiongame_social::forfeit,
        )
        .authed_with_pushes::<crate::minigame::auctiongame_social::Emoji, _>(
            crate::minigame::auctiongame_social::emoji,
        )
        .authed::<crate::minigame::auctiongame_social::SwitchEmoji, _>(
            crate::minigame::auctiongame_social::switch_emoji,
        )
        .authed_with_pushes::<crate::minigame::auctiongame_social::QuickMatch, _>(
            crate::minigame::auctiongame_social::quick_match,
        )
        .authed::<crate::minigame::auctiongame_status::MatchingReconnect, _>(
            crate::minigame::auctiongame_status::matching_reconnect,
        )
        .authed::<crate::minigame::auctiongame_status::Init, _>(
            crate::minigame::auctiongame_status::init,
        );
    let router = crate::minigame::arcade::router(router);
    let router = crate::minigame::rank::router(router);
    let router = crate::minigame::game_room_coin::router(router);
    let router = crate::minigame::shop::router(router);
    router.authed::<crate::minigame::game_room_settlement::Settlement, _>(
        crate::minigame::game_room_settlement::route,
    )
}
