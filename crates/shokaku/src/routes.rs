use crate::{
    login::roster::Roster,
    packet::Packet,
    player::store::StoreError,
    proto::*,
    router::{Commander, Ctx, Reply, Router},
};
use prost::Message;

macro_rules! packet {
    ($name:ident, $request:ty, $response:ty, $id:expr) => {
        pub struct $name;
        impl Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $request;
            type Response = $response;
        }
    };
}
packet!(Skin, Cs12202, Sc12203, 12202);
packet!(Enable, Cs12204, Sc12205, 12204);
packet!(Mode, Cs12206, Sc12207, 12206);
pub struct Ships;
impl Packet for Ships {
    const REQUEST: u16 = 12208;
    const RESPONSE: u16 = 12209;
    type Request = Cs12208;
    type Response = Sc12209;
    fn valid_payload(payload: &[u8]) -> bool {
        use crate::packet::Required;
        let Some(wire) = crate::wire::WireMessage::parse(payload) else {
            return false;
        };
        wire.repeated(1).all(|value| {
            value
                .as_bytes()
                .is_some_and(|bytes| crate::wire::has_fields(bytes, Kvdata2::REQUIRED))
        })
    }
}
packet!(Like, Cs17107, Sc17108, 17107);
packet!(RankPage, Cs18201, Sc18202, 18201);
packet!(RankSelf, Cs18203, Sc18204, 18203);
packet!(ReportShipDiscussion, Cs17109, Sc17110, 17109);
packet!(VoteInfo, Cs17201, Sc17202, 17201);
packet!(VoteRank, Cs17203, Sc17204, 17203);
packet!(ClaimTrophy, Cs17301, Sc17302, 17301);
packet!(ReviewDiscussion, Cs17105, Sc17106, 17105);
packet!(ReportDiscussion, Cs17109, Sc17110, 17109);
packet!(Total, Cs11800, Sc11801, 11800);
packet!(Batch, Cs12212, Sc12213, 12212);
packet!(Rename, Cs11007, Sc11008, 11007);
packet!(Manifesto, Cs11009, Sc11010, 11009);
packet!(Secretaries, Cs11011, Sc11012, 11011);
packet!(HarvestResource, Cs11013, Sc11014, 11013);
packet!(StoryRead, Cs11017, Sc11018, 11017);
packet!(StoryList, Cs11032, Sc11033, 11032);
packet!(CommanderBuild, Cs25002, Sc25003, 25002);
packet!(RegularBuildExchange, Cs12047, Sc12048, 12047);
packet!(ShipEquip, Cs12006, Sc12007, 12006);
packet!(ShipBuildQuickFinish, Cs12008, Sc12009, 12008);
pub struct ClientReport;
impl Packet for ClientReport {
    const REQUEST: u16 = 12299;
    const RESPONSE: u16 = 0;
    type Request = Cs12299;
    type Response = Sc12048;
}
packet!(LoveLetterMailRepair, Cs30018, Sc30019, 30018);
packet!(BattleBegin, Cs40001, Sc40002, 40001);
packet!(BattleFinish, Cs40003, Sc40004, 40003);
packet!(DailyQuickBattle, Cs40007, Sc40008, 40007);
packet!(CommanderClaim, Cs25004, Sc25005, 25004);
packet!(CommanderReserve, Cs25018, Sc25019, 25018);
packet!(CommanderReset, Cs25014, Sc25015, 25014);
packet!(CommanderEquip, Cs25006, Sc25007, 25006);
packet!(CommanderRename, Cs25020, Sc25021, 25020);
pub struct CommanderPreset;
impl Packet for CommanderPreset {
    const REQUEST: u16 = 25022;
    const RESPONSE: u16 = 25023;
    type Request = Cs25022;
    type Response = Sc25023;
    fn valid_payload(payload: &[u8]) -> bool {
        use crate::packet::Required;
        crate::wire::WireMessage::parse(payload).is_some_and(|wire| {
            wire.repeated(2).all(|value| {
                value
                    .as_bytes()
                    .is_some_and(|bytes| crate::wire::has_fields(bytes, Commandersinfo::REQUIRED))
            })
        })
    }
}
packet!(CommanderPresetRename, Cs25024, Sc25025, 25024);
packet!(CommanderLock, Cs25016, Sc25017, 25016);
packet!(CommanderFeed, Cs25008, Sc25009, 25008);
packet!(CommanderTalentFetch, Cs25010, Sc25011, 25010);
packet!(CommanderHome, Cs25026, Sc25027, 25026);
packet!(CommanderOperation, Cs25028, Sc25029, 25028);
packet!(CommanderPlacement, Cs25030, Sc25031, 25030);
packet!(CommanderStyle, Cs25032, Sc25033, 25032);
packet!(CommanderUpgrade, Cs25008, Sc25009, 25008);
packet!(CommanderFetchTalent, Cs25010, Sc25011, 25010);
packet!(CommanderLearnTalent, Cs25012, Sc25013, 25012);
packet!(CommanderScene, Cs25036, Sc25035, 25036);
packet!(CommanderBoxes, Cs25034, Sc25035, 25034);
packet!(CommanderQuickFinish, Cs25037, Sc25038, 25037);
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

pub fn router() -> Router {
    router_with_gm(true)
}

