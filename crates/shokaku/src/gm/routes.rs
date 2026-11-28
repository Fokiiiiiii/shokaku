use crate::network::router::{Reply, Router};

pub(crate) fn register(router: Router, gm_enabled: bool) -> Router {
    router.authed_with_pushes::<crate::social::survey_packets::GmCommand, _>(
        move |ctx, commander, request| {
            if gm_enabled {
                crate::gm::command::command(ctx, commander, request)
            } else {
                crate::social::survey_packets::gm_command(ctx, commander, request).map(Reply::from)
            }
        },
    )
}
