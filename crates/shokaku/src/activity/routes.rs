use crate::network::router::Router;
use crate::network::routes::packet;
use crate::{packet::Packet, proto::*};

packet!(VoteInfo, Cs17201, Sc17202, 17201);
packet!(VoteRank, Cs17203, Sc17204, 17203);
packet!(Summary, Cs26021, Sc26022, 26021);
packet!(BossPage, Cs26031, Sc26032, 26031);
packet!(AtelierRequest, Cs26051, Sc26052, 26051);
packet!(AtelierComposite, Cs26053, Sc26054, 26053);
packet!(AtelierRefreshBuff, Cs26055, Sc26056, 26055);
packet!(CityRebuildData, Cs26060, Sc26061, 26060);
packet!(CityRebuildRecruited, Cs26062, Sc26063, 26062);
packet!(CityRebuildBuild, Cs26064, Sc26065, 26064);
packet!(CityRebuildBuff, Cs26066, Sc26067, 26066);
packet!(CityRebuildResult, Cs26068, Sc26069, 26068);
packet!(CityRebuildChooseLevel, Cs26070, Sc26071, 26070);
packet!(CityRebuildStart, Cs26072, Sc26073, 26072);
packet!(CollabBossRushData, Cs26081, Sc26082, 26081);
packet!(ActivityItems, Cs26106, Sc26107, 26106);
packet!(NewServerShop, Cs26041, Sc26042, 26041);
packet!(NewServerShopBuy, Cs26043, Sc26044, 26043);

pub(crate) fn register(router: Router) -> Router {
    let router = crate::activity::permanent::router(router);
    let router = router
        .authed::<crate::activity::event_packet_data::FeastRandomShips, _>(
            crate::activity::event_packet_data::feast_random_ships,
        )
        .authed::<crate::activity::event_packet_data::ActivityStore, _>(
            crate::activity::event_packet_data::activity_store,
        )
        .authed::<crate::activity::queries::Coloring, _>(crate::activity::queries::coloring)
        .authed_with_pushes::<crate::activity::coloring_packets::Achieve, _>(
            crate::activity::coloring_packets::achieve,
        )
        .authed::<crate::activity::coloring_packets::Cell, _>(
            crate::activity::coloring_packets::cell,
        )
        .authed::<crate::activity::coloring_packets::Clear, _>(
            crate::activity::coloring_packets::clear,
        )
        .authed::<crate::activity::task_progress::Update, _>(crate::activity::task_progress::update)
        .authed_with_pushes::<crate::activity::task_progress::Submit, _>(
            crate::activity::task_progress::submit,
        )
        .authed_with_pushes::<crate::activity::task_quick::Quick, _>(
            crate::activity::task_quick::route,
        )
        .authed::<Summary, _>(crate::activity::packets::summary)
        .authed::<BossPage, _>(crate::activity::packets::boss_page)
        .authed::<AtelierRequest, _>(crate::activity::atelier::request)
        .authed::<AtelierComposite, _>(crate::activity::atelier::composite)
        .authed::<AtelierRefreshBuff, _>(crate::activity::atelier::refresh_buff)
        .authed::<CollabBossRushData, _>(crate::activity::boss_rush::data)
        .authed::<NewServerShop, _>(crate::activity::packets::shop)
        .authed_with_pushes::<NewServerShopBuy, _>(crate::activity::packets::shop_buy)
        .authed::<crate::activity::tasks::Event, _>(crate::activity::tasks::event)
        .authed::<crate::activity::tasks::WeeklySubmit, _>(crate::activity::tasks::weekly_submit)
        .authed::<crate::activity::tasks::WeeklyBatch, _>(crate::activity::tasks::weekly_batch)
        .authed_with_pushes::<crate::activity::tasks::WeeklyReward, _>(
            crate::activity::tasks::weekly_reward,
        )
        .authed::<crate::activity::tasks::Trigger, _>(crate::activity::tasks::trigger)
        .authed::<crate::activity::tasks::Update, _>(crate::activity::tasks::update)
        .authed_with_pushes::<crate::activity::tasks::SubmitOne, _>(
            crate::activity::tasks::submit_one,
        )
        .authed_with_pushes::<crate::activity::tasks::Submit, _>(crate::activity::tasks::submit)
        .authed_with_pushes::<crate::activity::tasks::Quick, _>(crate::activity::tasks::quick)
        .authed::<VoteInfo, _>(crate::activity::vote_packets::vote_info)
        .authed::<VoteRank, _>(crate::activity::vote_packets::vote_rank);
    let router = crate::activity::city_rebuild::router(router);
    crate::activity::feast_data::router(router)
}