#[rustfmt::skip]
pub fn router_with_gm(gm_enabled: bool) -> Router {
    let router = crate::tactical_lessons::router(crate::naval_academy::router(crate::activity_permanent::router(Router::new())))
        .public::<crate::tracking_packets::PackageIndex, _>(crate::tracking_packets::package_index)
        .authed_silent::<crate::tracking_packets::Tracking, _>(crate::tracking_packets::tracking)
        .authed_silent::<crate::tracking_packets::NewTracking, _>(
            crate::tracking_packets::new_tracking,
        )
        .authed_silent::<crate::event_packet_data::MainSceneTracking, _>(
            crate::event_packet_data::main_scene_tracking,
        )
        .authed::<crate::event_packet_data::FeastRandomShips, _>(
            crate::event_packet_data::feast_random_ships,
        )
        .authed::<crate::event_packet_data::ActivityStore, _>(
            crate::event_packet_data::activity_store,
        )
        .authed::<crate::event_packet_data::LoveLetterMailCheck, _>(
            crate::event_packet_data::love_letter_mail_check,
        )
        .authed::<crate::activity_queries::Coloring, _>(crate::activity_queries::coloring)
        .authed::<crate::coloring_packets::Achieve, _>(crate::coloring_packets::achieve)
        .authed::<crate::coloring_packets::Cell, _>(crate::coloring_packets::cell)
        .authed::<crate::coloring_packets::Clear, _>(crate::coloring_packets::clear)
        .authed_silent::<crate::tracking_packets::Track, _>(crate::tracking_packets::track)
        .authed_with_pushes::<crate::survey_packets::Survey, _>(crate::survey_packets::survey)
        .authed::<crate::survey_packets::SurveyState, _>(crate::survey_packets::survey_state)
        .authed_silent::<crate::survey_packets::MainSceneTracking, _>(
            crate::survey_packets::tracking,
        )
        .authed_with_pushes::<crate::survey_packets::GmCommand, _>(move |ctx, commander, request| {
            if gm_enabled {
                crate::gm::command(ctx, commander, request)
            } else {
                crate::survey_packets::gm_command(ctx, commander, request).map(Reply::from)
            }
        })
        .authed::<crate::battle_quit::Quit, _>(crate::battle_quit::route)
        .authed::<LoveLetterMailRepair, _>(crate::battle_packets::love_letter_repair)
        .authed::<BattleBegin, _>(crate::battle_packets::battle_begin)
        .authed_with_pushes::<BattleFinish, _>(crate::battle_packets::battle_finish_with_tasks)
        .authed::<DailyQuickBattle, _>(crate::battle_packets::daily_quick_battle)
        .authed::<RegularBuildExchange, _>(crate::build_exchange::route)
        .authed::<ShipEquip, _>(crate::ship_equipment_build_quick::route_equip)
        .authed::<ShipBuildQuickFinish, _>(crate::ship_equipment_build_quick::route_quick_finish)
        .authed_silent::<ClientReport, _>(crate::build_exchange::client_report)
        .authed::<crate::activity_task_progress::Update, _>(crate::activity_task_progress::update)
        .authed_with_pushes::<crate::activity_task_progress::Submit, _>(
            crate::activity_task_progress::submit,
        )
        .authed_with_pushes::<crate::activity_task_quick::Quick, _>(
            crate::activity_task_quick::route,
        )
        .authed::<Summary, _>(crate::activity_packets::summary)
        .authed::<BossPage, _>(crate::activity_packets::boss_page)
        .authed::<AtelierRequest, _>(crate::atelier::request)
        .authed::<AtelierComposite, _>(crate::atelier::composite)
        .authed::<AtelierRefreshBuff, _>(crate::atelier::refresh_buff)
        .authed::<CollabBossRushData, _>(crate::activity_boss_rush::data)
        .authed::<NewServerShop, _>(crate::activity_packets::shop)
        .authed_with_pushes::<NewServerShopBuy, _>(crate::activity_packets::shop_buy)
        .authed::<crate::tasks::Event, _>(crate::tasks::event)
        .authed::<crate::tasks::WeeklySubmit, _>(crate::tasks::weekly_submit)
        .authed::<crate::tasks::WeeklyBatch, _>(crate::tasks::weekly_batch)
        .authed::<crate::tasks::WeeklyReward, _>(crate::tasks::weekly_reward)
        .authed::<crate::tasks::Trigger, _>(crate::tasks::trigger)
        .authed::<crate::tasks::Update, _>(crate::tasks::update)
        .authed_with_pushes::<crate::tasks::SubmitOne, _>(crate::tasks::submit_one)
        .authed_with_pushes::<crate::tasks::Submit, _>(crate::tasks::submit)
        .authed_with_pushes::<crate::tasks::Quick, _>(crate::tasks::quick)
        .authed::<crate::remaster_tickets::Claim, _>(crate::remaster_tickets::route)
        .authed::<crate::chapter_queries::ChapterDropShips, _>(
            crate::chapter_queries::chapter_drop_ships,
        )
        .authed::<crate::chapter_queries::EscortInfo, _>(crate::chapter_queries::escort_info)
        .authed::<crate::chapter_queries::RemasterActivation, _>(
            crate::chapter_queries::remaster_activation,
        )
        .authed::<crate::chapter_queries::RemasterInfo, _>(crate::chapter_queries::remaster_info)
        .authed::<crate::chapter_auto_time::AddTime, _>(crate::chapter_auto_time::route)
        .authed::<crate::chapter_auto::Flush, _>(crate::chapter_auto::flush)
        .authed::<crate::chapter_auto::Start, _>(crate::chapter_auto::start)
        .authed::<crate::chapter_auto::End, _>(crate::chapter_auto::end)
        .authed::<crate::chapter_auto::StartWorld, _>(crate::chapter_auto::start_world)
        .authed::<crate::chapter_elite::RemoveShip, _>(crate::chapter_elite::route)
        .authed::<crate::chapter_packets::Tracking, _>(crate::chapter_packets::tracking)
        .authed::<crate::chapter_packets::ChapterOp, _>(crate::chapter_packets::operation)
        .authed::<crate::chapter_packets::BattleResult, _>(crate::chapter_packets::battle_result)
        .authed::<crate::chapter_packets::UpdateCustomFleet, _>(
            crate::chapter_packets::update_custom_fleet,
        )
        .authed_with_pushes::<crate::remaster_award::Receive, _>(crate::remaster_award::route)
        .authed::<crate::commission_cancel::Cancel, _>(crate::commission_cancel::route)
        .authed::<crate::commission_run::Start, _>(crate::commission_run::start)
        .authed::<crate::commission_run::Finish, _>(crate::commission_run::finish)
        .authed::<crate::exercise_fleet::Update, _>(crate::exercise_fleet::route)
        .authed::<crate::account_creation::Create, _>(crate::account_creation::route)
        .authed::<crate::cheater_mark::Mark, _>(crate::cheater_mark::route)
        .authed::<crate::attire_packets::Apply, _>(crate::attire_packets::route)
        .authed_silent::<crate::ur_exchange_tracking::Track, _>(crate::ur_exchange_tracking::route)
        .authed_silent::<crate::tutorial::Guide, _>(crate::tutorial::guide)
        .authed::<crate::ship_oath::Oath, _>(crate::ship_oath::route)
        .authed_with_pushes::<crate::ship_advancement::CollectBuild, _>(crate::ship_advancement::collect_builds_with_collection)
        .authed::<crate::ship_build::BuildResults, _>(crate::ship_build::route_results)
        .authed::<crate::ship_build::BuildConfirm, _>(crate::ship_build::route_confirm)
        .authed::<crate::ship_dockyard::UpgradeStar, _>(crate::ship_dockyard::upgrade_star)
        .authed::<crate::ship_dockyard::ShipQuery, _>(crate::ship_dockyard::ship_query)
        .authed::<crate::ship_dockyard::EquipSkin, _>(crate::ship_dockyard::equip_skin)
        .authed::<crate::ship_dockyard::UpgradeMaxLevel, _>(crate::ship_dockyard::upgrade_max_level)
        .authed::<ReportShipDiscussion, _>(crate::p17_social::report_ship_discussion)
        .authed::<ClaimTrophy, _>(crate::p17_social::claim_trophy)
        .authed::<crate::ship_social::DisplayMedals, _>(crate::ship_social::display_medals)
        .authed::<crate::ship_social::RequestEquipCodes, _>(crate::ship_social::request_equip_codes)
        .authed::<crate::ship_social::ShareEquipCode, _>(crate::ship_social::share_equip_code)
        .authed::<crate::ship_social::LikeEquipCode, _>(crate::ship_social::like_equip_code)
        .authed::<crate::ship_development::Remould, _>(crate::ship_development::remould)
        .authed::<crate::ship_development::ModShip, _>(crate::ship_development::mod_ship)
        .authed::<crate::ship_development::ShipMaintenance, _>(
            crate::ship_development::ship_maintenance,
        )
        .authed::<crate::item_operations::Compose, _>(crate::item_operations::compose)
        .authed::<crate::item_operations::Sell, _>(crate::item_operations::sell)
        .authed::<crate::item_operations::ExchangeRing, _>(crate::item_operations::exchange_ring)
        .authed::<crate::item_operations::QuickExchangeBlueprint, _>(
            crate::item_operations::quick_exchange_blueprint,
        )
        .authed::<crate::ship_social::ReportEquipCode, _>(crate::ship_social::report_equip_code)
        .authed::<crate::ship_phantom::Finish, _>(crate::ship_phantom::route)
        .authed::<crate::tutorial::Story, _>(crate::tutorial::story)
        .authed::<crate::tutorial::Stories, _>(crate::tutorial::stories)
        .authed::<crate::equipment_revert::Revert, _>(crate::equipment_revert::route)
        .authed::<crate::equipment_compose::Compose, _>(crate::equipment_compose::route)
        .authed::<crate::equipment_destroy::Destroy, _>(crate::equipment_destroy::route)
        .authed::<crate::ship_equipment_upgrade::Upgrade, _>(crate::ship_equipment_upgrade::route)
        .authed::<crate::equipment_upgrade::Upgrade, _>(crate::equipment_upgrade::route)
        .authed::<crate::item_transform_packets::TransformEquipment, _>(
            crate::item_transform_packets::transform_equipment,
        )
        .authed::<crate::ship_equipment_transform::Transform, _>(
            crate::ship_equipment_transform::route,
        )
        .authed::<crate::item_transform_packets::UseItem, _>(
            crate::item_transform_packets::use_item,
        )
        .authed_silent::<crate::item_transform_packets::UseItemNotice, _>(
            crate::item_transform_packets::use_item_notice,
        )
        .authed::<crate::spweapon::Equip, _>(crate::spweapon::equip)
        .authed::<crate::spweapon::Upgrade, _>(crate::spweapon::upgrade)
        .authed::<crate::spweapon::Reforge, _>(crate::spweapon::reforge)
        .authed::<crate::spweapon::ConfirmReforge, _>(crate::spweapon::confirm)
        .authed::<crate::spweapon::Craft, _>(crate::spweapon::craft)
        .authed_with_pushes::<crate::dorm3d_events::Events, _>(crate::dorm3d_events::route)
        .authed::<crate::dorm3d_ins_mark::Mark, _>(crate::dorm3d_ins_mark::route)
        .authed::<crate::dorm3d_chat_background::Background, _>(
            crate::dorm3d_chat_background::route,
        )
        .authed_silent::<crate::appreciation_version::Version, _>(
            crate::appreciation_version::route,
        )
        .authed::<crate::secondary_password::KeyGroup, _>(crate::secondary_password::key_group)
        .authed::<crate::secondary_password::EmojiInfo, _>(crate::secondary_password::emoji_info)
        .authed::<crate::secondary_password::Fetch, _>(crate::secondary_password::fetch)
        .authed::<crate::secondary_password::Set, _>(crate::secondary_password::set)
        .authed::<crate::secondary_password::Settings, _>(crate::secondary_password::settings)
        .authed::<crate::secondary_password::Confirm, _>(crate::secondary_password::confirm)
        .authed::<Manifesto, _>(crate::main_tutorial::manifesto)
        .authed::<Secretaries, _>(crate::main_tutorial::secretaries)
        .authed_with_pushes::<HarvestResource, _>(crate::main_harvest::route)
        .authed::<crate::main_profile::CommonFlag, _>(crate::main_profile::common_flag)
        .authed::<crate::main_common_flag_cancel::CancelCommonFlag, _>(
            crate::main_common_flag_cancel::route,
        )
        .authed::<crate::main_profile::LivingAreaCover, _>(crate::main_profile::livingarea_cover)
        .authed::<crate::main_profile::LoadingPicsPacket, _>(crate::main_profile::loading_pics)
        .authed::<crate::shop_street::ShopStreet, _>(crate::shop_street::route)
        .authed::<crate::shop_charge_list::ChargeList, _>(crate::shop_charge_list::route)
        .authed::<crate::shop_protocols::Requisition, _>(crate::shop_protocols::requisition)
        .authed::<crate::shop_protocols::SkinPreview, _>(crate::shop_protocols::skin_preview)
        .authed_with_pushes::<crate::charge_packets::Charge, _>(crate::charge_packets::charge)
        .authed::<crate::charge_packets::Confirm, _>(crate::charge_packets::confirm)
        .authed::<crate::charge_packets::ClickMingShi, _>(crate::charge_packets::click_ming_shi)
        .authed_with_pushes::<crate::charge_packets::ExchangeCode, _>(
            crate::charge_packets::exchange_code,
        )
        .authed_silent::<crate::charge_packets::ChargeFailed, _>(
            crate::charge_packets::charge_failed,
        )
        .authed_with_pushes::<crate::charge_packets::RefundCharge, _>(crate::charge_packets::refund_charge)
        .authed::<crate::shop_arena::MilitaryShop, _>(crate::shop_arena::route)
        .authed::<crate::shop_misc::MedalShop, _>(crate::shop_protocols::medal_shop_response)
        .authed::<crate::shop_protocols::MedalPurchase, _>(crate::shop_protocols::medal_purchase)
        .authed::<crate::shop_arena_refresh::Refresh, _>(crate::shop_arena_refresh::route)
        .authed::<RankPage, _>(crate::power_rank::page)
        .authed::<crate::power_rank::SelfRank, _>(crate::power_rank::self_rank)
        .authed::<crate::shop_misc::Purchase, _>(crate::shop_misc::purchase)
        .authed::<crate::shop_misc::ActivityPurchase, _>(crate::shop_misc::activity_purchase)
        .authed::<crate::mail_lists::Inbox, _>(crate::mail_lists::inbox)
        .authed::<crate::mail_lists::Archive, _>(crate::mail_lists::archive)
        .authed::<crate::mail_lists::Titles, _>(crate::mail_lists::titles)
        .authed::<crate::mail_operations::Deal, _>(crate::mail_operations::deal)
        .authed::<crate::mail_storage::DeleteArchivedMail, _>(crate::mail_storage::delete_archived)
        .authed::<crate::mail_storage::ExtendMailStorage, _>(crate::mail_storage::extend_storage)
        .authed::<crate::mail_storage::WithdrawStoredResources, _>(crate::mail_storage::withdraw)
        .authed::<crate::compensation::List, _>(crate::compensation::list_route)
        .authed::<crate::compensation::Claim, _>(crate::compensation::claim_route)
        .authed::<crate::guild_packets::CreateGuild, _>(crate::guild_packets::create)
        .authed::<crate::guild_packets::GuildRequests, _>(crate::guild_packets::requests)
        .authed::<crate::guild_search_shop::Search, _>(crate::guild_search_shop::search)
        .authed::<crate::guild_search_shop::GetShop, _>(crate::guild_search_shop::get_shop)
        .authed::<crate::guild_search_shop::BuyShop, _>(crate::guild_search_shop::buy_shop)
        .authed::<crate::guild_member_packets::Apply, _>(crate::guild_member_packets::apply)
        .authed::<crate::guild_member_packets::SetDuty, _>(crate::guild_member_packets::set_duty)
        .authed::<crate::guild_member_packets::Fire, _>(crate::guild_member_packets::fire)
        .authed::<crate::guild_member_packets::Impeach, _>(crate::guild_member_packets::impeach)
        .authed::<crate::guild_member_lifecycle::Quit, _>(crate::guild_member_lifecycle::quit)
        .authed_with_pushes::<crate::guild_member_lifecycle::AcceptRequest, _>(
            crate::guild_member_lifecycle::accept_request,
        )
        .authed::<crate::guild_member_lifecycle::RejectRequest, _>(
            crate::guild_member_lifecycle::reject_request,
        )
        .authed::<crate::guild_member_lifecycle::GuildList, _>(
            crate::guild_member_lifecycle::guild_list,
        )
        .authed::<crate::guild_misc::DissolveGuild, _>(crate::guild_misc::dissolve)
        .authed::<crate::guild_reads::GuildRank, _>(crate::guild_reads::rank)
        .authed_with_pushes::<crate::guild_modify::ModifyGuild, _>(crate::guild_modify::route)
        .authed::<crate::guild_chat::SendGuildChat, _>(crate::guild_chat::send)
        .authed::<crate::guild_chat::GuildChatList, _>(crate::guild_chat::list)
        .authed::<crate::public_guild::PublicGuildTechnology, _>(crate::public_guild::route)
        .authed::<crate::public_guild_user::PublicGuildUserInfo, _>(crate::public_guild_user::route)
        .authed::<crate::chat_room::ChangeChatRoom, _>(crate::chat_room::route)
        .authed::<crate::friend_social::Search, _>(move |ctx, commander, request| {
            if gm_enabled && match request.r#type {
                0 => request.keyword.trim().parse::<u32>().ok() == Some(crate::gm_friend::ID),
                1 => request.keyword.trim() == crate::gm_friend::NAME,
                _ => false,
            } {
                Some(Sc50002 { result: 0, player: Some(crate::gm_friend::profile(crate::gm::region(ctx))) })
            } else {
                crate::friend_social::search(ctx, commander, request)
            }
        })
        .authed::<crate::friend_social::SendRequest, _>(move |ctx, commander, request| {
            if gm_enabled && request.id == crate::gm_friend::ID {
                Some(Sc50004 { result: 1 })
            } else {
                crate::friend_social::send_request(ctx, commander, request)
            }
        })
        .authed::<crate::friend_social::AcceptRequest, _>(crate::friend_social::accept_request)
        .authed::<crate::friend_social::RejectRequest, _>(crate::friend_social::reject_request)
        .authed::<crate::friend_social_extra::Delete, _>(move |ctx, commander, request| {
            if gm_enabled && request.id == crate::gm_friend::ID {
                Some(Sc50012 { result: 0 })
            } else {
                crate::friend_social_extra::delete(ctx, commander, request)
            }
        })
        .authed::<crate::friend_social_extra::Candidates, _>(crate::friend_social_extra::candidates)
        .authed::<crate::friend_social_extra::Blacklist, _>(crate::friend_social_extra::blacklist)
        .authed_silent_with_pushes::<crate::social_chat::PublicMessage, _>(
            crate::social_chat::public_message,
        )
        .authed_with_pushes::<crate::social_chat::FriendMessage, _>(move |ctx, commander, request| {
            if gm_enabled && request.id == crate::gm_friend::ID {
                Some(crate::gm_friend::message(ctx, commander, request))
            } else {
                crate::social_chat::friend_message(ctx, commander, request).map(Reply::from)
            }
        })
        .authed::<crate::social_chat::RemoveBlacklist, _>(crate::social_chat::remove_blacklist)
        .authed::<crate::social_chat::AddBlacklist, _>(move |ctx, commander, request| {
            if gm_enabled && request.id == crate::gm_friend::ID {
                Some(Sc50110 { result: 9 })
            } else {
                crate::social_chat::add_blacklist(ctx, commander, request)
            }
        })
        .authed::<crate::friend_social_extra::BatchProfiles, _>(
            move |ctx, commander, mut request| {
                let gm = gm_enabled && request.user_id_list.contains(&crate::gm_friend::ID);
                if gm {
                    request.user_id_list.retain(|id| *id != crate::gm_friend::ID);
                }
                let mut reply = crate::friend_social_extra::batch_profiles(ctx, commander, request)?;
                if gm {
                    reply.user_list.push(crate::gm_friend::friend(crate::gm::region(ctx)));
                }
                Some(reply)
            },
        )
        .authed::<crate::guild_requests::Inform, _>(crate::guild_requests::inform)
        .authed::<crate::guild_requests::ThemeAuthor, _>(crate::guild_requests::theme_author)
        .authed::<crate::guild_requests::ActivateOperation, _>(
            crate::guild_requests::activate_operation,
        )
        .authed::<crate::guild_requests::AssaultFleet, _>(crate::guild_requests::assault_fleet)
        .authed::<crate::guild_requests::ActivationEvent, _>(
            crate::guild_requests::activation_event,
        )
        .authed::<crate::guild_requests::JoinMission, _>(crate::guild_requests::join_mission)
        .authed::<crate::guild_requests::MyAssaultFleet, _>(crate::guild_requests::my_assault_fleet)
        .authed::<crate::guild_requests::GetAssaultFleet, _>(
            crate::guild_requests::get_assault_fleet,
        )
        .authed::<crate::guild_event_queries::RefreshMission, _>(
            crate::guild_event_queries::refresh_mission,
        )
        .authed::<crate::guild_event_queries::UpdateNodeAnimation, _>(
            crate::guild_event_queries::update_node_animation,
        )
        .authed::<crate::guild_event_queries::BossInfo, _>(crate::guild_event_queries::boss_info)
        .authed::<crate::guild_event_queries::BossRank, _>(crate::guild_event_queries::boss_rank)
        .authed::<crate::guild_boss_reports::BossFleets, _>(crate::guild_boss_reports::boss_fleets)
        .authed::<crate::guild_boss_reports::OperationState, _>(
            crate::guild_boss_reports::operation_state,
        )
        .authed::<crate::guild_boss_reports::Reports, _>(crate::guild_boss_reports::reports)
        .authed::<crate::guild_boss_reports::SubmitReports, _>(
            crate::guild_boss_reports::submit_reports,
        )
        .authed::<crate::guild_assault_recommendations::JoinEvent, _>(
            crate::guild_assault_recommendations::join_event,
        )
        .authed::<crate::guild_assault_recommendations::RecommendShip, _>(
            crate::guild_assault_recommendations::recommend_ship,
        )
        .authed::<crate::guild_assault_recommendations::RefreshRecommendations, _>(
            crate::guild_assault_recommendations::refresh_recommendations,
        )
        .authed::<crate::guild_assault_recommendations::ReportRank, _>(
            crate::guild_assault_recommendations::report_rank,
        )
        .authed::<crate::guild_logistics::Donate, _>(crate::guild_logistics::donate)
        .authed_with_pushes::<crate::guild_logistics::BuySupply, _>(
            crate::guild_logistics::buy_supply,
        )
        .authed::<crate::guild_logistics::GetSupplyAward, _>(
            crate::guild_logistics::get_supply_award,
        )
        .authed::<crate::guild_logistics::CapitalLog, _>(crate::guild_logistics::capital_log)
        .authed::<crate::guild_reads::GuildCapital, _>(crate::guild_reads::capital)
        .authed::<crate::technology_start::StartResearch, _>(crate::technology_start::start)
        .authed::<crate::fleet_technology::Start, _>(crate::fleet_technology::start)
        .authed::<crate::fleet_technology::Finish, _>(crate::fleet_technology::finish)
        .authed::<crate::fleet_technology::Award, _>(crate::fleet_technology::award)
        .authed::<crate::fleet_technology::AwardAll, _>(crate::fleet_technology::award_all)
        .authed::<crate::fleet_technology::SetAttrAddition, _>(
            crate::fleet_technology::set_attr_addition,
        )
        .authed::<crate::technology_research::FinishResearch, _>(crate::technology_research::finish)
        .authed::<crate::technology_research::StopResearch, _>(crate::technology_research::stop)
        .authed::<crate::technology_research::RefreshResearch, _>(
            crate::technology_research::refresh,
        )
        .authed::<crate::technology_research::SetResearchFocus, _>(
            crate::technology_research::set_focus,
        )
        .authed::<crate::technology_queue_blueprint::SelectCatchupTarget, _>(
            crate::technology_queue_blueprint::select_catchup_target,
        )
        .authed::<crate::technology_queue_blueprint::JoinResearchQueue, _>(
            crate::technology_queue_blueprint::join_research_queue,
        )
        .authed::<crate::technology_queue_blueprint::FinishResearchQueue, _>(
            crate::technology_queue_blueprint::finish_research_queue,
        )
        .authed::<crate::technology_queue_blueprint::StartBlueprintDevelopment, _>(
            crate::technology_queue_blueprint::start_blueprint_development,
        )
        .authed::<crate::technology_blueprint_ops::FinishBlueprint, _>(
            crate::technology_blueprint_ops::finish,
        )
        .authed::<crate::technology_blueprint_ops::DevelopBlueprint, _>(
            crate::technology_blueprint_ops::develop,
        )
        .authed::<crate::technology_blueprint_ops::StopBlueprint, _>(
            crate::technology_blueprint_ops::stop,
        )
        .authed::<crate::technology_blueprint_ops::BlueprintCompat, _>(
            crate::technology_blueprint_ops::compat,
        )
        .authed_with_pushes::<crate::technology_blueprint_compat::Speedup, _>(
            crate::technology_blueprint_compat::speedup,
        )
        .authed::<crate::technology_blueprint_compat::Pursue, _>(
            crate::technology_blueprint_compat::pursue,
        )
        .authed::<crate::technology_blueprint_compat::Unlock, _>(
            crate::technology_blueprint_compat::unlock,
        )
        .authed::<crate::meta_repair::Repair, _>(crate::meta_repair::repair)
        .authed::<crate::meta_repair::RepairLegacy, _>(crate::meta_repair::repair_legacy)
        .authed::<crate::meta_character::Energy, _>(crate::meta_character::energy)
        .authed::<crate::meta_character::EnergyLegacy, _>(crate::meta_character::energy_legacy)
        .authed::<crate::meta_character::ShipInfo, _>(crate::meta_character::ship_info)
        .authed::<crate::meta_character::Switch, _>(crate::meta_character::switch)
        .authed::<crate::meta_character::LevelUp, _>(crate::meta_character::level_up)
        .authed::<crate::meta_character::Unlock, _>(crate::meta_character::unlock)
        .authed::<crate::meta_character_unlock::UnlockShipLegacy, _>(
            crate::meta_character_unlock::unlock,
        )
        .authed::<crate::meta_character::TacticsInfo, _>(crate::meta_character::tactics_info)
        .authed::<crate::meta_character::TacticsDetails, _>(crate::meta_character::tactics_details)
        .authed::<crate::meta_character::QuickTactics, _>(crate::meta_character::quick_tactics)
        .authed::<crate::legacy_packets::ProtocolTest, _>(crate::legacy_packets::protocol_test)
        .authed_with_pushes::<crate::guild_weekly_technology::SelectWeeklyTask, _>(
            crate::guild_weekly_technology::select_weekly_task,
        )
        .authed::<crate::guild_weekly_technology::UpgradeTechnology, _>(
            crate::guild_weekly_technology::upgrade_technology,
        )
        .authed_with_pushes::<crate::guild_weekly_technology::StartTechnologyGroup, _>(
            crate::guild_weekly_technology::start_technology_group,
        )
        .authed::<crate::guild_weekly_technology::WeeklyTaskProgress, _>(
            crate::guild_weekly_technology::weekly_task_progress,
        )
        .authed::<crate::instagram_skin::Skin, _>(crate::instagram_skin::route)
        .authed::<crate::instagram_preferences::Favorite, _>(crate::instagram_preferences::favorite)
        .authed::<crate::instagram_preferences::Topic, _>(crate::instagram_preferences::topic)
        .authed::<crate::theme_lists::Custom, _>(crate::theme_lists::custom)
        .authed::<crate::theme_lists::Collected, _>(crate::theme_lists::collected)
        .authed::<crate::backyard_theme_social::LegacyList, _>(
            crate::backyard_theme_social::legacy_list,
        )
        .authed::<crate::backyard_theme_social::Publish, _>(crate::backyard_theme_social::publish)
        .authed::<crate::backyard_theme_social::Collect, _>(crate::backyard_theme_social::collect)
        .authed::<crate::backyard_theme_lifecycle::alternative::Like, _>(
            crate::backyard_theme_lifecycle::alternative::like,
        )
        .authed::<crate::backyard_theme_lifecycle::Delete, _>(
            crate::backyard_theme_lifecycle::delete,
        )
        .authed::<crate::refund_info::RefundInfo, _>(crate::refund_info::route)
        .authed::<crate::backyard_public_themes::Theme, _>(crate::backyard_public_themes::theme)
        .authed::<crate::backyard_public_themes::Shop, _>(crate::backyard_public_themes::shop)
        .authed::<crate::backyard::Themes, _>(crate::backyard::themes)
        .authed::<crate::backyard::Visitor, _>(crate::backyard::visitor)
        .authed::<crate::backyard_extra::BuyFurniture, _>(crate::backyard_extra::buy_furniture)
        .authed::<crate::backyard_extra::ShipExp, _>(crate::backyard_extra::ship_exp)
        .authed::<crate::backyard_packets::Visit, _>(crate::backyard_packets::visit)
        .authed::<crate::backyard_extra::Oss, _>(crate::backyard_extra::oss)
        .authed::<crate::backyard_theme_template::Save, _>(crate::backyard_theme_template::save)
        .authed::<crate::backyard_theme_social::Unshare, _>(crate::backyard_theme_social::unshare)
        .authed::<crate::backyard_theme_social::Uncollect, _>(
            crate::backyard_theme_social::uncollect,
        )
        .authed::<crate::backyard_theme_lifecycle::Report, _>(crate::backyard_theme_lifecycle::report)
        .authed::<crate::backyard_theme_social::PreviewMd5, _>(
            crate::backyard_theme_social::preview_md5,
        )
        .authed::<crate::backyard_ops::AddShip, _>(crate::backyard_ops::add_ship)
        .authed::<crate::backyard_harvest::HarvestIntimacy, _>(
            crate::backyard_harvest::harvest_intimacy,
        )
        .authed::<crate::backyard_harvest::HarvestMoney, _>(crate::backyard_harvest::harvest_money)
        .authed::<crate::backyard_ops::Rename, _>(crate::backyard_ops::rename)
        .authed::<crate::backyard_pop::PopEvents, _>(crate::backyard_pop::route)
        .authed::<crate::backyard_layout::RemoveShip, _>(crate::backyard_layout::remove_ship)
        .authed_silent_with_pushes::<crate::backyard_layout::PutFurniture, _>(
            crate::backyard_layout::put_furniture,
        )
        .authed::<crate::backyard_layout::SaveTheme, _>(crate::backyard_layout::save_theme)
        .authed::<crate::backyard_layout::DeleteTheme, _>(crate::backyard_layout::delete_theme)
        .authed::<crate::appreciation::GalleryUnlock, _>(crate::appreciation::gallery_unlock)
        .authed::<crate::appreciation::MusicUnlock, _>(crate::appreciation::music_unlock)
        .authed::<crate::appreciation::GalleryLike, _>(crate::appreciation::gallery_like)
        .authed::<crate::appreciation::MusicLike, _>(crate::appreciation::music_like)
        .authed::<crate::appreciation::MusicSettings, _>(crate::appreciation::music_settings)
        .authed::<crate::manga::Read, _>(crate::manga::read)
        .authed::<crate::manga::Like, _>(crate::manga::like)
        .authed::<crate::island_social::Access, _>(crate::island_social::access_route)
        .authed::<crate::island_social::Upgrade, _>(crate::island_social::upgrade_route)
        .authed::<crate::island_social::Placement, _>(crate::island_social::placement_route)
        .authed_with_pushes::<crate::island_social::SignIn, _>(crate::island_social::sign_in_route)
        .authed::<crate::island_social_extra::Invite, _>(crate::island_social_extra::invite)
        .authed::<crate::island_social_extra::Tags, _>(crate::island_social_extra::tags)
        .authed::<crate::island_social_extra::SaveTheme, _>(crate::island_social_extra::save_theme)
        .authed::<crate::island_social_extra::DeleteTheme, _>(
            crate::island_social_extra::delete_theme,
        )
        .authed::<crate::island_card_chat::Themes, _>(crate::island_card_chat::themes)
        .authed_with_pushes::<crate::island_card_chat::Chat, _>(crate::island_card_chat::chat)
        .authed::<crate::island_card_chat::Card, _>(crate::island_card_chat::card)
        .authed::<crate::island_card_chat::Photo, _>(crate::island_card_chat::photo)
        .authed::<crate::island_card_social::Word, _>(crate::island_card_social::word)
        .authed::<crate::island_card_social::Flags, _>(crate::island_card_social::flags)
        .authed::<crate::island_card_social::Like, _>(crate::island_card_social::like)
        .authed::<crate::island_card_social::Label, _>(crate::island_card_social::label)
        .authed::<crate::island_book::Card, _>(crate::island_book::card)
        .authed::<crate::island_book::Condition, _>(crate::island_book::condition)
        .authed::<crate::island_book::Unlock, _>(crate::island_book::unlock)
        .authed::<crate::island_book::Points, _>(crate::island_book::points)
        .authed::<crate::island_book_award::Award, _>(crate::island_book_award::award)
        .authed::<crate::island_tasks::Accept, _>(crate::island_tasks::accept)
        .authed::<crate::island_tasks::Trace, _>(crate::island_tasks::trace)
        .authed::<crate::island_tasks::Update, _>(crate::island_tasks::update)
        .authed::<crate::island_tasks::Submit, _>(crate::island_tasks::submit)
        .authed::<crate::island_extra::SubmitAll, _>(crate::island_extra::submit_all)
        .authed::<crate::island_extra::AchievementAward, _>(crate::island_extra::award)
        .authed_silent::<crate::island_extra::AchievementUpdate, _>(crate::island_extra::update)
        .authed::<crate::island_extra::Fishing, _>(crate::island_extra::fishing)
        .authed::<crate::island_fishing_exchange::Finish, _>(crate::island_fishing_exchange::finish)
        .authed::<crate::island_fishing_exchange::Bait, _>(crate::island_fishing_exchange::bait)
        .authed::<crate::island_fishing_exchange::Exchange, _>(
            crate::island_fishing_exchange::exchange,
        )
        .authed::<crate::island_fishing_exchange::Enter, _>(crate::island_fishing_exchange::enter)
        .authed::<crate::island_actions::Flags, _>(crate::island_actions::flags)
        .authed::<crate::island_actions::Invite, _>(crate::island_actions::invite)
        .authed::<crate::island_overflow::IslandOverflow, _>(crate::island_overflow::route)
        .authed::<crate::island_name::IslandName, _>(crate::island_name::route)
        .authed::<crate::island_shop::IslandShop, _>(crate::island_shop::route)
        .authed::<crate::island_shop_ops::Convert, _>(crate::island_shop_ops::convert)
        .authed::<crate::island_shop_ops::Buy, _>(crate::island_shop_ops::buy)
        .authed::<crate::island_shop_ops::Refresh, _>(crate::island_shop_ops::refresh)
        .authed::<crate::island_packets::SeasonOrOrderSync, _>(
            crate::island_packets::season_or_order_sync,
        )
        .authed::<crate::island_packets::UseItem, _>(crate::island_packets::use_item)
        .authed::<crate::island_packets::RefreshTasks, _>(crate::island_packets::refresh_tasks)
        .authed::<crate::island_scene::EnterMap, _>(crate::island_scene::enter_map)
        .authed_push::<crate::island_greeting::Animation, _>(crate::island_greeting::animation)
        .authed::<crate::island_greeting::Award, _>(crate::island_greeting::award)
        .authed_silent::<crate::island_scene::Heartbeat, _>(crate::island_scene::heartbeat)
        .authed_silent::<crate::island_scene::Record, _>(crate::island_scene::record)
        .authed::<crate::island_scene::Reconnect, _>(crate::island_scene::reconnect)
        .authed::<crate::island_presence::Exit, _>(crate::island_presence::exit)
        .authed::<crate::island_presence::Queue, _>(crate::island_presence::queue)
        .authed::<crate::island_presence::Control, _>(crate::island_presence::control)
        .authed_silent::<crate::island_presence::Sync, _>(crate::island_presence::sync)
        .authed::<crate::island_delegation::Ticket, _>(crate::island_delegation::ticket)
        .authed::<crate::island_delegation::Refresh, _>(crate::island_delegation::refresh)
        .authed::<crate::island_delegation::Exchange, _>(crate::island_delegation::exchange)
        .authed::<crate::island_delegation::Start, _>(crate::island_delegation::start)
        .authed::<crate::island_production::Finish, _>(crate::island_production::finish)
        .authed::<crate::island_production::Award, _>(crate::island_production::award)
        .authed::<crate::island_production::Collect, _>(crate::island_production::collect)
        .authed::<crate::island_production::Plant, _>(crate::island_production::plant)
        .authed::<crate::island_wild::Gather, _>(crate::island_wild::gather)
        .authed::<crate::island_wild::GatherSign, _>(crate::island_wild::gather_sign)
        .authed::<crate::island_wild::Collect, _>(crate::island_wild::collect)
        .authed::<crate::island_wild::CollectSign, _>(crate::island_wild::collect_sign)
        .authed::<crate::island_auto_collection::Complete, _>(
            crate::island_auto_collection::complete,
        )
        .authed::<crate::island_auto_collection::Add, _>(crate::island_auto_collection::add)
        .authed::<crate::island_auto_collection::Auto, _>(crate::island_auto_collection::auto)
        .authed::<crate::island_auto_collection::List, _>(crate::island_auto_collection::list)
        .authed::<crate::island_plant_tech::Harvest, _>(crate::island_plant_tech::harvest)
        .authed::<crate::island_plant_tech::Stop, _>(crate::island_plant_tech::stop)
        .authed::<crate::island_plant_tech::Unlock, _>(crate::island_plant_tech::unlock)
        .authed::<crate::island_plant_tech::Finish, _>(crate::island_plant_tech::finish)
        .authed::<crate::island_order_manage::Load, _>(crate::island_order_manage::load_route)
        .authed::<crate::island_order_manage::Open, _>(crate::island_order_manage::open_route)
        .authed::<crate::island_order_manage::Close, _>(crate::island_order_manage::close_route)
        .authed::<crate::island_order_manage::Ticket, _>(crate::island_order_manage::ticket_route)
        .authed_with_pushes::<crate::island_order_submit::Submit, _>(
            crate::island_order_submit::submit,
        )
        .authed::<crate::island_order_submit::Replace, _>(crate::island_order_submit::replace_route)
        .authed::<crate::island_order_submit::SubmitUrgent, _>(
            crate::island_order_submit::submit_urgent_route,
        )
        .authed::<crate::island_order_ops::Ship, _>(crate::island_order_ops::ship)
        .authed::<crate::island_order_ops::Tendency, _>(crate::island_order_ops::tendency)
        .authed::<crate::island_order_ops::Favor, _>(crate::island_order_ops::favor)
        .authed_with_pushes::<crate::island_order_ops::Firm, _>(crate::island_order_ops::firm)
        .authed::<crate::island_trade::Trade, _>(crate::island_trade::trade)
        .authed::<crate::island_trade::Price, _>(crate::island_trade::price)
        .authed::<crate::island_trade::Invite, _>(crate::island_trade::invite)
        .authed::<crate::island_trade::Access, _>(crate::island_trade::access)
        .authed_many::<crate::island_snapshot::IslandSnapshot, _>(|ctx, commander, request| {
            Some(crate::island_snapshot::route(ctx, commander, request).into_iter().collect())
        })
        .authed::<crate::island_ticket_expiry::RemoveExpiredTickets, _>(
            crate::island_ticket_expiry::route,
        )
        .authed::<crate::island_upgrade::IslandUpgrade, _>(crate::island_upgrade::route)
        .authed::<crate::island_prosperity::IslandProsperity, _>(crate::island_prosperity::route)
        .authed::<crate::island_storage::IslandStorage, _>(crate::island_storage::route)
        .authed::<crate::island_season_award::SeasonAward, _>(crate::island_season_award::route)
        .authed::<crate::island_dress::ShipDress, _>(crate::island_dress::ship_dress)
        .authed::<crate::island_dress::SkinColor, _>(crate::island_dress::skin_color)
        .authed::<crate::island_dress::CommanderDress, _>(crate::island_dress::commander_dress)
        .authed::<crate::island_dress::DressColor, _>(crate::island_dress::dress_color)
        .authed::<crate::island_roles::CommanderRead, _>(crate::island_roles::commander_read)
        .authed::<crate::island_roles::RoleRead, _>(crate::island_roles::role_read)
        .authed::<crate::island_roles::Follower, _>(crate::island_roles::follower)
        .authed::<crate::island_ship_care::Attr, _>(crate::island_ship_care::attr)
        .authed::<crate::island_ship_care::Exp, _>(crate::island_ship_care::exp)
        .authed::<crate::island_ship_care::Skill, _>(crate::island_ship_care::skill)
        .authed::<crate::island_ship_care::Gift, _>(crate::island_ship_care::gift)
        .authed::<crate::island_ship_growth::Invite, _>(crate::island_ship_growth::invite)
        .authed::<crate::island_ship_growth::Breakout, _>(crate::island_ship_growth::breakout)
        .authed::<crate::island_ship_growth::Unlock, _>(crate::island_ship_growth::unlock)
        .authed::<crate::ship_lock::ShipLock, _>(crate::ship_lock::route)
        .authed::<crate::ship_rename::ShipRename, _>(crate::ship_rename::route)
        .authed::<crate::ship_preference::ShipPreference, _>(crate::ship_preference::route)
        .authed::<crate::dorm3d_select::SelectDorm3dEnter, _>(crate::dorm3d_select::route)
        .authed::<crate::dorm3d_ops::Invite, _>(crate::dorm3d_ops::invite)
        .authed::<crate::dorm3d_ops::SetCall, _>(crate::dorm3d_ops::set_call)
        .authed::<crate::dorm3d_ops::Discuss, _>(crate::dorm3d_ops::discuss)
        .authed::<crate::dorm3d_ops::HiddenParts, _>(crate::dorm3d_ops::hidden_parts)
        .authed::<crate::dorm3d_actions::RoomUnlock, _>(crate::dorm3d_actions::room_unlock)
        .authed_with_pushes::<crate::dorm3d_actions::TriggerFavor, _>(
            crate::dorm3d_actions::trigger_favor,
        )
        .authed::<crate::dorm3d_actions::LevelUp, _>(crate::dorm3d_actions::level_up)
        .authed::<crate::dorm3d_actions::ReplaceFurniture, _>(
            crate::dorm3d_actions::replace_furniture,
        )
        .authed::<crate::dorm3d_actions::GiveGift, _>(crate::dorm3d_actions::give_gift)
        .authed::<crate::dorm3d_collection::Collection, _>(crate::dorm3d_collection::route)
        .authed::<crate::dorm3d_dialogue::Talk, _>(crate::dorm3d_dialogue::talk)
        .authed::<crate::dorm3d_settings::ChangeSkin, _>(crate::dorm3d_settings::change_skin)
        .authed::<crate::dorm3d_settings::SetCare, _>(crate::dorm3d_settings::set_care)
        .authed::<crate::dorm3d_settings::SetTopic, _>(crate::dorm3d_settings::set_topic)
        .authed::<crate::dorm3d_settings::RecordVisit, _>(crate::dorm3d_settings::record_visit)
        .authed::<Skin, _>(skin)
        .authed::<Enable, _>(enable)
        .authed::<Mode, _>(mode)
        .authed::<Ships, _>(ships)
        .authed_with_pushes::<Like, _>(like)
        .authed::<crate::ship_collection::alternative::Review, _>(
            crate::ship_collection::review_discussion,
        )
        .authed::<crate::ship_collection::UnlockCryptolalia, _>(
            crate::ship_collection::unlock_cryptolalia,
        )
        .authed::<crate::ship_collection::CollectionAward, _>(
            crate::ship_collection::collection_award,
        )
        .authed::<crate::ship_collection::FetchDiscussion, _>(
            crate::ship_collection::fetch_discussion,
        )
        .authed::<crate::ship_collection::PostDiscussion, _>(
            crate::ship_collection::post_discussion,
        )
        .authed::<VoteInfo, _>(crate::vote_packets::vote_info)
        .authed::<VoteRank, _>(crate::vote_packets::vote_rank)
        .authed::<Total, _>(total)
        .authed::<Batch, _>(batch)
        .authed::<Rename, _>(rename)
        .authed::<CommanderBuild, _>(crate::meowfficer_build::build_route)
        .authed::<CommanderClaim, _>(crate::meowfficer_build::claim_route)
        .authed::<CommanderReserve, _>(crate::meowfficer_economy::reserve)
        .authed::<crate::commander_talent::Learn, _>(crate::commander_talent::route)
        .authed_with_pushes::<CommanderReset, _>(crate::meowfficer_training::reset_route)
        .authed::<CommanderEquip, _>(crate::meowfficer_fleet::equip_route)
        .authed_with_pushes::<CommanderRename, _>(crate::meowfficer_fleet::rename_route)
        .authed::<CommanderPreset, _>(crate::meowfficer_fleet::preset_route)
        .authed::<CommanderPresetRename, _>(crate::meowfficer_fleet::preset_rename_route)
        .authed_with_pushes::<CommanderLock, _>(crate::meowfficer_lock::route)
        .authed::<CommanderFeed, _>(crate::meowfficer_upgrade::feed_route)
        .authed::<CommanderTalentFetch, _>(crate::meowfficer_upgrade::talent_route)
        .authed::<CommanderHome, _>(crate::meowfficer::home_route)
        .authed::<CommanderOperation, _>(crate::meowfficer_operation::route)
        .authed::<CommanderPlacement, _>(crate::meowfficer_placement::route)
        .authed::<CommanderStyle, _>(crate::meowfficer_home::style_route)
        .authed_silent::<CommanderScene, _>(crate::meowfficer_home::scene_route)
        .authed::<CommanderBoxes, _>(crate::meowfficer::boxes_route)
        .authed::<CommanderQuickFinish, _>(crate::meowfficer_quick::route)
        .authed::<crate::love_letter_reward::Reward, _>(crate::love_letter_reward::route)
        .authed::<crate::love_letter_unlock::Unlock, _>(crate::love_letter_unlock::route)
        .authed::<crate::love_letter_data::LoveLetterData, _>(crate::love_letter_data::route)
        .authed::<crate::love_letter_data::LoveLetterLevelUp, _>(crate::love_letter_data::level_up)
        .authed::<crate::love_letter_gifts::RealizeGifts, _>(crate::love_letter_gifts::realize)
        .authed::<crate::love_letter_gifts::LetterContent, _>(crate::love_letter_gifts::content)
        .authed::<crate::player_assist::Request, _>(crate::player_assist::route)
        .authed::<crate::instagram_actions::Action, _>(crate::instagram_actions::action)
        .authed::<crate::instagram_actions::Comment, _>(crate::instagram_actions::comment)
        .authed::<crate::instagram_data::MessageRange, _>(crate::instagram_data::message_range)
        .authed::<crate::instagram_data::ChatData, _>(crate::instagram_data::chat_data)
        .authed::<crate::instagram_data::ChatReply, _>(crate::instagram_data::chat_reply)
        .authed::<crate::instagram_data::ReadTip, _>(crate::instagram_data::read_tip)
        .authed::<crate::reflux::Data, _>(crate::reflux::data)
        .authed::<crate::reflux::Sign, _>(crate::reflux::sign)
        .authed::<crate::reflux::PointAward, _>(crate::reflux::point_award)
        .authed::<crate::ship_build_retire::Build, _>(crate::ship_build_retire::build)
        .authed::<crate::ship_build_retire::Retire, _>(crate::ship_build_retire::retire)
        .authed::<crate::instagram_unlock::Unlock, _>(crate::instagram_unlock::unlock);
    let router = router
        .authed::<crate::playroom::RoomList, _>(crate::playroom::room_list)
        .authed::<crate::playroom::RoomInfo, _>(crate::playroom::room_info)
        .authed::<crate::playroom::CreateRoom, _>(crate::playroom::create_room)
        .authed::<crate::playroom::JoinRoom, _>(crate::playroom::join_room)
        .authed::<crate::playroom::SwitchViewer, _>(crate::playroom::switch_viewer)
        .authed::<crate::playroom::ExitRoom, _>(crate::playroom::exit_room)
        .authed::<crate::playroom::Kick, _>(crate::playroom::kick)
        .authed::<crate::playroom::Ready, _>(crate::playroom::ready)
        .authed::<crate::playroom_actions::StartGame, _>(crate::playroom_actions::start_game)
        .authed::<crate::playroom_actions::MatchReady, _>(crate::playroom_actions::match_ready)
        .authed::<crate::playroom_actions::Invite, _>(crate::playroom_actions::invite)
        .authed_with_pushes::<crate::playroom_actions::SendChat, _>(
            crate::playroom_actions::send_chat,
        )
        .authed::<crate::playroom_extended::Rank, _>(crate::playroom_extended::rank)
        .authed::<crate::playroom_extended::SceneLoad, _>(crate::playroom_extended::scene_load)
        .authed::<crate::playroom_extended::ChangeViewDress, _>(
            crate::playroom_extended::change_view_dress,
        )
        .authed::<crate::playroom_extended::CheaterOperate, _>(
            crate::playroom_extended::cheater_operate,
        )
        .authed::<crate::playroom_extended::CheaterReconnect, _>(
            crate::playroom_extended::cheater_reconnect,
        )
        .authed::<crate::playroom_extended::CheaterCancelDelegate, _>(
            crate::playroom_extended::cheater_cancel_delegate,
        )
        .authed::<crate::auctiongame_packets::SelectEvent, _>(
            crate::auctiongame_packets::select_event,
        )
        .authed::<crate::auctiongame_packets::Bid, _>(crate::auctiongame_packets::bid)
        .authed::<crate::auctiongame_economy::PreorderBox, _>(
            crate::auctiongame_economy::preorder_box,
        )
        .authed::<crate::auctiongame_economy::OpenBox, _>(crate::auctiongame_economy::open_box)
        .authed::<crate::auctiongame_economy::ShowMatchWarning, _>(
            crate::auctiongame_economy::show_match_warning,
        )
        .authed::<crate::auctiongame_economy::GetRelief, _>(crate::auctiongame_economy::get_relief)
        .authed::<crate::auctiongame_social::Forfeit, _>(crate::auctiongame_social::forfeit)
        .authed_with_pushes::<crate::auctiongame_social::Emoji, _>(crate::auctiongame_social::emoji)
        .authed::<crate::auctiongame_social::SwitchEmoji, _>(
            crate::auctiongame_social::switch_emoji,
        )
        .authed_with_pushes::<crate::auctiongame_social::QuickMatch, _>(
            crate::auctiongame_social::quick_match,
        )
        .authed::<crate::auctiongame_status::MatchingReconnect, _>(
            crate::auctiongame_status::matching_reconnect,
        )
        .authed::<crate::auctiongame_status::Init, _>(crate::auctiongame_status::init)
        .authed::<crate::challenge2_packets::Initial, _>(crate::challenge2_packets::initial)
        .authed::<crate::challenge2_packets::Info, _>(crate::challenge2_packets::info);
    let router = router
        .authed::<crate::challenge_requests::ChallengeReset, _>(
            crate::challenge_requests::reset_challenge,
        )
        .authed::<crate::challenge_requests::LimitChallengeInfo, _>(
            crate::challenge_requests::limit_challenge_info,
        )
        .authed::<crate::challenge_requests::LimitChallengeAward, _>(
            crate::challenge_requests::limit_challenge_award,
        )
        .authed::<crate::challenge_requests::EducateRequest, _>(
            crate::challenge_requests::educate_request,
        )
        .authed::<crate::educate_actions::ExecutePlans, _>(crate::educate_actions::execute_plans)
        .authed::<crate::educate_actions::MapSite, _>(crate::educate_actions::map_site)
        .authed::<crate::educate_actions::UpgradeFavor, _>(crate::educate_actions::upgrade_favor)
        .authed::<crate::educate_actions::TriggerEnd, _>(crate::educate_actions::trigger_end);
    let router = router
        .authed::<crate::educate_queries::GetEndings, _>(crate::educate_queries::get_endings)
        .authed::<crate::educate_queries::SubmitPlans, _>(crate::educate_queries::submit_plans)
        .authed::<crate::educate_queries::GetEvents, _>(crate::educate_queries::get_events)
        .authed::<crate::educate_queries::TriggerEvent, _>(crate::educate_queries::trigger_event);
    let router = router
        .authed::<crate::educate_lifecycle::SetTarget, _>(crate::educate_lifecycle::set_target)
        .authed::<crate::educate_lifecycle::SubmitTask, _>(crate::educate_lifecycle::submit_task)
        .authed::<crate::educate_lifecycle::TriggerSpecEvent, _>(
            crate::educate_lifecycle::trigger_spec_event,
        )
        .authed::<crate::educate_lifecycle::Reset, _>(crate::educate_lifecycle::reset);
    let router = router
        .authed::<crate::educate_packets::SetCallName, _>(crate::educate_packets::set_call_name)
        .authed::<crate::educate_packets::Shopping, _>(crate::educate_packets::shopping)
        .authed::<crate::educate_packets::GetTargetAward, _>(
            crate::educate_packets::get_target_award,
        )
        .authed::<crate::educate_packets::AddTaskProgress, _>(
            crate::educate_packets::add_task_progress,
        )
        .authed::<crate::educate_packets::AddExtraAttr, _>(crate::educate_packets::add_extra_attr)
        .authed::<crate::educate_packets::ChangeCharacter, _>(
            crate::educate_packets::change_character,
        )
        .authed::<crate::educate_packets::GetShopData, _>(crate::educate_packets::get_shop_data)
        .authed::<crate::educate_packets::GetRandomOptions, _>(
            crate::educate_packets::get_random_options,
        )
        .authed::<crate::educate_packets::Refresh, _>(crate::educate_packets::refresh)
        .authed::<crate::educate_packets::BuyCollect, _>(crate::educate_packets::buy_collect);
    let router = router
        .authed::<crate::new_educate::Request, _>(crate::new_educate::request)
        .authed::<crate::new_educate::GetEndings, _>(crate::new_educate::get_endings)
        .authed::<crate::new_educate::SelectEnding, _>(crate::new_educate::select_ending)
        .authed::<crate::new_educate::Reset, _>(crate::new_educate::reset)
        .authed::<crate::new_educate::SetCall, _>(crate::new_educate::set_call)
        .authed::<crate::new_educate::MainEvent, _>(crate::new_educate::main_event)
        .authed::<crate::new_educate::Assess, _>(crate::new_educate::assess)
        .authed::<crate::new_educate::GetTopics, _>(crate::new_educate::get_topics);
    let router = router
        .authed::<crate::new_educate_final::UpgradeEntry, _>(
            crate::new_educate_final::upgrade_entry,
        )
        .authed::<crate::new_educate_final::GiveUpEntryUpgrade, _>(
            crate::new_educate_final::give_up_entry_upgrade,
        )
        .authed::<crate::new_educate_final::GetChoose, _>(crate::new_educate_final::get_choose)
        .authed::<crate::world_state::WorldState, _>(crate::world_state::route)
        .authed::<crate::world_boss::WorldBoss, _>(crate::world_boss::route)
        .authed::<crate::world_boss::OtherBosses, _>(crate::world_boss::other_bosses)
        .authed::<crate::world_boss::DamageRank, _>(crate::world_boss::damage_rank)
        .authed::<crate::world_boss::Support, _>(crate::world_boss::support)
        .authed::<crate::world_boss::SubmitAward, _>(crate::world_boss::submit_award)
        .authed::<crate::world_boss::Overtime, _>(crate::world_boss::overtime)
        .authed::<crate::world_boss::CheckState, _>(crate::world_boss::check_state)
        .authed::<crate::world_boss::CacheHp, _>(crate::world_boss::cache_hp)
        .authed::<crate::world_boss::SwitchArchives, _>(crate::world_boss::switch_archives)
        .authed::<crate::world_boss_extra::OtherFormation, _>(
            crate::world_boss_extra::other_formation,
        )
        .authed::<crate::world_boss_extra::Activate, _>(crate::world_boss_extra::activate)
        .authed::<crate::world_boss_extra::AutoBattle, _>(crate::world_boss_extra::auto_battle)
        .authed::<crate::world_boss_extra::StopAutoBattle, _>(
            crate::world_boss_extra::stop_auto_battle,
        )
        .authed::<crate::world_economy::WorldItemUse, _>(crate::world_economy::use_item)
        .authed::<crate::world_economy::WorldPortRequest, _>(crate::world_economy::port_request)
        .authed::<crate::world_economy::WorldPortShopping, _>(crate::world_economy::shopping)
        .authed_silent::<crate::world_economy::WorldFleetChange, _>(
            crate::world_economy::fleet_change,
        );
    let router = router
        .authed::<crate::world_port_tasks::WorldShipRepair, _>(crate::world_port_tasks::repair)
        .authed::<crate::world_port_tasks::WorldFleetRedeploy, _>(crate::world_port_tasks::redeploy)
        .authed::<crate::world_port_tasks::WorldDailyTasks, _>(crate::world_port_tasks::daily_tasks)
        .authed::<crate::world_port_tasks::WorldTriggerDailyTasks, _>(
            crate::world_port_tasks::trigger_daily_tasks,
        );
    let router = router
        .authed::<crate::world_state::WorldActivate, _>(crate::world_state::activate)
        .authed::<crate::world_state::WorldMapOp, _>(move |ctx, commander, request| {
            crate::world_state::map_op(ctx, commander, request, gm_enabled)
        })
        .authed::<crate::world_state::WorldMapReq, _>(crate::world_state::map_request)
        .authed::<crate::world_state::WorldStaminaExchange, _>(
            crate::world_state::stamina_exchange,
        );
    let router = router
        .authed::<crate::world_tasks::WorldEvent, _>(crate::world_tasks::event)
        .authed::<crate::world_tasks::WorldKill, _>(crate::world_tasks::kill)
        .authed::<crate::world_tasks::WorldTriggerTask, _>(crate::world_tasks::trigger)
        .authed::<crate::world_tasks::WorldSubmitTask, _>(crate::world_tasks::submit)
        .authed::<crate::world_meta::WorldBossType, _>(crate::world_meta::boss_type)
        .authed::<crate::world_meta::WorldAchieve, _>(crate::world_meta::achieve)
        .authed::<crate::world_meta::MetaPointData, _>(crate::world_meta::meta_point_data)
        .authed::<crate::world_meta::MetaPointAward, _>(crate::world_meta::meta_point_award);
    let router = router
        .authed::<NewEducateExtraDrop, _>(crate::new_educate_packets::extra_drop)
        .authed::<NewEducateEnterAssess, _>(crate::new_educate_packets::enter_assess)
        .authed::<NewEducateMap, _>(crate::new_educate_packets::get_map)
        .authed::<NewEducateMapNormal, _>(crate::new_educate_packets::map_normal)
        .authed::<NewEducateMapEvent, _>(crate::new_educate_packets::map_event)
        .authed::<NewEducateShopping, _>(crate::new_educate_packets::shopping)
        .authed::<NewEducateMapShip, _>(crate::new_educate_packets::map_ship)
        .authed::<NewEducateUpgradeNormal, _>(crate::new_educate_packets::upgrade_normal)
        .authed::<NewEducateRefreshShop, _>(crate::new_educate_packets::refresh_shop)
        .authed::<NewEducateSelectMind, _>(crate::new_educate_packets::select_mind)
        .authed::<NewEducateRefresh, _>(crate::new_educate_packets::refresh)
        .authed::<NewEducateGiveUpChoice, _>(crate::new_educate_packets::give_up_choice);
    let router = router
        .authed::<crate::new_educate_choices::SelectTopic, _>(
            crate::new_educate_choices::select_topic,
        )
        .authed::<crate::new_educate_choices::GetTalents, _>(
            crate::new_educate_choices::get_talents,
        )
        .authed::<crate::new_educate_choices::RefreshTalent, _>(
            crate::new_educate_choices::refresh_talent,
        )
        .authed::<crate::new_educate_choices::SelectTalent, _>(
            crate::new_educate_choices::select_talent,
        )
        .authed::<crate::new_educate_choices::RequestChoices, _>(
            crate::new_educate_choices::request_choices,
        )
        .authed::<crate::new_educate_choices::MakeChoice, _>(
            crate::new_educate_choices::make_choice,
        )
        .authed::<crate::new_educate_choices::RefreshChoice, _>(
            crate::new_educate_choices::refresh_choice,
        )
        .authed::<crate::new_educate_choices::ReplaceTarot, _>(
            crate::new_educate_choices::replace_tarot,
        )
        .authed::<crate::new_educate_flow::ChangePhase, _>(crate::new_educate_flow::change_phase)
        .authed::<crate::new_educate_flow::UpgradeFavor, _>(crate::new_educate_flow::upgrade_favor)
        .authed::<crate::new_educate_flow::TriggerNode, _>(crate::new_educate_flow::trigger_node)
        .authed::<crate::new_educate_flow::ClearNodeChain, _>(
            crate::new_educate_flow::clear_node_chain,
        )
        .authed::<crate::new_educate_flow::Schedule, _>(crate::new_educate_flow::schedule)
        .authed::<crate::new_educate_flow::NextPlan, _>(crate::new_educate_flow::next_plan)
        .authed::<crate::new_educate_flow::UpgradePlan, _>(crate::new_educate_flow::upgrade_plan)
        .authed::<crate::new_educate_flow::SkipSchedule, _>(crate::new_educate_flow::skip_schedule);
    let router = crate::city_rebuild::router(router);
    let router = crate::mini_game::router(router);
    let router = crate::mini_game_rank::router(router);
    let router = crate::game_room_coin::router(router);
    let router = crate::mini_game_shop::router(router);
    let router = crate::feast_data::router(router);
    router.authed::<crate::game_room_settlement::Settlement, _>(crate::game_room_settlement::route)
}

