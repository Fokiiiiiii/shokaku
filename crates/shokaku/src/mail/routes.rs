use crate::network::router::Router;

pub(crate) fn register(router: Router) -> Router {
    router
        .authed::<crate::mail::love_letter_repair::Check, _>(crate::mail::love_letter_repair::check)
        .authed::<crate::mail::love_letter_repair::Repair, _>(
            crate::mail::love_letter_repair::repair,
        )
        .authed::<crate::mail::lists::Inbox, _>(crate::mail::lists::inbox)
        .authed::<crate::mail::lists::Archive, _>(crate::mail::lists::archive)
        .authed::<crate::mail::lists::Titles, _>(crate::mail::lists::titles)
        .authed::<crate::mail::mailbox_processing::Deal, _>(crate::mail::mailbox_processing::deal)
        .authed::<crate::mail::storage::DeleteArchivedMail, _>(
            crate::mail::storage::delete_archived,
        )
        .authed::<crate::mail::storage::ExtendMailStorage, _>(crate::mail::storage::extend_storage)
        .authed::<crate::mail::storage::WithdrawStoredResources, _>(crate::mail::storage::withdraw)
        .authed::<crate::mail::compensation::List, _>(crate::mail::compensation::list_route)
        .authed::<crate::mail::compensation::Claim, _>(crate::mail::compensation::claim_route)
        .authed::<crate::mail::love_letter_reward::Reward, _>(
            crate::mail::love_letter_reward::route,
        )
        .authed::<crate::mail::love_letter_unlock::Unlock, _>(
            crate::mail::love_letter_unlock::route,
        )
        .authed::<crate::mail::love_letter_data::LoveLetterData, _>(
            crate::mail::love_letter_data::route,
        )
        .authed::<crate::mail::love_letter_data::LoveLetterLevelUp, _>(
            crate::mail::love_letter_data::level_up,
        )
        .authed::<crate::mail::love_letter_gifts::RealizeGifts, _>(
            crate::mail::love_letter_gifts::realize,
        )
        .authed::<crate::mail::love_letter_gifts::LetterContent, _>(
            crate::mail::love_letter_gifts::content,
        )
}
