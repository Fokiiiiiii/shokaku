use crate::network::router::Router;

pub(crate) fn register(router: Router) -> Router {
    router
        .authed::<crate::operations::commission_cancel::Cancel, _>(
            crate::operations::commission_cancel::route,
        )
        .authed::<crate::operations::commission_run::Start, _>(
            crate::operations::commission_run::start,
        )
        .authed::<crate::operations::commission_run::Finish, _>(
            crate::operations::commission_run::finish,
        )
        .authed::<crate::operations::exercise_fleet::Update, _>(
            crate::operations::exercise_fleet::route,
        )
        .authed::<crate::operations::challenge2_packets::Initial, _>(
            crate::operations::challenge2_packets::initial,
        )
        .authed::<crate::operations::challenge2_packets::Info, _>(
            crate::operations::challenge2_packets::info,
        )
        .authed::<crate::operations::challenge2_packets::Settle, _>(
            crate::operations::challenge2_packets::settle,
        )
        .authed::<crate::operations::challenge_requests::ChallengeReset, _>(
            crate::operations::challenge_requests::reset_challenge,
        )
        .authed::<crate::operations::challenge_requests::LimitChallengeInfo, _>(
            crate::operations::challenge_requests::limit_challenge_info,
        )
        .authed::<crate::operations::challenge_requests::LimitChallengeAward, _>(
            crate::operations::challenge_requests::limit_challenge_award,
        )
}