fn skin(ctx: &Ctx<'_>, commander: Commander, req: Cs12202) -> Option<Sc12203> {
    use crate::ship_skin::{ShipFacts, SkinError, validate};
    let snapshot = ctx.snapshot?;
    let state = ctx.player_state?;
    let owned_skins = Roster::new(snapshot, ctx.grant, &Default::default())
        .owned_skin_ids(ctx.clock.unix_seconds())?;
    let result = state.write(Some(commander.0), |doc| {
        let roster = Roster::new(snapshot, ctx.grant, doc);
        let ship = roster.ship(req.ship_id);
        let mut owned = owned_skins;
        if let Some(skin) = ctx.gamedata.and_then(|data| data.skin(req.skin_id))
            && (skin.skin_type == Some(3)
                || (skin.skin_type == Some(1) && ship.as_ref().is_some_and(|s| s.proposed)))
        {
            owned.insert(req.skin_id);
        }
        let shadows = ship
            .as_ref()
            .map(|s| s.owned_phantoms.clone())
            .unwrap_or_default();
        let group = ship.as_ref().and_then(|s| {
            ctx.gamedata?
                .ship_template(s.template_id)
                .map(|template| template.group_type)
        });
        let default_skin = ship
            .as_ref()
            .and_then(|s| ctx.gamedata?.ship_statistics(s.template_id)?.skin_id);
        let skin_id = if req.skin_id != 0 && default_skin == Some(req.skin_id) {
            0
        } else {
            req.skin_id
        };
        if let (Some(data), Some(group), Some(skin)) = (
            ctx.gamedata,
            group,
            ctx.gamedata.and_then(|data| data.skin(skin_id)),
        ) && skin.ship_group == group
            && skin.skin_type == Some(2)
            && roster
                .ship_bytes(req.ship_id)
                .and_then(|bytes| Shipinfo::decode(bytes.as_slice()).ok())
                .is_some_and(|ship| crate::ship_skin::remoulded(data, group, &ship))
        {
            owned.insert(skin_id);
        }
        let facts = ShipFacts {
            owned: ship.is_some() && roster.owned_ids().contains(&req.ship_id),
            ship_group: group.unwrap_or(0),
            owned_skin_ids: &owned,
            valid_shadow_ids: &shadows,
        };
        validate(req.ship_id, skin_id, req.skin_shadow, &facts, |id| {
            let data = ctx.gamedata?;
            let skin = data.skin(id)?;
            let group = group?;
            if skin.ship_group == group {
                return Some(group);
            }
            let shared = data
                .ship_group(group)?
                .share_group_id
                .clone()
                .and_then(|value| crate::gamedata::value_entries_from(value).ok())
                .unwrap_or_default()
                .iter()
                .filter_map(|value| value.as_u64().and_then(|id| u32::try_from(id).ok()))
                .collect::<Vec<_>>();
            let view = ship.as_ref()?;
            crate::ship_skin::shared_skin_allowed(
                &shared,
                skin.ship_group,
                skin.skin_type.unwrap_or_default(),
                view.intimacy,
                view.proposed,
            )
            .then_some(group)
        })?;
        if req.skin_shadow == 0 {
            if let Some(previous) = doc.ship_skins.get(&req.ship_id)
                && previous.skin_shadow != 0
            {
                doc.ship_shadow_skins
                    .entry(req.ship_id)
                    .or_default()
                    .entry(previous.skin_shadow)
                    .or_insert(previous.skin_id);
            }
            doc.ship_skins.insert(
                req.ship_id,
                crate::player::document::ShipSkin {
                    skin_id,
                    skin_shadow: 0,
                },
            );
        } else {
            doc.ship_shadow_skins
                .entry(req.ship_id)
                .or_default()
                .insert(req.skin_shadow, skin_id);
        }
        Ok::<_, SkinError>(())
    })?;
    Some(Sc12203 {
        result: match result {
            Ok(()) => 0,
            Err(StoreError::Rejected(e)) => e.into(),
            Err(StoreError::Persist(_)) => SkinError::Persistence.into(),
        },
    })
}

