use crate::network::router::Router;

pub(crate) fn register(router: Router) -> Router {
    let router = crate::fleet::naval_academy::router(router);
    let router = crate::fleet::tactical_lessons::router(router);
    router
        .authed::<crate::fleet::technology_start::StartResearch, _>(
            crate::fleet::technology_start::start,
        )
        .authed::<crate::fleet::technology::Start, _>(crate::fleet::technology::start)
        .authed::<crate::fleet::technology::Finish, _>(crate::fleet::technology::finish)
        .authed::<crate::fleet::technology::Award, _>(crate::fleet::technology::award)
        .authed::<crate::fleet::technology::AwardAll, _>(crate::fleet::technology::award_all)
        .authed::<crate::fleet::technology::SetAttrAddition, _>(
            crate::fleet::technology::set_attr_addition,
        )
        .authed::<crate::fleet::technology_research::FinishResearch, _>(
            crate::fleet::technology_research::finish,
        )
        .authed::<crate::fleet::technology_research::StopResearch, _>(
            crate::fleet::technology_research::stop,
        )
        .authed::<crate::fleet::technology_research::RefreshResearch, _>(
            crate::fleet::technology_research::refresh,
        )
        .authed::<crate::fleet::technology_research::SetResearchFocus, _>(
            crate::fleet::technology_research::set_focus,
        )
        .authed::<crate::fleet::technology_queue_blueprint::SelectCatchupTarget, _>(
            crate::fleet::technology_queue_blueprint::select_catchup_target,
        )
        .authed::<crate::fleet::technology_queue_blueprint::JoinResearchQueue, _>(
            crate::fleet::technology_queue_blueprint::join_research_queue,
        )
        .authed::<crate::fleet::technology_queue_blueprint::FinishResearchQueue, _>(
            crate::fleet::technology_queue_blueprint::finish_research_queue,
        )
        .authed::<crate::fleet::technology_queue_blueprint::StartBlueprintDevelopment, _>(
            crate::fleet::technology_queue_blueprint::start_blueprint_development,
        )
        .authed::<crate::fleet::technology_blueprint_ops::FinishBlueprint, _>(
            crate::fleet::technology_blueprint_ops::finish,
        )
        .authed::<crate::fleet::technology_blueprint_ops::DevelopBlueprint, _>(
            crate::fleet::technology_blueprint_ops::develop,
        )
        .authed::<crate::fleet::technology_blueprint_ops::StopBlueprint, _>(
            crate::fleet::technology_blueprint_ops::stop,
        )
        .authed::<crate::fleet::technology_blueprint_ops::BlueprintCompat, _>(
            crate::fleet::technology_blueprint_ops::compat,
        )
        .authed_with_pushes::<crate::fleet::technology_blueprint_compat::Speedup, _>(
            crate::fleet::technology_blueprint_compat::speedup,
        )
        .authed::<crate::fleet::technology_blueprint_compat::Pursue, _>(
            crate::fleet::technology_blueprint_compat::pursue,
        )
        .authed::<crate::fleet::technology_blueprint_compat::Unlock, _>(
            crate::fleet::technology_blueprint_compat::unlock,
        )
}
