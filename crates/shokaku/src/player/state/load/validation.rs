use super::{AuthenticatedProfile, PlayerDocument, Region};
use crate::player::{document::Membership, guild};
use prost::Message;
use std::io;

mod ships;

pub(super) fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid player state")
}

pub(super) fn validate_document(
    document: &PlayerDocument,
    region: Region,
    profile: &AuthenticatedProfile,
) -> io::Result<()> {
    let matches_region = matches!(
        (Region::parse(&document.region), region),
        (Some(Region::Jp), Region::Jp)
            | (Some(Region::En), Region::En)
            | (Some(Region::Cn), Region::Cn)
            | (Some(Region::Kr), Region::Kr)
            | (Some(Region::Tw), Region::Tw)
    );
    ships::validate_equipment_inventory(document)?;
    validate_account_creation(document, region, profile)?;
    validate_activity_and_task_progress(document)?;
    validate_permanent_activities(document)?;
    validate_saved_guild_info(document)?;
    ships::validate_ship_shadows(document)?;
    ships::validate_collected_build_slots(document)?;
    validate_gm(document)?;
    ships::validate_ship_builds_and_oaths(document)?;
    validate_tutorial_and_activity_packets(document)?;
    ships::validate_ship_equipment_and_development(document)?;
    validate_guides_and_profile(document)?;
    validate_mail_and_compensation(document)?;
    validate_backyard_themes(document)?;
    validate_guild_operations_and_technology(document)?;
    ships::validate_meta_ships_and_academy(document)?;
    validate_peers_and_messages(document)?;
    validate_battle_and_account_packets(document)?;
    validate_guild_membership(document)?;
    validate_playroom_and_social_events(document)?;
    validate_challenges_and_collections(document)?;
    validate_world_and_minigame_state(document)?;
    validate_island(document)?;
    validate_commissions_and_auto_run(document)?;
    validate_identity_and_remaining_progress(document, matches_region, profile)?;
    Ok(())
}

fn validate_account_creation(
    document: &PlayerDocument,
    region: Region,
    profile: &AuthenticatedProfile,
) -> io::Result<()> {
    if document
        .account_creation
        .as_ref()
        .is_some_and(|s| !s.valid(region, profile.account_id))
    {
        return Err(invalid());
    }
    Ok(())
}

fn validate_activity_and_task_progress(document: &PlayerDocument) -> io::Result<()> {
    if document
        .activity_boss_marks
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document.attire.as_ref().is_some_and(|state| !state.valid())
        || document
            .city_rebuild
            .as_ref()
            .is_some_and(|state| !state.valid())
        || document.cheater_marks.len() > crate::player::cheater_mark::MAX_MARKS
        || document.cheater_marks.iter().any(|mark| mark.reason > 100)
    {
        return Err(invalid());
    }
    if document
        .social_extra_packets
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document.month_shop.as_ref().is_some_and(|s| !s.valid()) {
        return Err(invalid());
    }
    if document.tasks.as_ref().is_some_and(|s| !s.valid()) {
        return Err(invalid());
    }
    if document.academy.as_ref().is_some_and(|s| !s.valid())
        || document.handbook.as_ref().is_some_and(|s| !s.valid())
    {
        return Err(invalid());
    }
    if document
        .commander_manual
        .as_ref()
        .is_some_and(|s| !s.valid())
    {
        return Err(invalid());
    }
    if document
        .activity_task_progress
        .as_ref()
        .is_some_and(|s| !s.valid())
        || document
            .event_packet_data
            .as_ref()
            .is_some_and(|s| !s.valid())
    {
        return Err(invalid());
    }
    if document
        .gm_event
        .as_ref()
        .is_some_and(|event| !event.valid())
    {
        return Err(invalid());
    }
    if document.atelier.as_ref().is_some_and(|s| !s.valid()) {
        return Err(invalid());
    }
    Ok(())
}

fn validate_permanent_activities(document: &PlayerDocument) -> io::Result<()> {
    if document
        .activity_permanent
        .as_ref()
        .is_some_and(|s| !s.valid())
    {
        return Err(invalid());
    }
    if document
        .activity_permanent
        .as_ref()
        .is_some_and(|s| !s.valid())
    {
        return Err(invalid());
    }
    if document
        .activity_permanent
        .as_ref()
        .is_some_and(|s| !s.valid())
    {
        return Err(invalid());
    }
    if document
        .activity_permanent
        .as_ref()
        .is_some_and(|s| !s.valid())
    {
        return Err(invalid());
    }
    if document
        .activity_permanent
        .as_ref()
        .is_some_and(|s| !s.valid())
    {
        return Err(invalid());
    }
    if document
        .activity_permanent
        .as_ref()
        .is_some_and(|s| !s.valid())
    {
        return Err(invalid());
    }
    Ok(())
}

fn validate_saved_guild_info(document: &PlayerDocument) -> io::Result<()> {
    if document
        .guild_info
        .as_ref()
        .is_some_and(|v| !guild::valid_info(v))
    {
        return Err(invalid());
    }
    Ok(())
}