fn random_update(
    ctx: &Ctx<'_>,
    commander: Commander,
    change: impl FnOnce(
        &mut crate::random_flagship::RandomFlagship,
        &crate::random_flagship::RandomFlagshipFacts,
    ) -> Result<(), crate::random_flagship::RandomFlagshipError>,
) -> Option<u32> {
    use crate::random_flagship::{RandomFlagshipError, RandomFlagshipFacts, validate};
    let snapshot = ctx.snapshot?;
    let result = ctx.player_state?.write(Some(commander.0), |doc| {
        let roster = Roster::new(snapshot, ctx.grant, doc);
        let owned_ships = roster.owned_ids().clone();
        let owned_phantoms = owned_ships
            .iter()
            .flat_map(|id| {
                roster.ship(*id).into_iter().flat_map(move |ship| {
                    ship.owned_phantoms
                        .into_iter()
                        .map(move |shadow| (*id, shadow))
                })
            })
            .collect();
        let facts = RandomFlagshipFacts {
            owned_ships,
            owned_phantoms,
        };
        let mut next = doc.random_flagship.clone().unwrap_or_default();
        change(&mut next, &facts)?;
        validate(&next, &facts)?;
        doc.random_flagship = Some(next);
        Ok::<_, RandomFlagshipError>(())
    })?;
    Some(match result {
        Ok(()) => 0,
        Err(StoreError::Rejected(e)) => e.into(),
        Err(StoreError::Persist(_)) => RandomFlagshipError::PersistenceFailed.into(),
    })
}
fn enable(ctx: &Ctx<'_>, c: Commander, req: Cs12204) -> Option<Sc12205> {
    Some(Sc12205 {
        result: random_update(ctx, c, |v, _| {
            v.enabled = match req.flag {
                0 => false,
                1 => true,
                _ => return Err(crate::random_flagship::RandomFlagshipError::InvalidValue),
            };
            Ok(())
        })?,
    })
}
fn mode(ctx: &Ctx<'_>, c: Commander, req: Cs12206) -> Option<Sc12207> {
    Some(Sc12207 {
        result: random_update(ctx, c, |v, _| {
            v.mode = req.flag;
            Ok(())
        })?,
    })
}
fn ships(ctx: &Ctx<'_>, c: Commander, req: Cs12208) -> Option<Sc12209> {
    use crate::random_flagship::{RandomFlagshipError, RandomFlagshipShip};
    Some(Sc12209 {
        result: random_update(ctx, c, |v, facts| {
            if req.ship_shadow_list.is_empty() || req.ship_shadow_list.len() > 300 {
                return Err(RandomFlagshipError::InvalidValue);
            }
            if req.ship_shadow_list.iter().any(|item| item.value2 == 0) {
                v.ships.retain(|item| {
                    facts.owned_ships.contains(&item.ship_id)
                        && facts.owned_phantoms.contains(&(item.ship_id, item.shadow))
                });
            }
            for item in req.ship_shadow_list {
                if item.value2 > 1 {
                    return Err(RandomFlagshipError::InvalidValue);
                }
                let ship = RandomFlagshipShip {
                    ship_id: item.key,
                    shadow: item.value1,
                };
                if item.value2 == 1 {
                    if !v.ships.contains(&ship) {
                        v.ships.push(ship);
                    }
                } else {
                    v.ships.retain(|s| *s != ship);
                }
            }
            Ok(())
        })?,
    })
}
fn like(ctx: &Ctx<'_>, c: Commander, req: Cs17107) -> Option<Reply<Sc17108>> {
    use crate::ship_like::LikeError;
    let collection = ctx
        .snapshot
        .and_then(|s| Sc17001::decode(s.payload(17001)?).ok());
    let groups = collection.as_ref().map(|c| &c.ship_info_list);
    let owned_groups: Vec<u32> = ctx
        .snapshot
        .map(|snapshot| {
            let doc = Default::default();
            let roster = Roster::new(snapshot, ctx.grant, &doc);
            roster
                .owned_ids()
                .iter()
                .filter_map(|id| {
                    let ship = roster.ship(*id)?;
                    Some(ctx.gamedata?.ship_template(ship.template_id)?.group_type)
                })
                .collect()
        })
        .unwrap_or_default();
    let known = groups.is_some_and(|g| !g.is_empty()) || !owned_groups.is_empty();
    let original = groups
        .and_then(|g| g.iter().find(|g| g.id == req.ship_group_id))
        .cloned();
    let result = ctx.player_state?.write(Some(c.0), |doc| {
        if req.ship_group_id == 0
            || (known && original.is_none() && !owned_groups.contains(&req.ship_group_id))
        {
            return Err(LikeError::InvalidGroup);
        }
        doc.ship_likes.insert(req.ship_group_id);
        Ok(original.as_ref().is_none_or(|g| g.heart_flag == 0))
    })?;
    match result {
        Ok(increment) => {
            let mut info = original.unwrap_or(ShipStatisticsInfo {
                id: req.ship_group_id,
                ..Default::default()
            });
            info.heart_flag = 1;
            if increment {
                info.heart_count = info.heart_count.saturating_add(1);
            }
            Some(Reply::from(Sc17108 { result: 0 }).with_push(17004, &Sc17004 { ship_info: info }))
        }
        Err(error) => Some(Reply::from(Sc17108 {
            result: match error {
                StoreError::Rejected(e) => e.into(),
                StoreError::Persist(_) => LikeError::PersistenceFailed.into(),
            },
        })),
    }
}

