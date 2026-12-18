use crate::network::router::Router;

pub(crate) fn register(router: Router, gm_enabled: bool) -> Router {
    router
        .authed::<crate::world::state::WorldState, _>(crate::world::state::route)
        .authed::<crate::world::boss::WorldBoss, _>(crate::world::boss::route)
        .authed::<crate::world::boss::OtherBosses, _>(crate::world::boss::other_bosses)
        .authed::<crate::world::boss::DamageRank, _>(crate::world::boss::damage_rank)
        .authed::<crate::world::boss::Support, _>(crate::world::boss::support)
        .authed::<crate::world::boss::SubmitAward, _>(crate::world::boss::submit_award)
        .authed::<crate::world::boss::Overtime, _>(crate::world::boss::overtime)
        .authed::<crate::world::boss::CheckState, _>(crate::world::boss::check_state)
        .authed::<crate::world::boss::CacheHp, _>(crate::world::boss::cache_hp)
        .authed::<crate::world::boss::SwitchArchives, _>(crate::world::boss::switch_archives)
        .authed::<crate::world::boss_activation_and_auto_battle::OtherFormation, _>(
            crate::world::boss_activation_and_auto_battle::other_formation,
        )
        .authed::<crate::world::boss_activation_and_auto_battle::Activate, _>(
            crate::world::boss_activation_and_auto_battle::activate,
        )
        .authed::<crate::world::boss_activation_and_auto_battle::AutoBattle, _>(
            crate::world::boss_activation_and_auto_battle::auto_battle,
        )
        .authed::<crate::world::boss_activation_and_auto_battle::StopAutoBattle, _>(
            crate::world::boss_activation_and_auto_battle::stop_auto_battle,
        )
        .authed::<crate::world::economy::WorldItemUse, _>(crate::world::economy::use_item)
        .authed::<crate::world::economy::WorldPortRequest, _>(crate::world::economy::port_request)
        .authed::<crate::world::economy::WorldPortShopping, _>(crate::world::economy::shopping)
        .authed::<crate::world::economy::WorldPortBatchShopping, _>(
            crate::world::economy::batch_shopping,
        )
        .authed_silent::<crate::world::economy::WorldFleetChange, _>(
            crate::world::economy::fleet_change,
        )
        .authed::<crate::world::port_tasks::WorldShipRepair, _>(crate::world::port_tasks::repair)
        .authed::<crate::world::port_tasks::WorldFleetRedeploy, _>(
            crate::world::port_tasks::redeploy,
        )
        .authed::<crate::world::port_tasks::WorldDailyTasks, _>(
            crate::world::port_tasks::daily_tasks,
        )
        .authed::<crate::world::port_tasks::WorldTriggerDailyTasks, _>(
            crate::world::port_tasks::trigger_daily_tasks,
        )
        .authed::<crate::world::state::WorldActivate, _>(crate::world::state::activate)
        .authed_with_pushes::<crate::world::state::WorldMapOp, _>(move |ctx, commander, request| {
            crate::world::state::map_op(ctx, commander, request, gm_enabled)
        })
        .authed::<crate::world::state::WorldMapReq, _>(crate::world::state::map_request)
        .authed::<crate::world::state::WorldStaminaExchange, _>(
            crate::world::state::stamina_exchange,
        )
        .authed::<crate::world::tasks::WorldEvent, _>(crate::world::tasks::event)
        .authed::<crate::world::tasks::WorldKill, _>(crate::world::tasks::kill)
        .authed_with_pushes::<crate::world::tasks::WorldTriggerTask, _>(
            crate::world::tasks::trigger,
        )
        .authed::<crate::world::tasks::WorldSubmitTask, _>(crate::world::tasks::submit)
        .authed::<crate::world::meta::WorldBossType, _>(crate::world::meta::boss_type)
        .authed::<crate::world::meta::WorldAchieve, _>(crate::world::meta::achieve)
        .authed::<crate::world::meta::MetaPointData, _>(crate::world::meta::meta_point_data)
        .authed_with_pushes::<crate::world::meta::MetaPointAward, _>(
            crate::world::meta::meta_point_award,
        )
}