fn validate_gm(document: &PlayerDocument) -> io::Result<()> {
    if document.gm.as_ref().is_some_and(|gm| !gm.valid()) {
        return Err(invalid());
    }
    Ok(())
}

fn validate_tutorial_and_activity_packets(document: &PlayerDocument) -> io::Result<()> {
    if document.tutorial.as_ref().is_some_and(|s| !s.valid()) {
        return Err(invalid());
    }
    if document
        .activity_extra
        .as_ref()
        .is_some_and(|state| !crate::activity::coloring_state::valid_state(state))
    {
        return Err(invalid());
    }
    Ok(())
}

fn validate_guides_and_profile(document: &PlayerDocument) -> io::Result<()> {
    if document.guide_progress.as_ref().is_some_and(|s| !s.valid()) {
        return Err(invalid());
    }
    if document.main_tutorial.as_ref().is_some_and(|s| !s.valid()) {
        return Err(invalid());
    }
    if document.main_profile.as_ref().is_some_and(|s| !s.valid()) {
        return Err(invalid());
    }
    Ok(())
}

fn validate_mail_and_compensation(document: &PlayerDocument) -> io::Result<()> {
    if document
        .mail_storage_level
        .is_some_and(|level| level == 0 || level > 1000)
    {
        return Err(invalid());
    }
    if document.mailbox.as_ref().is_some_and(|m| !m.valid()) {
        return Err(invalid());
    }
    if document
        .ship_collection
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .p17_social
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .compensation
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    Ok(())
}

fn validate_backyard_themes(document: &PlayerDocument) -> io::Result<()> {
    if document.theme_lists.as_ref().is_some_and(|s| !s.valid()) {
        return Err(invalid());
    }
    if document.theme_reports.as_ref().is_some_and(|s| !s.valid()) {
        return Err(invalid());
    }
    if document.backyard.as_ref().is_some_and(|s| !s.valid()) {
        return Err(invalid());
    }
    if document.backyard_pop.as_ref().is_some_and(|s| !s.valid()) {
        return Err(invalid());
    }
    Ok(())
}

fn validate_guild_operations_and_technology(document: &PlayerDocument) -> io::Result<()> {
    if document
        .guild_requests
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .guild_logistics
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .guild_weekly_technology
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .technology_research
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .fleet_technology
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .fleet_technology_attr_additions
        .as_ref()
        .is_some_and(|values| {
            !crate::fleet::technology::FleetTechnologyAttrAddition::valid_list(values)
        })
    {
        return Err(invalid());
    }
    Ok(())
}

fn validate_peers_and_messages(document: &PlayerDocument) -> io::Result<()> {
    if document
        .local_peers
        .iter()
        .any(|(&id, peer)| id == document.commander_id || !peer.valid(id))
        || document.friend_social.as_ref().is_some_and(|s| !s.valid())
    {
        return Err(invalid());
    }
    if document
        .social_messages
        .as_ref()
        .is_some_and(|s| !s.valid())
    {
        return Err(invalid());
    }
    Ok(())
}

fn validate_battle_and_account_packets(document: &PlayerDocument) -> io::Result<()> {
    if document
        .battle_packets
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .instagram_chat
        .as_ref()
        .is_some_and(|chat| !chat.valid())
    {
        return Err(invalid());
    }
    if document
        .secondary_password
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document.reflux.as_ref().is_some_and(|state| !state.valid()) {
        return Err(invalid());
    }
    Ok(())
}

fn validate_guild_membership(document: &PlayerDocument) -> io::Result<()> {
    if document.guild.as_ref().is_some_and(|guild| !guild.valid())
        || document
            .guild_shop
            .as_ref()
            .is_some_and(|shop| !shop.valid())
        || (document.guild.is_some() && !matches!(document.guild_membership, Membership::Joined))
        || document
            .guild_member_actions
            .as_ref()
            .is_some_and(|actions| !actions.valid())
    {
        return Err(invalid());
    }
    Ok(())
}

fn validate_playroom_and_social_events(document: &PlayerDocument) -> io::Result<()> {
    if document
        .instagram_posts
        .as_ref()
        .is_some_and(|posts| !posts.valid())
    {
        return Err(invalid());
    }
    if document.playroom.as_ref().is_some_and(|room| !room.valid()) {
        return Err(invalid());
    }
    if document
        .new_server_shop
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .playroom_actions
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .cheater_tavern
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .auction_game
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .auction_game_economy
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .auction_game_social
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .ship_social
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    Ok(())
}

fn validate_challenges_and_collections(document: &PlayerDocument) -> io::Result<()> {
    if document
        .challenge2
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .limit_challenge
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .educate
        .as_ref()
        .is_some_and(|data| !crate::operations::challenge_requests::valid_educate_state(data))
    {
        return Err(invalid());
    }
    if document
        .love_letter
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .appreciation_version
        .as_ref()
        .is_some_and(|v| !crate::player::appreciation_version::valid(v))
    {
        return Err(invalid());
    }
    if document.appreciation.as_ref().is_some_and(|s| !s.valid()) {
        return Err(invalid());
    }
    if document.manga.as_ref().is_some_and(|m| !m.valid()) {
        return Err(invalid());
    }
    if document.new_educate.as_ref().is_some_and(|s| !s.valid()) {
        return Err(invalid());
    }
    Ok(())
}

