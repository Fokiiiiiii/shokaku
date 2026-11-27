use super::exercise;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArenaShopState {
    pub reset_at: u32,
    pub refreshes: u32,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dorm3dState {
    #[serde(default)]
    pub daily_vigor_day: u32,
    #[serde(default)]
    pub daily_vigor_used: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weekly_task: Option<Dorm3dWeeklyTask>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub gifts: BTreeMap<u32, [u32; 2]>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub furniture: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub livingarea_covers: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rooms: BTreeMap<u32, Vec<u8>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ships: BTreeMap<u32, Vec<u8>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ins: BTreeMap<u32, Vec<u8>>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dorm3dWeeklyTask {
    pub id: u32,
    pub progress: u32,
    pub last_day: u32,
    pub week: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ShipProgress {
    pub name: String,
    pub rename_time: u32,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Membership {
    NotJoined,
    Joined,
    Unknown,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShipSkin {
    pub skin_id: u32,
    pub skin_shadow: u32,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillAcademyState {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub lessons: BTreeMap<u32, SkillLesson>,
    #[serde(default)]
    pub quick_finish_day: u32,
    #[serde(default)]
    pub quick_finishes: u32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillLesson {
    pub ship_id: u32,
    pub skill_id: u32,
    pub item_id: u32,
    pub start_time: u32,
    pub finish_time: u32,
    pub exp: u32,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerDocument {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub support_shop: Option<SupportShopState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skill_academy: Option<SkillAcademyState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commander_manual: Option<crate::commander_manual::CommanderManualState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atelier: Option<crate::atelier::AtelierState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city_rebuild: Option<crate::city_rebuild::CityRebuildState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity_shop_purchases: Option<crate::activity_packets::ShopState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub month_shop: Option<crate::shop_misc::MonthShopState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity_boss_marks: Option<crate::activity_packets::BossMarks>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mini_game_shop: Option<crate::mini_game_shop::MiniGameShopState>,
    pub battle_packets: Option<crate::battle_packets::BattlePacketState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity_task_progress: Option<crate::activity_task_progress::Progress>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_packet_data: Option<crate::event_packet_data::EventPacketData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tasks: Option<crate::tasks::TaskState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaster_tickets: Option<crate::remaster_tickets::Tickets>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaster_awards: Option<crate::remaster_award::AwardState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chapter_elite: Option<crate::chapter_elite::EliteFleets>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "crate::chapter_packets::deserialize_session")]
    pub chapter_session: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub chapter_progress: BTreeMap<u32, Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chapter_auto_time: Option<crate::chapter_auto_time::AutoTime>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chapter_auto_ops: Option<crate::chapter_auto::AutoOps>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_creation: Option<crate::account_creation::AccountCreation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attire: Option<crate::attire_packets::AttireState>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cheater_marks: Vec<crate::cheater_mark::CheaterMark>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tutorial: Option<crate::tutorial::TutorialState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub equipment: Option<crate::equipment_upgrade::EquipmentState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spweapons: Option<crate::spweapon::SpWeaponState>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_equipment_upgrades: BTreeMap<u32, BTreeMap<u32, u32>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_equipment: BTreeMap<u32, BTreeMap<u32, u32>>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub retired_ships: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ship_builds: Vec<crate::ship_packets::BuildEntry>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_build_updates: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_max_level_updates: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_development: BTreeMap<u32, Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub main_tutorial: Option<crate::main_tutorial::MainTutorialState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub main_profile: Option<crate::main_profile::MainProfileState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gm: Option<crate::gm::GmProgress>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guide_progress: Option<crate::guide_progress::GuideProgress>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mailbox: Option<crate::mail_lists::Mailbox>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mail_storage_level: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compensation: Option<crate::compensation::CompensationState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub island: Option<crate::island_snapshot::IslandState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub island_task_refresh_legacy: Option<crate::island_task_refresh::RefreshState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub island_order_period: Option<crate::island_order_submit::PeriodState>,
    #[serde(default)]
    pub island_restaurant_day: u32,
    #[serde(default)]
    pub island_order_week: u32,
    #[serde(default)]
    pub island_feedback_day: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub island_task_refresh: Option<crate::island_packets::TaskRefreshState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub island_themes: Option<crate::island_social_extra::Themes>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub island_card_picture: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub island_card_social: Option<crate::island_card_social::Social>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub island_presence: Option<crate::island_presence::Presence>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub island_wild: Option<crate::island_wild::WildState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub island_cast: Option<crate::island_extra::Cast>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub island_invite_reset: Option<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub island_shop_seasons: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manga: Option<crate::manga::MangaState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appreciation: Option<crate::appreciation::AppreciationState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appreciation_version: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub surveys_done: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub coloring_awards: BTreeSet<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub love_letter: Option<crate::love_letter_data::LoveLetterState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instagram_chat: Option<crate::instagram_data::ChatState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instagram_posts: Option<crate::instagram_actions::PostState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_room_id: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme_lists: Option<crate::theme_lists::ThemeLists>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme_reports: Option<crate::backyard_theme_lifecycle::ThemeReports>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub commission_cancellations: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub commission_runs: BTreeMap<u32, crate::commission_run::CommissionRun>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commission_daily: Option<crate::commission_run::CommissionDaily>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub commission_starts: BTreeMap<u32, crate::player::commission_started::StartedCommission>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub commission_finished: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub commission_offers: BTreeMap<u32, Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chapter_auto_run: Option<crate::chapter_auto_run::AutoRun>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backyard: Option<crate::backyard_ops::BackyardState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backyard_pop: Option<crate::backyard_pop::BackyardPopState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guild_requests: Option<crate::guild_requests::GuildRequestState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guild_logistics: Option<crate::guild_logistics::GuildLogisticsState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guild_weekly_technology: Option<crate::guild_weekly_technology::GuildWeeklyTechnologyState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technology_research: Option<crate::technology_start::TechnologyResearchState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fleet_technology: Option<crate::fleet_technology::FleetTechnologyState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fleet_technology_attr_additions:
        Option<Vec<crate::fleet_technology::FleetTechnologyAttrAddition>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub friend_social: Option<crate::friend_social::FriendSocialState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub social_messages: Option<crate::social_chat::SocialMessageState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_educate: Option<crate::new_educate::NewEducateState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world: Option<crate::world_state::WorldProgress>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world_meta: Option<crate::world_meta::WorldMetaState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world_boss: Option<crate::world_boss::WorldBossState>,
    pub region: String,
    pub account_id: u32,
    pub commander_id: u32,
    pub exercise: exercise::ExerciseData,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exercise_npc: Option<crate::exercise_npc::Progress>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arena_shop: Option<ArenaShopState>,
    pub guild_membership: Membership,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guild: Option<GuildState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guild_member_actions: Option<crate::guild_member_packets::GuildMemberActions>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guild_wait_until: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guild_info: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guild_shop: Option<crate::guild_search_shop::GuildShopState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exercise_rivals: Option<Vec<exercise::RivalData>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_locks: BTreeMap<u32, bool>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_oaths: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oath_ship: Option<u32>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub oath_groups: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_preferences: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub meta_ship_repairs: BTreeMap<u32, Vec<u32>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub meta_ship_updates: BTreeMap<u32, Vec<u8>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub meta_tactics: BTreeMap<u32, crate::meta_character::MetaTacticsState>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_names: BTreeMap<u32, ShipProgress>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fleet_groups: Option<Vec<Vec<u8>>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_skins: BTreeMap<u32, ShipSkin>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_shadows: BTreeMap<u32, BTreeSet<u32>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub phantom_victories: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_shadow_skins: BTreeMap<u32, BTreeMap<u32, u32>>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub ship_likes: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub cryptolalia_unlocked: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub collection_awards: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_discussions: BTreeMap<u32, Vec<crate::ship_collection::Discussion>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ship_advancement: BTreeMap<u32, Vec<u8>>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub ship_advancement_removed: BTreeSet<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub equipment_skin_deltas: BTreeMap<u32, i64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub equipment_inventory_deltas: BTreeMap<u32, i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collected_build_slots: Option<Vec<Vec<u8>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship_evaluation: Option<crate::ship_evaluation::ShipEvaluationState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship_social: Option<crate::ship_social::ShipSocialState>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub equip_code_reports: BTreeMap<u32, u32>,
    #[serde(default)]
    pub arena_shop_refresh_day: u32,
    #[serde(default)]
    pub arena_shop_refreshes: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship_collection: Option<crate::ship_collection::ShipCollectionState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p17_social: Option<crate::p17_social::P17SocialState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub social_extra_packets: Option<crate::social_extra_packets::SocialExtraState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dorm3d: Option<Dorm3dState>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub dorm3d_events: BTreeMap<u32, BTreeMap<u32, u32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub random_flagship: Option<crate::random_flagship::RandomFlagship>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inventory: Option<crate::inventory::Ledger>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charge_state: Option<crate::charge_packets::ChargeState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub academy: Option<crate::naval_academy::AcademyState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handbook: Option<crate::tactical_lessons::HandbookState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secondary_password: Option<crate::secondary_password::SecondaryPasswordState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reflux: Option<crate::reflux::RefluxState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mini_games: Option<crate::mini_game::MiniGameState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub island_nodes: Option<crate::mini_game_shop::IslandNodesState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_server_shop: Option<crate::new_server_shop::Purchases>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity_extra: Option<crate::activity_extra_packets::ActivityExtraState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playroom: Option<crate::playroom::PlayRoomState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playroom_actions: Option<crate::playroom_actions::PlayRoomActionsState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cheater_tavern: Option<crate::playroom_extended::CheaterTavernState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auction_game: Option<crate::auctiongame_packets::AuctionGameState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auction_game_economy: Option<crate::auctiongame_economy::AuctionGameEconomyState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auction_game_social: Option<crate::auctiongame_social::AuctionGameSocialState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub challenge2: Option<crate::challenge2_packets::Challenge2State>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_challenge: Option<crate::challenge_requests::LimitChallengeState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub educate: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub educate_character: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_room_push: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_room_month: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_room_coin_week: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity_permanent: Option<crate::activity_permanent::PermanentState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gm_event: Option<crate::gm_event::EventState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regular_build_exchange_count: Option<u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub regular_build_exchange_ships: BTreeMap<u32, Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship_build_queue: Option<crate::ship_build_retire::BuildQueue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship_equipment_build: Option<crate::ship_equipment_build_quick::ShipEquipmentState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commander: Option<Commander>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meowfficer: Option<MeowfficerState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coloring: Option<crate::coloring_packets::ColoringState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meowfficer_economy: Option<MeowfficerEconomy>,
    #[serde(
        default = "default_schema_version",
        skip_serializing_if = "is_default_schema_version"
    )]
    pub schema_version: u32,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SupportShopState {
    #[serde(default)]
    pub month: u32,
    #[serde(default)]
    pub requisition_count: u32,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub medal_purchases: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ships: BTreeMap<u32, Vec<u8>>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildState {
    pub id: u32,
    pub faction: u32,
    pub policy: u32,
    pub name: String,
    pub manifesto: String,
    #[serde(default)]
    pub announce: String,
    #[serde(default)]
    pub change_faction_cd: u32,
    pub created_at: u32,
    pub commander_name: String,
    pub commander_level: u32,
    pub commander_adv: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chat: Vec<crate::guild_chat::GuildChatMessage>,
}

impl GuildState {
    pub const MAX_MANIFESTO_CHARS: usize = 200;

    pub fn valid(&self) -> bool {
        self.id > 0
            && matches!(self.faction, 1 | 2)
            && matches!(self.policy, 1 | 2)
            && valid_guild_text(&self.name, 20)
            && valid_guild_text(&self.manifesto, Self::MAX_MANIFESTO_CHARS)
            && self.announce.chars().count() <= Self::MAX_MANIFESTO_CHARS
            && !self.announce.chars().any(char::is_control)
            && valid_guild_text(&self.commander_name, 20)
            && self.commander_level > 0
            && self.commander_adv.chars().count() <= 200
            && self.chat.len() <= crate::guild_chat::MAX_CHAT_MESSAGES
            && self
                .chat
                .iter()
                .all(crate::guild_chat::GuildChatMessage::valid)
    }
}

fn valid_guild_text(value: &str, max_chars: usize) -> bool {
    let count = value.chars().count();
    count > 0 && count <= max_chars && !value.chars().any(char::is_control)
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Commander {
    pub name: Option<String>,
    pub renamed_at: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forced_rename_pending: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flagship_skin_id: Option<u32>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeowfficerEconomy {
    pub purchase: crate::meowfficer_economy::PurchaseState,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeowfficerState {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub commanders: BTreeMap<u32, Meowfficer>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boxes: Vec<MeowfficerBox>,
    #[serde(default)]
    pub usage_count: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub presets: Vec<MeowfficerPreset>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home: Option<MeowfficerHome>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Meowfficer {
    pub template_id: u32,
    pub level: u32,
    pub exp: u32,
    pub is_locked: u32,
    #[serde(default)]
    pub ability: Vec<u32>,
    #[serde(default)]
    pub ability_origin: Vec<u32>,
    #[serde(default)]
    pub talent_choices: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ability_choices: Vec<u32>,
    pub ability_time: u32,
    #[serde(default)]
    pub skill: Vec<MeowfficerSkill>,
    pub used_pt: u32,
    #[serde(default)]
    pub name: String,
    pub rename_time: u32,
    pub home_clean_time: Option<u32>,
    pub home_play_time: Option<u32>,
    pub home_feed_time: Option<u32>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeowfficerSkill {
    pub id: u32,
    pub level: u32,
    pub exp: u32,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeowfficerBox {
    pub id: u32,
    pub pool_id: u32,
    pub finish_time: u32,
    pub begin_time: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_template: Option<u32>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeowfficerPreset {
    pub id: u32,
    #[serde(default)]
    pub renamed_at: u32,
    #[serde(default)]
    pub commander_ids: Vec<u32>,
    pub name: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeowfficerHome {
    #[serde(default)]
    pub scene_open: bool,
    #[serde(default)]
    pub op_days: [u64; 3],
    pub level: u32,
    pub exp: u32,
    pub clean: u32,
    #[serde(default)]
    pub slots: Vec<MeowfficerHomeSlot>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeowfficerHomeSlot {
    pub id: u32,
    pub op_flag: u32,
    pub exp_time: u32,
    pub commander_id: u32,
    pub style: u32,
    pub commander_level: Option<u32>,
    pub commander_exp: Option<u32>,
    pub cache_exp: u32,
}

fn default_schema_version() -> u32 {
    1
}

fn is_default_schema_version(version: &u32) -> bool {
    *version == 1
}

impl Default for PlayerDocument {
    fn default() -> Self {
        Self {
            support_shop: None,
            skill_academy: None,
            commander_manual: None,
            atelier: None,
            city_rebuild: None,
            activity_shop_purchases: None,
            month_shop: None,
            activity_boss_marks: None,
            mini_game_shop: None,
            activity_extra: None,
            battle_packets: None,
            activity_task_progress: None,
            event_packet_data: None,
            tasks: None,
            remaster_tickets: None,
            remaster_awards: None,
            account_creation: None,
            attire: None,
            cheater_marks: Vec::new(),
            tutorial: None,
            main_tutorial: None,
            main_profile: None,
            gm: None,
            guide_progress: None,
            mailbox: None,
            mail_storage_level: None,
            compensation: None,
            backyard: None,
            backyard_pop: None,
            theme_lists: None,
            theme_reports: None,
            equipment: None,
            spweapons: None,
            ship_equipment_upgrades: BTreeMap::new(),
            ship_equipment: BTreeMap::new(),
            retired_ships: BTreeSet::new(),
            ship_builds: Vec::new(),
            ship_build_updates: BTreeMap::new(),
            ship_max_level_updates: BTreeMap::new(),
            ship_development: BTreeMap::new(),
            guild_requests: None,
            guild_logistics: None,
            guild_weekly_technology: None,
            technology_research: None,
            fleet_technology: None,
            fleet_technology_attr_additions: None,
            friend_social: None,
            social_messages: None,
            new_educate: None,
            world: None,
            world_meta: None,
            world_boss: None,
            island: None,
            island_task_refresh_legacy: None,
            island_order_period: None,
            island_restaurant_day: 0,
            island_order_week: 0,
            island_feedback_day: 0,
            island_task_refresh: None,
            island_themes: None,
            island_card_picture: None,
            island_card_social: None,
            island_presence: None,
            island_wild: None,
            island_cast: None,
            island_invite_reset: None,
            island_shop_seasons: BTreeMap::new(),
            manga: None,
            appreciation: None,
            appreciation_version: None,
            surveys_done: BTreeSet::new(),
            coloring_awards: BTreeSet::new(),
            love_letter: None,
            instagram_chat: None,
            instagram_posts: None,
            chapter_auto_time: None,
            chapter_auto_ops: None,
            chapter_elite: None,
            chapter_session: None,
            chapter_progress: BTreeMap::new(),
            commission_cancellations: BTreeSet::new(),
            commission_runs: BTreeMap::new(),
            commission_daily: None,
            commission_starts: BTreeMap::new(),
            commission_finished: BTreeSet::new(),
            commission_offers: BTreeMap::new(),
            chapter_auto_run: None,
            chat_room_id: None,
            region: String::new(),
            account_id: 0,
            commander_id: 0,
            exercise: exercise::ExerciseData::default(),
            exercise_npc: None,
            arena_shop: None,
            guild_membership: Membership::NotJoined,
            guild: None,
            guild_member_actions: None,
            guild_wait_until: None,
            guild_info: None,
            guild_shop: None,
            exercise_rivals: None,
            ship_locks: BTreeMap::new(),
            ship_oaths: BTreeMap::new(),
            oath_ship: None,
            oath_groups: BTreeSet::new(),
            ship_preferences: BTreeMap::new(),
            meta_ship_repairs: BTreeMap::new(),
            meta_ship_updates: BTreeMap::new(),
            meta_tactics: BTreeMap::new(),
            ship_names: BTreeMap::new(),
            fleet_groups: None,
            ship_skins: BTreeMap::new(),
            ship_shadows: BTreeMap::new(),
            phantom_victories: BTreeMap::new(),
            ship_shadow_skins: BTreeMap::new(),
            ship_likes: BTreeSet::new(),
            ship_advancement: BTreeMap::new(),
            ship_advancement_removed: BTreeSet::new(),
            equipment_skin_deltas: BTreeMap::new(),
            equipment_inventory_deltas: BTreeMap::new(),
            collected_build_slots: None,
            ship_social: None,
            cryptolalia_unlocked: BTreeSet::new(),
            collection_awards: BTreeMap::new(),
            ship_discussions: BTreeMap::new(),
            equip_code_reports: BTreeMap::new(),
            arena_shop_refresh_day: 0,
            arena_shop_refreshes: 0,
            ship_collection: None,
            p17_social: None,
            ship_evaluation: None,
            social_extra_packets: None,
            dorm3d: None,
            dorm3d_events: BTreeMap::new(),
            random_flagship: None,
            inventory: None,
            charge_state: None,
            academy: None,
            handbook: None,
            secondary_password: None,
            reflux: None,
            mini_games: None,
            island_nodes: None,
            new_server_shop: None,
            playroom: None,
            playroom_actions: None,
            cheater_tavern: None,
            auction_game: None,
            auction_game_economy: None,
            auction_game_social: None,
            challenge2: None,
            limit_challenge: None,
            educate: None,
            educate_character: None,
            game_room_push: None,
            game_room_month: None,
            game_room_coin_week: None,
            activity_permanent: None,
            gm_event: None,
            regular_build_exchange_count: None,
            regular_build_exchange_ships: BTreeMap::new(),
            ship_build_queue: None,
            ship_equipment_build: None,
            commander: None,
            meowfficer: None,
            coloring: None,
            meowfficer_economy: None,
            schema_version: 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_and_new_fields_round_trip() {
        let legacy = r#"{"region":"JP","account_id":1,"commander_id":1,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#;
        let mut doc: PlayerDocument = serde_json::from_str(legacy).unwrap();
        assert_eq!(doc.schema_version, 1);
        let empty = serde_json::to_value(&doc).unwrap();
        for field in [
            "ship_skins",
            "ship_likes",
            "random_flagship",
            "inventory",
            "commander",
            "schema_version",
        ] {
            assert!(empty.get(field).is_none());
        }
        doc.ship_skins.insert(
            7,
            ShipSkin {
                skin_id: 9,
                skin_shadow: 2,
            },
        );
        doc.ship_likes.insert(11);
        doc.random_flagship = Some(crate::random_flagship::RandomFlagship {
            enabled: true,
            mode: 2,
            ships: vec![],
        });
        doc.inventory = Some(crate::inventory::Ledger {
            deltas: vec![crate::inventory::Delta {
                kind: crate::inventory::DropKind::Item,
                id: 3,
                amount: 4,
            }],
        });
        doc.commander = Some(Commander {
            name: Some("name".into()),
            renamed_at: 42,
            ..Commander::default()
        });
        doc.schema_version = 2;
        let value = serde_json::to_value(&doc).unwrap();
        let roundtrip: PlayerDocument = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(roundtrip).unwrap(), value);
        let mut invalid = value;
        invalid["unknown"] = true.into();
        assert!(serde_json::from_value::<PlayerDocument>(invalid).is_err());
    }
}
