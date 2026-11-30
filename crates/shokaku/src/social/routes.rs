use crate::network::router::{Reply, Router};
use crate::proto::{Sc50002, Sc50004, Sc50012, Sc50110};

pub(crate) fn register(router: Router, gm_enabled: bool) -> Router {
    router
        .authed_with_pushes::<crate::social::survey_packets::Survey, _>(
            crate::social::survey_packets::survey,
        )
        .authed::<crate::social::survey_packets::SurveyState, _>(
            crate::social::survey_packets::survey_state,
        )
        .authed_silent::<crate::social::survey_packets::MainSceneTracking, _>(
            crate::social::survey_packets::tracking,
        )
        .authed::<crate::social::chat_room::ChangeChatRoom, _>(crate::social::chat_room::route)
        .authed::<crate::social::friend_social::Search, _>(move |ctx, commander, request| {
            if gm_enabled
                && match request.r#type {
                    0 => request.keyword.trim().parse::<u32>().ok() == Some(crate::gm::friend::ID),
                    1 => request.keyword.trim() == crate::gm::friend::NAME,
                    _ => false,
                }
            {
                Some(Sc50002 {
                    result: 0,
                    player: Some(crate::gm::friend::profile(crate::gm::command::region(ctx))),
                })
            } else {
                crate::social::friend_social::search(ctx, commander, request)
            }
        })
        .authed::<crate::social::friend_social::SendRequest, _>(move |ctx, commander, request| {
            if gm_enabled && request.id == crate::gm::friend::ID {
                Some(Sc50004 { result: 1 })
            } else {
                crate::social::friend_social::send_request(ctx, commander, request)
            }
        })
        .authed_with_pushes::<crate::social::friend_social::AcceptRequest, _>(
            crate::social::friend_social::accept_request,
        )
        .authed::<crate::social::friend_social::RejectRequest, _>(
            crate::social::friend_social::reject_request,
        )
        .authed_with_pushes::<crate::social::friend_social_extra::Delete, _>(
            move |ctx, commander, request| {
                if gm_enabled && request.id == crate::gm::friend::ID {
                    Some(Sc50012 { result: 9 }.into())
                } else {
                    crate::social::friend_social_extra::delete(ctx, commander, request)
                }
            },
        )
        .authed::<crate::social::friend_social_extra::Candidates, _>(
            crate::social::friend_social_extra::candidates,
        )
        .authed::<crate::social::friend_social_extra::Blacklist, _>(
            crate::social::friend_social_extra::blacklist,
        )
        .authed_silent_with_pushes::<crate::social::chat::PublicMessage, _>(
            crate::social::chat::public_message,
        )
        .authed_with_pushes::<crate::social::chat::FriendMessage, _>(
            move |ctx, commander, request| {
                if gm_enabled && request.id == crate::gm::friend::ID {
                    Some(crate::gm::friend::message(ctx, commander, request))
                } else {
                    crate::social::chat::friend_message(ctx, commander, request).map(Reply::from)
                }
            },
        )
        .authed::<crate::social::chat::RemoveBlacklist, _>(crate::social::chat::remove_blacklist)
        .authed::<crate::social::chat::AddBlacklist, _>(move |ctx, commander, request| {
            if gm_enabled && request.id == crate::gm::friend::ID {
                Some(Sc50110 { result: 9 })
            } else {
                crate::social::chat::add_blacklist(ctx, commander, request)
            }
        })
        .authed::<crate::social::friend_social_extra::BatchProfiles, _>(
            move |ctx, commander, mut request| {
                let gm = gm_enabled && request.user_id_list.contains(&crate::gm::friend::ID);
                if gm {
                    request
                        .user_id_list
                        .retain(|id| *id != crate::gm::friend::ID);
                }
                let mut reply =
                    crate::social::friend_social_extra::batch_profiles(ctx, commander, request)?;
                if gm {
                    reply
                        .user_list
                        .push(crate::gm::friend::friend(crate::gm::command::region(ctx)));
                }
                Some(reply)
            },
        )
        .authed::<crate::social::instagram_skin::Skin, _>(crate::social::instagram_skin::route)
        .authed::<crate::social::instagram_preferences::Favorite, _>(
            crate::social::instagram_preferences::favorite,
        )
        .authed::<crate::social::instagram_preferences::Topic, _>(
            crate::social::instagram_preferences::topic,
        )
        .authed::<crate::social::manga::Read, _>(crate::social::manga::read)
        .authed::<crate::social::manga::Like, _>(crate::social::manga::like)
        .authed::<crate::social::instagram_actions::Action, _>(
            crate::social::instagram_actions::action,
        )
        .authed::<crate::social::instagram_actions::Comment, _>(
            crate::social::instagram_actions::comment,
        )
        .authed::<crate::social::instagram_data::MessageRange, _>(
            crate::social::instagram_data::message_range,
        )
        .authed::<crate::social::instagram_data::ChatData, _>(
            crate::social::instagram_data::chat_data,
        )
        .authed::<crate::social::instagram_data::ChatReply, _>(
            crate::social::instagram_data::chat_reply,
        )
        .authed::<crate::social::instagram_data::ReadTip, _>(
            crate::social::instagram_data::read_tip,
        )
        .authed::<crate::social::instagram_unlock::Unlock, _>(
            crate::social::instagram_unlock::unlock,
        )
}