fn validate_world_and_minigame_state(document: &PlayerDocument) -> io::Result<()> {
    if document.world.as_ref().is_some_and(|s| !s.valid()) {
        return Err(invalid());
    }
    if document
        .world_boss
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .mini_game_shop
        .as_ref()
        .is_some_and(|state| !state.valid())
        || document
            .island_nodes
            .as_ref()
            .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .world_meta
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .coloring
        .as_ref()
        .is_some_and(|state| !crate::activity::coloring_packets::valid(state))
    {
        return Err(invalid());
    }
    if document
        .game_room_month
        .is_some_and(|month| !(23640..=25283).contains(&month))
    {
        return Err(invalid());
    }
    if document.game_room_coin_week.is_some_and(|week| week > 7102) {
        return Err(invalid());
    }
    if document
        .charge_state
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    Ok(())
}

fn validate_island(document: &PlayerDocument) -> io::Result<()> {
    if document
        .island
        .as_ref()
        .is_some_and(|state| !state.valid(document.commander_id))
        || !crate::island::snapshot::valid_public_snapshots(&document.island_public_snapshots)
    {
        return Err(invalid());
    }
    if document
        .island_card_picture
        .as_ref()
        .is_some_and(|s| s.len() > 1024)
    {
        return Err(invalid());
    }
    if document
        .island_card_social
        .as_ref()
        .is_some_and(|s| !s.valid())
    {
        return Err(invalid());
    }
    if document.island_themes.as_ref().is_some_and(|s| !s.valid()) {
        return Err(invalid());
    }
    if document
        .island_presence
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document
        .island_wild
        .as_ref()
        .is_some_and(|state| !state.valid())
    {
        return Err(invalid());
    }
    if document.island_shop_seasons.len() > 1024
        || document
            .island_shop_seasons
            .iter()
            .any(|(id, season)| *id == 0 || *season == 0)
    {
        return Err(invalid());
    }
    Ok(())
}

fn validate_commissions_and_auto_run(document: &PlayerDocument) -> io::Result<()> {
    if !crate::player::commission_started::valid(&document.commission_starts) {
        return Err(invalid());
    }
    if !crate::chapter::auto_run::valid(document.chapter_auto_run.as_ref())
        || document.commission_finished.len() > 4096
        || document.commission_finished.contains(&0)
        || document.commission_offers.len() > 256
        || document.commission_offers.iter().any(|(id, bytes)| {
            *id == 0
                || crate::proto::Collectioninfo::decode(bytes.as_slice())
                    .map_or(true, |offer| offer.id != *id)
        })
    {
        return Err(invalid());
    }
    if document.commission_cancellations.len() > 1024
        || document.commission_cancellations.contains(&0)
        || document.commission_runs.len() > 4096
        || document
            .commission_runs
            .iter()
            .any(|(id, run)| *id == 0 || run.ship_ids.len() > 6)
    {
        return Err(invalid());
    }
    Ok(())
}

fn validate_identity_and_remaining_progress(
    document: &PlayerDocument,
    matches_region: bool,
    profile: &AuthenticatedProfile,
) -> io::Result<()> {
    if !matches_region
        || document.cryptolalia_unlocked.len() > 4096
        || document.cryptolalia_unlocked.contains(&0)
        || document.collection_awards.len() > 65_536
        || document
            .collection_awards
            .iter()
            .any(|(&id, &index)| id == 0 || index > 1024)
        || document.ship_discussions.len() > 65_536
        || document.ship_discussions.iter().any(|(&group, entries)| {
            group == 0
                || entries.len() > 1000
                || entries.iter().any(|entry| {
                    entry.id == 0
                        || entry.context.trim().is_empty()
                        || entry.context.chars().count()
                            > crate::ship::collection::MAX_COMMENT_CHARS
                })
        })
        || document
            .ship_evaluation
            .as_ref()
            .is_some_and(|state| !state.valid())
        || document
            .mini_games
            .as_ref()
            .is_some_and(|state| !crate::minigame::arcade::valid_state(state))
        || document.account_id != profile.account_id
        || document.commander_id != profile.commander_id
        || document
            .meowfficer_economy
            .as_ref()
            .is_some_and(|state| state.purchase.count > 15)
        || document
            .meowfficer
            .as_ref()
            .is_some_and(|state| !crate::meowfficer::overview::validate(state))
        || document
            .dorm3d
            .as_ref()
            .is_some_and(|state| !crate::dorm3d::overview::valid_state(state))
        || !crate::dorm3d::events::valid_state(&document.dorm3d_events)
    {
        return Err(invalid());
    }
    Ok(())
}
