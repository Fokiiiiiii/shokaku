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
        .authed::<crate::chapter::queries::ChapterDropShips, _>(
            crate::chapter::queries::chapter_drop_ships,
        )
        .authed::<crate::chapter::queries::EscortInfo, _>(crate::chapter::queries::escort_info)
        .authed::<crate::chapter::queries::RemasterActivation, _>(
            crate::chapter::queries::remaster_activation,
        )
        .authed::<crate::chapter::queries::RemasterInfo, _>(crate::chapter::queries::remaster_info)
        .authed::<crate::chapter::auto_time::AddTime, _>(crate::chapter::auto_time::route)
        .authed_with_pushes::<crate::chapter::auto::Flush, _>(crate::chapter::auto::flush)
        .authed::<crate::chapter::auto::Start, _>(crate::chapter::auto::start)
        .authed::<crate::chapter::auto::End, _>(crate::chapter::auto::end)
        .authed::<crate::chapter::auto::StartWorld, _>(crate::chapter::auto::start_world)
        .authed::<crate::chapter::elite::RemoveShip, _>(crate::chapter::elite::route)
        .authed::<crate::chapter::packets::Tracking, _>(crate::chapter::packets::tracking)
        .authed::<crate::chapter::packets::ChapterOp, _>(crate::chapter::packets::operation)
        .authed::<crate::chapter::packets::BattleResult, _>(crate::chapter::packets::battle_result)
        .authed::<crate::chapter::packets::UpdateCustomFleet, _>(
            crate::chapter::packets::update_custom_fleet,
        )
        .authed_with_pushes::<crate::chapter::remaster_award::Receive, _>(
            crate::chapter::remaster_award::route,
        )
}
