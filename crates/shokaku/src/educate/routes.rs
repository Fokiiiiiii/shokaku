use crate::network::router::Router;
use crate::network::routes::packet;
use crate::{packet::Packet, proto::*};

packet!(NewEducateExtraDrop, Cs29048, Sc29049, 29048);
packet!(NewEducateEnterAssess, Cs29050, Sc29051, 29050);
packet!(NewEducateMap, Cs29060, Sc29061, 29060);
packet!(NewEducateMapNormal, Cs29062, Sc29063, 29062);
packet!(NewEducateMapEvent, Cs29064, Sc29065, 29064);
packet!(NewEducateShopping, Cs29066, Sc29067, 29066);
packet!(NewEducateMapShip, Cs29068, Sc29069, 29068);
packet!(NewEducateUpgradeNormal, Cs29070, Sc29071, 29070);
packet!(NewEducateRefreshShop, Cs29072, Sc29073, 29072);
packet!(NewEducateSelectMind, Cs29090, Sc29091, 29090);
packet!(NewEducateRefresh, Cs29092, Sc29093, 29092);
packet!(NewEducateGiveUpChoice, Cs29101, Sc29102, 29101);

pub(crate) fn register(router: Router) -> Router {
    router
        .authed::<crate::operations::challenge_requests::EducateRequest, _>(
            crate::operations::challenge_requests::educate_request,
        )
        .authed::<crate::educate::actions::ExecutePlans, _>(crate::educate::actions::execute_plans)
        .authed::<crate::educate::actions::MapSite, _>(crate::educate::actions::map_site)
        .authed::<crate::educate::actions::UpgradeFavor, _>(crate::educate::actions::upgrade_favor)
        .authed::<crate::educate::actions::TriggerEnd, _>(crate::educate::actions::trigger_end)
        .authed::<crate::educate::queries::GetEndings, _>(crate::educate::queries::get_endings)
        .authed::<crate::educate::queries::SubmitPlans, _>(crate::educate::queries::submit_plans)
        .authed::<crate::educate::queries::GetEvents, _>(crate::educate::queries::get_events)
        .authed::<crate::educate::queries::TriggerEvent, _>(crate::educate::queries::trigger_event)
        .authed_with_pushes::<crate::educate::lifecycle::SetTarget, _>(
            crate::educate::lifecycle::set_target_with_pushes,
        )
        .authed::<crate::educate::lifecycle::SubmitTask, _>(crate::educate::lifecycle::submit_task)
        .authed::<crate::educate::lifecycle::TriggerSpecEvent, _>(
            crate::educate::lifecycle::trigger_spec_event,
        )
        .authed::<crate::educate::lifecycle::Reset, _>(crate::educate::lifecycle::reset)
        .authed::<crate::educate::packets::SetCallName, _>(crate::educate::packets::set_call_name)
        .authed::<crate::educate::packets::Shopping, _>(crate::educate::packets::shopping)
        .authed::<crate::educate::packets::GetTargetAward, _>(
            crate::educate::packets::get_target_award,
        )
        .authed::<crate::educate::packets::AddTaskProgress, _>(
            crate::educate::packets::add_task_progress,
        )
        .authed::<crate::educate::packets::AddExtraAttr, _>(crate::educate::packets::add_extra_attr)
        .authed::<crate::educate::packets::ChangeCharacter, _>(
            crate::educate::packets::change_character,
        )
        .authed::<crate::educate::packets::GetShopData, _>(crate::educate::packets::get_shop_data)
        .authed::<crate::educate::packets::GetRandomOptions, _>(
            crate::educate::packets::get_random_options,
        )
        .authed::<crate::educate::packets::Refresh, _>(crate::educate::packets::refresh)
        .authed::<crate::educate::packets::BuyCollect, _>(crate::educate::packets::buy_collect)
        .authed::<crate::educate::new_lifecycle::Request, _>(crate::educate::new_lifecycle::request)
        .authed::<crate::educate::new_lifecycle::GetEndings, _>(
            crate::educate::new_lifecycle::get_endings,
        )
        .authed::<crate::educate::new_lifecycle::SelectEnding, _>(
            crate::educate::new_lifecycle::select_ending,
        )
        .authed::<crate::educate::new_lifecycle::Reset, _>(crate::educate::new_lifecycle::reset)
        .authed::<crate::educate::new_lifecycle::SetCall, _>(
            crate::educate::new_lifecycle::set_call,
        )
        .authed::<crate::educate::new_lifecycle::MainEvent, _>(
            crate::educate::new_lifecycle::main_event,
        )
        .authed::<crate::educate::new_lifecycle::Assess, _>(crate::educate::new_lifecycle::assess)
        .authed::<crate::educate::new_lifecycle::GetTopics, _>(
            crate::educate::new_lifecycle::get_topics,
        )
        .authed::<crate::educate::new_final::UpgradeEntry, _>(
            crate::educate::new_final::upgrade_entry,
        )
        .authed::<crate::educate::new_final::GiveUpEntryUpgrade, _>(
            crate::educate::new_final::give_up_entry_upgrade,
        )
        .authed::<crate::educate::new_final::GetChoose, _>(crate::educate::new_final::get_choose)
        .authed::<NewEducateExtraDrop, _>(crate::educate::new_packets::extra_drop)
        .authed::<NewEducateEnterAssess, _>(crate::educate::new_packets::enter_assess)
        .authed::<NewEducateMap, _>(crate::educate::new_packets::get_map)
        .authed::<NewEducateMapNormal, _>(crate::educate::new_packets::map_normal)
        .authed::<NewEducateMapEvent, _>(crate::educate::new_packets::map_event)
        .authed::<NewEducateShopping, _>(crate::educate::new_packets::shopping)
        .authed::<NewEducateMapShip, _>(crate::educate::new_packets::map_ship)
        .authed::<NewEducateUpgradeNormal, _>(crate::educate::new_packets::upgrade_normal)
        .authed::<NewEducateRefreshShop, _>(crate::educate::new_packets::refresh_shop)
        .authed::<NewEducateSelectMind, _>(crate::educate::new_packets::select_mind)
        .authed::<NewEducateRefresh, _>(crate::educate::new_packets::refresh)
        .authed::<NewEducateGiveUpChoice, _>(crate::educate::new_packets::give_up_choice)
        .authed::<crate::educate::new_choices::SelectTopic, _>(
            crate::educate::new_choices::select_topic,
        )
        .authed::<crate::educate::new_choices::GetTalents, _>(
            crate::educate::new_choices::get_talents,
        )
        .authed::<crate::educate::new_choices::RefreshTalent, _>(
            crate::educate::new_choices::refresh_talent,
        )
        .authed::<crate::educate::new_choices::SelectTalent, _>(
            crate::educate::new_choices::select_talent,
        )
        .authed::<crate::educate::new_choices::RequestChoices, _>(
            crate::educate::new_choices::request_choices,
        )
        .authed::<crate::educate::new_choices::MakeChoice, _>(
            crate::educate::new_choices::make_choice,
        )
        .authed::<crate::educate::new_choices::RefreshChoice, _>(
            crate::educate::new_choices::refresh_choice,
        )
        .authed::<crate::educate::new_choices::ReplaceTarot, _>(
            crate::educate::new_choices::replace_tarot,
        )
        .authed::<crate::educate::new_flow::ChangePhase, _>(crate::educate::new_flow::change_phase)
        .authed::<crate::educate::new_flow::UpgradeFavor, _>(
            crate::educate::new_flow::upgrade_favor,
        )
        .authed::<crate::educate::new_flow::TriggerNode, _>(crate::educate::new_flow::trigger_node)
        .authed::<crate::educate::new_flow::ClearNodeChain, _>(
            crate::educate::new_flow::clear_node_chain,
        )
        .authed::<crate::educate::new_flow::Schedule, _>(crate::educate::new_flow::schedule)
        .authed::<crate::educate::new_flow::NextPlan, _>(crate::educate::new_flow::next_plan)
        .authed::<crate::educate::new_flow::UpgradePlan, _>(crate::educate::new_flow::upgrade_plan)
        .authed::<crate::educate::new_flow::SkipSchedule, _>(
            crate::educate::new_flow::skip_schedule,
        )
}
