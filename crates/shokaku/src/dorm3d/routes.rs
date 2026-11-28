use crate::network::router::Router;

pub(crate) fn register(router: Router) -> Router {
    router
        .authed_with_pushes::<crate::dorm3d::events::Events, _>(crate::dorm3d::events::route)
        .authed::<crate::dorm3d::ins_mark::Mark, _>(crate::dorm3d::ins_mark::route)
        .authed::<crate::dorm3d::chat_background::Background, _>(
            crate::dorm3d::chat_background::route,
        )
        .authed::<crate::dorm3d::select::SelectDorm3dEnter, _>(crate::dorm3d::select::route)
        .authed::<crate::dorm3d::ops::Invite, _>(crate::dorm3d::ops::invite)
        .authed::<crate::dorm3d::ops::SetCall, _>(crate::dorm3d::ops::set_call)
        .authed::<crate::dorm3d::ops::Discuss, _>(crate::dorm3d::ops::discuss)
        .authed::<crate::dorm3d::ops::HiddenParts, _>(crate::dorm3d::ops::hidden_parts)
        .authed_with_pushes::<crate::dorm3d::actions::RoomUnlock, _>(
            crate::dorm3d::actions::room_unlock,
        )
        .authed_with_pushes::<crate::dorm3d::actions::TriggerFavor, _>(
            crate::dorm3d::actions::trigger_favor,
        )
        .authed_with_pushes::<crate::dorm3d::actions::LevelUp, _>(crate::dorm3d::actions::level_up)
        .authed::<crate::dorm3d::actions::ReplaceFurniture, _>(
            crate::dorm3d::actions::replace_furniture,
        )
        .authed_with_pushes::<crate::dorm3d::actions::GiveGift, _>(
            crate::dorm3d::actions::give_gift,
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
