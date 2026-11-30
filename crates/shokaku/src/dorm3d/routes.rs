use crate::network::router::Router;

pub(crate) fn register(router: Router) -> Router {
    router
        .authed_with_pushes::<crate::dorm3d::events::Events, _>(crate::dorm3d::events::route)
        .authed::<crate::dorm3d::ins_mark::Mark, _>(crate::dorm3d::ins_mark::route)
        .authed::<crate::dorm3d::chat_background::Background, _>(
            crate::dorm3d::chat_background::route,
        )
        .authed::<crate::dorm3d::select::SelectDorm3dEnter, _>(crate::dorm3d::select::route)
        .authed::<crate::dorm3d::guest_interactions::Invite, _>(
            crate::dorm3d::guest_interactions::invite,
        )
        .authed::<crate::dorm3d::guest_interactions::SetCall, _>(
            crate::dorm3d::guest_interactions::set_call,
        )
        .authed::<crate::dorm3d::guest_interactions::Discuss, _>(
            crate::dorm3d::guest_interactions::discuss,
        )
        .authed::<crate::dorm3d::guest_interactions::HiddenParts, _>(
            crate::dorm3d::guest_interactions::hidden_parts,
        )
        .authed_with_pushes::<crate::dorm3d::room_and_favor_progress::RoomUnlock, _>(
            crate::dorm3d::room_and_favor_progress::room_unlock,
        )
        .authed_with_pushes::<crate::dorm3d::room_and_favor_progress::TriggerFavor, _>(
            crate::dorm3d::room_and_favor_progress::trigger_favor,
        )
        .authed_with_pushes::<crate::dorm3d::room_and_favor_progress::LevelUp, _>(
            crate::dorm3d::room_and_favor_progress::level_up,
        )
        .authed::<crate::dorm3d::room_and_favor_progress::ReplaceFurniture, _>(
            crate::dorm3d::room_and_favor_progress::replace_furniture,
        )
        .authed_with_pushes::<crate::dorm3d::room_and_favor_progress::GiveGift, _>(
            crate::dorm3d::room_and_favor_progress::give_gift,
        )
        .authed_with_pushes::<crate::dorm3d::collection::Collection, _>(
            crate::dorm3d::collection::route,
        )
        .authed::<crate::dorm3d::dialogue::Talk, _>(crate::dorm3d::dialogue::talk)
        .authed::<crate::dorm3d::settings::ChangeSkin, _>(crate::dorm3d::settings::change_skin)
        .authed::<crate::dorm3d::settings::SetCare, _>(crate::dorm3d::settings::set_care)
        .authed::<crate::dorm3d::settings::SetTopic, _>(crate::dorm3d::settings::set_topic)
        .authed_with_pushes::<crate::dorm3d::settings::RecordVisit, _>(
            crate::dorm3d::settings::record_visit,
        )
}