fn total(ctx: &Ctx<'_>, c: Commander, req: Cs11800) -> Option<Sc11801> {
    if req.r#type != 0 {
        return None;
    }
    let snapshot = ctx.snapshot?;
    snapshot.authenticated_profile(c.0)?;
    let count = |doc: &crate::player::document::PlayerDocument| {
        Roster::new(snapshot, ctx.grant, doc).owned_ids().len()
    };
    let count = match ctx.player_state {
        Some(state) => state.read(Some(c.0), count)?,
        None => count(&Default::default()),
    };
    let count = count.try_into().ok()?;
    Some(Sc11801 { ship_count: count })
}
fn batch(ctx: &Ctx<'_>, c: Commander, req: Cs12212) -> Option<Sc12213> {
    let snapshot = ctx.snapshot?;
    let ids = ctx.player_state?.read(Some(c.0), |doc| {
        let roster = Roster::new(snapshot, ctx.grant, doc);
        let known = crate::ship_count::known_research_ships(
            snapshot.payload(63100),
            doc.technology_research.as_ref(),
        );
        let mut progress = crate::ship_count::phantom_progress(req.ship_id_list, |id| {
            roster.ship(id).is_some_and(|ship| {
                ctx.gamedata.map_or_else(
                    || known.contains(&id),
                    |data| {
                        data.ship_template(ship.template_id)
                            .is_some_and(|template| data.is_blueprint(template.group_type))
                    },
                )
            })
        });
        for item in &mut progress {
            item.value = doc.phantom_victories.get(&item.key).copied().unwrap_or(0);
        }
        progress
    })?;
    Some(Sc12213 {
        ship_count_list: ids,
    })
}
fn rename(ctx: &Ctx<'_>, c: Commander, req: Cs11007) -> Option<Sc11008> {
    use crate::player_rename::{RenameError, RenameFacts, RenameRules, evaluate_with_rules};
    let snapshot = ctx.snapshot?;
    let profile = snapshot.authenticated_profile(c.0)?;
    let login = Sc11003::decode(snapshot.payload(11003)?).ok()?;
    let snapshot_deadline = login
        .cd_list
        .iter()
        .find(|cd| cd.key == 1)
        .map(|cd| cd.timestamp)
        .unwrap_or(0);
    let forced_snapshot = login.flag_list.contains(&1_000_010);
    let inventory = crate::inventory::Inventory::from_login(
        snapshot.payload(11003)?,
        snapshot.payload(15001)?,
    )?;
    let rules = RenameRules::from_gamedata(ctx.gamedata);
    let result = ctx.player_state?.write(Some(c.0), |doc| {
        let commander = doc.commander.clone().unwrap_or_default();
        let ledger = doc.inventory.clone().unwrap_or_default();
        let facts = RenameFacts {
            current_name: commander.name.as_deref().unwrap_or(&login.name),
            last_renamed_at: commander.renamed_at,
            level: profile.level,
            inventory: &inventory,
            ledger: &ledger,
        };
        let plan = if req.r#type == 2 {
            if !commander.forced_rename_pending.unwrap_or(forced_snapshot)
                || !crate::player_rename::valid_name(&req.name)
                || req.name == facts.current_name
            {
                return Err(RenameError::UnsupportedType);
            }
            crate::player_rename::RenamePlan {
                new_name: req.name.clone(),
                new_ledger: ledger,
                renamed_at: commander.renamed_at,
            }
        } else {
            if req.r#type == 1
                && commander.renamed_at == 0
                && crate::player_rename::snapshot_cooldown_active(
                    snapshot_deadline,
                    ctx.clock.unix_seconds(),
                )
            {
                return Err(RenameError::Cooldown);
            }
            evaluate_with_rules(
                &facts,
                req.r#type,
                &req.name,
                ctx.clock.unix_seconds(),
                &rules,
            )?
        };
        doc.commander = Some(crate::player::document::Commander {
            name: Some(plan.new_name),
            renamed_at: plan.renamed_at,
            forced_rename_pending: if req.r#type == 2 {
                Some(false)
            } else {
                commander.forced_rename_pending
            },
            flagship_skin_id: commander.flagship_skin_id,
        });
        doc.inventory = Some(plan.new_ledger);
        Ok::<_, RenameError>(())
    })?;
    Some(Sc11008 {
        result: match result {
            Ok(()) => 0,
            Err(StoreError::Rejected(e)) => e.into(),
            Err(StoreError::Persist(_)) => RenameError::PersistFailed.into(),
        },
    })
}
