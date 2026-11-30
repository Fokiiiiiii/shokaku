use crate::network::router::Router;
use crate::network::routes::packet;
use crate::{packet::Packet, proto::*};

packet!(BattleBegin, Cs40001, Sc40002, 40001);
packet!(BattleFinish, Cs40003, Sc40004, 40003);
packet!(DailyQuickBattle, Cs40007, Sc40008, 40007);

pub(crate) fn register(router: Router) -> Router {
    router
        .authed::<crate::chapter::battle_quit::Quit, _>(crate::chapter::battle_quit::route)
        .authed::<BattleBegin, _>(crate::chapter::battle_packets::battle_begin)
        .authed_with_pushes::<BattleFinish, _>(
            crate::chapter::battle_packets::battle_finish_with_tasks,
        )
        .authed::<DailyQuickBattle, _>(crate::chapter::battle_packets::daily_quick_battle)
        .authed::<crate::chapter::remaster_tickets::Claim, _>(
            crate::chapter::remaster_tickets::route,
        )
        .authed::<crate::chapter::drop_ship_history::ChapterDropShips, _>(
            crate::chapter::drop_ship_history::chapter_drop_ships,
        )
        .authed::<crate::chapter::escort_info::EscortInfo, _>(
            crate::chapter::escort_info::escort_info,
        )
        .authed::<crate::chapter::remaster_progress::RemasterActivation, _>(
            crate::chapter::remaster_progress::remaster_activation,
        )
        .authed::<crate::chapter::remaster_progress::RemasterInfo, _>(
            crate::chapter::remaster_progress::remaster_info,
        )
        .authed::<crate::chapter::auto_time::AddTime, _>(crate::chapter::auto_time::route)
        .authed_with_pushes::<crate::chapter::auto::Flush, _>(crate::chapter::auto::flush)
        .authed::<crate::chapter::auto::Start, _>(crate::chapter::auto::start)
        .authed::<crate::chapter::auto::End, _>(crate::chapter::auto::end)
        .authed::<crate::chapter::auto::StartWorld, _>(crate::chapter::auto::start_world)
        .authed::<crate::chapter::elite::RemoveShip, _>(crate::chapter::elite::route)
        .authed::<crate::chapter::campaign::fleet_selection::Tracking, _>(
            crate::chapter::campaign::fleet_selection::tracking,
        )
        .authed::<crate::chapter::campaign::operations::ChapterOp, _>(
            crate::chapter::campaign::operations::operation,
        )
        .authed::<crate::chapter::campaign::engagement::BattleResult, _>(
            crate::chapter::campaign::engagement::battle_result,
        )
        .authed::<crate::chapter::campaign::fleet_selection::UpdateCustomFleet, _>(
            crate::chapter::campaign::fleet_selection::update_custom_fleet,
        )
        .authed_with_pushes::<crate::chapter::remaster_award::Receive, _>(
            crate::chapter::remaster_award::route,
        )
}
