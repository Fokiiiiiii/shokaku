use super::{
    commander_lookup::AuthenticatedProfile,
    document::{Membership, PlayerDocument},
    exercise, guild,
    store::{MAX_STATE_BYTES, Store, StoreError},
};
use crate::{login::Region, protocol::Frame};
use prost::Message;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{self, Read},
    path::{Path, PathBuf},
    sync::Mutex,
};

pub struct PlayerState {
    _lock: File,
    state_path: PathBuf,
    account_id: u32,
    store: Store<PlayerDocument>,
    operations: Mutex<()>,
    island_heartbeat: Mutex<Option<u32>>,
    owned_ship_ids: BTreeSet<u32>,
    peer_state_paths: Vec<PathBuf>,
}

impl PlayerState {
    pub fn load(
        path: impl AsRef<Path>,
        region: Region,
        profile: AuthenticatedProfile,
        owned_ship_ids: &BTreeSet<u32>,
    ) -> io::Result<Self> {
        Self::load_with_fleets(path, region, profile, owned_ship_ids, None)
    }

    pub fn load_with_fleets(
        path: impl AsRef<Path>,
        region: Region,
        profile: AuthenticatedProfile,
        owned_ship_ids: &BTreeSet<u32>,
        snapshot_fleet_groups: Option<&[Vec<u8>]>,
    ) -> io::Result<Self> {
        Self::load_with_fleets_and_ship_rename_info(
            path,
            region,
            profile,
            owned_ship_ids,
            snapshot_fleet_groups,
            &BTreeMap::new(),
        )
    }

    pub fn load_with_fleets_and_ship_rename_info(
        path: impl AsRef<Path>,
        region: Region,
        profile: AuthenticatedProfile,
        owned_ship_ids: &BTreeSet<u32>,
        snapshot_fleet_groups: Option<&[Vec<u8>]>,
        _ship_rename_info: &BTreeMap<u32, crate::ship::rename::ShipRenameInfo>,
    ) -> io::Result<Self> {
        let path = path.as_ref();
        let mut lock_path = path.as_os_str().to_os_string();
        lock_path.push(".lock");
        let lock = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)?;
        lock.try_lock().map_err(|error| {
            io::Error::new(
                io::ErrorKind::WouldBlock,
                format!(
                    "player state {} is in use by another process: {error}",
                    path.display()
                ),
            )
        })?;
        let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid player state");
        let state_permissions = fs::metadata(path)?.permissions();
        let mut data = Vec::new();
        File::open(path)?
            .take((MAX_STATE_BYTES + 1) as u64)
            .read_to_end(&mut data)?;
        if data.len() > MAX_STATE_BYTES {
            return Err(invalid());
        }
        let mut document: PlayerDocument = serde_json::from_slice(&data).map_err(|_| invalid())?;
        if let Some(home) = document
            .meowfficer
            .as_mut()
            .and_then(|meowfficer| meowfficer.home.as_mut())
        {
            home.scene_open = false;
        }
        let matches_region = matches!(
            (Region::parse(&document.region), region),
            (Some(Region::Jp), Region::Jp)
                | (Some(Region::En), Region::En)
                | (Some(Region::Cn), Region::Cn)
                | (Some(Region::Kr), Region::Kr)
                | (Some(Region::Tw), Region::Tw)
        );
        if document.equipment_skin_deltas.len() > 10_000
            || document
                .equipment_skin_deltas
                .iter()
                .any(|(id, delta)| *id == 0 || delta.unsigned_abs() > 1_000_000)
        {
            return Err(invalid());
        }
        if document.equipment_inventory_deltas.len() > 10_000
            || document
                .equipment_inventory_deltas
                .iter()
                .any(|(id, delta)| *id == 0 || delta.unsigned_abs() > 1_000_000)
        {
            return Err(invalid());
        }
        if document
            .account_creation
            .as_ref()
            .is_some_and(|s| !s.valid(region, profile.account_id))
        {
            return Err(invalid());
        }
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
        if document
            .guild_info
            .as_ref()
            .is_some_and(|v| !guild::valid_info(v))
        {
            return Err(invalid());
        }
        if document.phantom_victories.len() > 65536
            || document
                .phantom_victories
                .iter()
                .any(|(&id, &count)| id == 0 || count > crate::ship::phantom::VICTORY_TARGET)
        {
            return Err(invalid());
        }
        if document.ship_shadows.len() > 65536
            || document.ship_shadows.iter().any(|(&id, shadows)| {
                id == 0
                    || shadows.len() > 6
                    || shadows.iter().any(|shadow| !(1..=6).contains(shadow))
            })
        {
            return Err(invalid());
        }
        if document.ship_shadow_skins.len() > 65536
            || document.ship_shadow_skins.iter().any(|(&id, skins)| {
                id == 0 || skins.len() > 6 || skins.keys().any(|shadow| !(1..=6).contains(shadow))
            })
        {
            return Err(invalid());
        }
        if document
            .collected_build_slots
            .as_ref()
            .is_some_and(|slots| {
                slots.len() > 100
                    || slots.iter().any(|bytes| {
                        bytes.len() > 256
                            || crate::proto::Buildinfo::decode(bytes.as_slice()).is_err()
                    })
            })
        {
            return Err(invalid());
        }
        if document.gm.as_ref().is_some_and(|gm| !gm.valid()) {
            return Err(invalid());
        }
        if document.regular_build_exchange_ships.len() > 256
            || document
                .regular_build_exchange_ships
                .iter()
                .any(|(&id, bytes)| {
                    id == 0
                        || bytes.is_empty()
                        || bytes.len() > 16_384
                        || !crate::proto::Shipinfo::decode(bytes.as_slice())
                            .is_ok_and(|ship| ship.id == id)
                })
        {
            return Err(invalid());
        }
        if document.support_shop.as_ref().is_some_and(|state| {
            state.ships.len() > 256
                || state.medal_purchases.len() > 256
                || state.requisition_count > 999
                || state.ships.iter().any(|(&id, bytes)| {
                    id == 0
                        || bytes.is_empty()
                        || bytes.len() > 16_384
                        || !crate::proto::Shipinfo::decode(bytes.as_slice())
                            .is_ok_and(|ship| ship.id == id)
                })
        }) {
            return Err(invalid());
        }
        if document.retired_ships.len() > 65536
            || document.retired_ships.contains(&0)
            || document
                .ship_build_queue
                .as_ref()
                .is_some_and(|queue| !queue.valid())
            || document
                .ship_equipment_build
                .as_ref()
                .is_some_and(|state| !state.valid())
        {
            return Err(invalid());
        }
        if document.oath_groups.len() > 65536
            || document.oath_groups.contains(&0)
            || document.ship_oaths.len() > 65536
            || document
                .ship_oaths
                .iter()
                .any(|(&id, &time)| id == 0 || time == 0)
        {
            return Err(invalid());
        }
        if document.tutorial.as_ref().is_some_and(|s| !s.valid()) {
            return Err(invalid());
        }
        if document
            .activity_extra
            .as_ref()
            .is_some_and(|state| !crate::activity::extra_packets::valid_state(state))
        {
            return Err(invalid());
        }
        if !crate::ship::equipment_upgrade::valid(&document.ship_equipment_upgrades) {
            return Err(invalid());
        }
        if !crate::ship::packets::valid_state(
            &document.ship_equipment,
            &document.retired_ships,
            &document.ship_builds,
        ) {
            return Err(invalid());
        }
        if !crate::ship::development::valid_state(&document.ship_development)
            || document.ship_max_level_updates.len() > 65_536
            || document
                .ship_max_level_updates
                .iter()
                .any(|(&ship_id, &level)| ship_id == 0 || !(100..=125).contains(&level))
            || document.ship_build_updates.len() > 20
            || document
                .ship_build_updates
                .iter()
                .any(|(position, _)| *position == 0)
        {
            return Err(invalid());
        }
        if document.equipment.as_ref().is_some_and(|s| !s.valid()) {
            return Err(invalid());
        }
        if document.spweapons.as_ref().is_some_and(|s| !s.valid()) {
            return Err(invalid());
        }
        if document.guide_progress.as_ref().is_some_and(|s| !s.valid()) {
            return Err(invalid());
        }
        if document.main_tutorial.as_ref().is_some_and(|s| !s.valid()) {
            return Err(invalid());
        }
        if document.main_profile.as_ref().is_some_and(|s| !s.valid()) {
            return Err(invalid());
        }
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
        if document.meta_ship_repairs.len() > 300
            || document.meta_ship_repairs.iter().any(|(ship_id, repairs)| {
                *ship_id == 0
                    || repairs.len() > 100
                    || repairs.contains(&0)
                    || repairs.iter().collect::<BTreeSet<_>>().len() != repairs.len()
            })
        {
            return Err(invalid());
        }
        if document.meta_ship_updates.len() > 300
            || document
                .meta_ship_updates
                .iter()
                .any(|(ship_id, bytes)| *ship_id == 0 || bytes.is_empty() || bytes.len() > 16_384)
            || document.meta_tactics.len() > 300
            || document
                .meta_tactics
                .iter()
                .any(|(ship_id, tactics)| *ship_id == 0 || !tactics.valid())
        {
            return Err(invalid());
        }
        if document.skill_academy.as_ref().is_some_and(|state| {
            state.lessons.len() > 4
                || state.lessons.iter().any(|(&room, lesson)| {
                    !(1..=4).contains(&room)
                        || lesson.ship_id == 0
                        || lesson.skill_id == 0
                        || lesson.item_id == 0
                        || lesson.finish_time <= lesson.start_time
                })
        }) {
            return Err(invalid());
        }
        if document
            .academy
            .as_ref()
            .is_some_and(|state| !state.valid())
        {
            return Err(invalid());
        }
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
        if document.guild.as_ref().is_some_and(|guild| !guild.valid())
            || document
                .guild_shop
                .as_ref()
                .is_some_and(|shop| !shop.valid())
            || (document.guild.is_some()
                && !matches!(document.guild_membership, Membership::Joined))
            || document
                .guild_member_actions
                .as_ref()
                .is_some_and(|actions| !actions.valid())
        {
            return Err(invalid());
        }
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
        if let Some(rivals) = document.exercise_rivals.as_mut() {
            let mut rival_ids = BTreeSet::new();
            rivals.retain(|rival| {
                rival.id != 0
                    && rival.id != document.commander_id
                    && rival_ids.insert(rival.id)
                    && !rival.name.is_empty()
                    && rival.name.len() <= 256
            });
        }
        document.regular_build_exchange_ships.retain(|id, _| {
            !document.retired_ships.contains(id) && !document.ship_advancement_removed.contains(id)
        });
        let effective_owned =
            crate::login::roster::Roster::effective_owned_ids(owned_ship_ids.clone(), &document);
        let owns_ship = |id: &u32| owned_ship_ids.contains(id) || effective_owned.contains(id);
        document.ship_locks.retain(|id, _| owns_ship(id));
        document
            .ship_preferences
            .retain(|id, flag| owns_ship(id) && *flag <= 1);
        document.ship_names.retain(|id, _| owns_ship(id));
        if document.fleet_groups.is_none() {
            document.fleet_groups = snapshot_fleet_groups.map(|groups| groups.to_vec());
        }
        Ok(Self {
            _lock: lock,
            state_path: path.to_path_buf(),
            account_id: document.account_id,
            store: Store::open(path, document, state_permissions),
            operations: Mutex::new(()),
            island_heartbeat: Mutex::new(None),
            owned_ship_ids: owned_ship_ids.clone(),
            peer_state_paths: Vec::new(),
        })
    }

    pub fn set_peer_state_paths(&mut self, paths: Vec<PathBuf>) {
        self.peer_state_paths = paths;
    }

    pub fn peer_island(&self, commander_id: u32) -> Option<crate::proto::Sc21201> {
        let region = self.store.read(|document| document.region.clone());
        self.peer_state_paths.iter().find_map(|path| {
            let data = fs::read(path).ok()?;
            if data.len() > MAX_STATE_BYTES {
                return None;
            }
            let document: serde_json::Value = serde_json::from_slice(&data).ok()?;
            if document.get("region")?.as_str()? != region
                || u32::try_from(document.get("commander_id")?.as_u64()?).ok()? != commander_id
            {
                return None;
            }
            let bytes: Vec<u8> =
                serde_json::from_value(document.pointer("/island/snapshot")?.clone()).ok()?;
            let saved = crate::island::snapshot::IslandState { snapshot: bytes };
            if !saved.valid(commander_id) {
                return None;
            }
            crate::proto::Sc21201::decode(saved.snapshot.as_slice()).ok()
        })
    }

    fn peer_state_path(&self, commander_id: u32) -> Option<&Path> {
        let region = self.store.read(|document| document.region.clone());
        self.peer_state_paths
            .iter()
            .map(PathBuf::as_path)
            .find(|path| {
                let Ok(data) = fs::read(path) else {
                    return false;
                };
                if data.len() > MAX_STATE_BYTES {
                    return false;
                }
                let Ok(document) = serde_json::from_slice::<serde_json::Value>(&data) else {
                    return false;
                };
                document.get("region").and_then(serde_json::Value::as_str) == Some(region.as_str())
                    && document
                        .get("commander_id")
                        .and_then(serde_json::Value::as_u64)
                        .and_then(|id| u32::try_from(id).ok())
                        == Some(commander_id)
            })
    }

    fn update_island_inbox<R>(path: &Path, update: impl FnOnce(&mut Vec<u32>) -> R) -> Option<R> {
        let mut lock_path = path.as_os_str().to_os_string();
        lock_path.push(".lock");
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path)
            .ok()?;
        lock.try_lock().ok()?;
        let mut invites = match fs::read(path) {
            Ok(bytes) if bytes.len() <= 16_384 => serde_json::from_slice(&bytes).ok()?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
            _ => return None,
        };
        let result = update(&mut invites);
        let bytes = serde_json::to_vec(&invites).ok()?;
        if path.exists() {
            let permissions = fs::metadata(path).ok()?.permissions();
            crate::player::store::persist(path, Some(&permissions), &bytes).ok()?;
        } else {
            crate::player::store::persist(path, None, &bytes).ok()?;
        }
        Some(result)
    }

    pub fn queue_peer_island_invite(&self, receiver_id: u32, inviter_id: u32) -> bool {
        let Some(peer_path) = self.peer_state_path(receiver_id) else {
            return false;
        };
        let inbox_path = peer_path.with_extension("island-inbox");
        Self::update_island_inbox(&inbox_path, |invites| {
            if invites.contains(&inviter_id) {
                return true;
            }
            if invites.len() >= 500 {
                return false;
            }
            invites.push(inviter_id);
            true
        })
        .unwrap_or(false)
    }

    pub fn take_island_invites(&self, commander_id: u32) -> Option<Vec<u32>> {
        if commander_id != self.account_id {
            return None;
        }
        let inbox_path = self.state_path.with_extension("island-inbox");
        if !inbox_path.exists() {
            return Some(Vec::new());
        }
        Self::update_island_inbox(&inbox_path, std::mem::take)
    }

    pub fn transact_with_peer<R>(
        &self,
        commander_id: u32,
        peer_id: u32,
        update: impl FnOnce(&mut PlayerDocument, &mut PlayerDocument) -> Option<R>,
    ) -> Option<Result<R, ()>> {
        if commander_id != self.account_id || commander_id == peer_id {
            return Some(Err(()));
        }
        let _operations = self.operations.lock().ok()?;
        let Some(peer_path) = self.peer_state_path(peer_id) else {
            return Some(Err(()));
        };
        let mut lock_path = peer_path.as_os_str().to_os_string();
        lock_path.push(".lock");
        let Ok(peer_lock) = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path)
        else {
            return Some(Err(()));
        };
        if peer_lock.try_lock().is_err() {
            return Some(Err(()));
        }
        let Ok(original) = fs::read(peer_path) else {
            return Some(Err(()));
        };
        if original.len() > MAX_STATE_BYTES {
            return Some(Err(()));
        }
        let Ok(mut peer_document) = serde_json::from_slice::<PlayerDocument>(&original) else {
            return Some(Err(()));
        };
        let region = self.store.read(|document| document.region.clone());
        if peer_document.commander_id != peer_id || peer_document.region != region {
            return Some(Err(()));
        }
        let Ok(permissions) = fs::metadata(peer_path).map(|metadata| metadata.permissions()) else {
            return Some(Err(()));
        };
        match self.store.write(|document| {
            let result = update(document, &mut peer_document).ok_or(())?;
            let peer_bytes = serde_json::to_vec(&peer_document).map_err(|_| ())?;
            if peer_bytes.len() > MAX_STATE_BYTES {
                return Err(());
            }
            crate::player::store::persist(peer_path, Some(&permissions), &peer_bytes)
                .map_err(|_| ())?;
            Ok(result)
        }) {
            Ok(result) => Some(Ok(result)),
            Err(crate::player::store::StoreError::Persist(_)) => {
                let _ = crate::player::store::persist(peer_path, Some(&permissions), &original);
                Some(Err(()))
            }
            Err(crate::player::store::StoreError::Rejected(())) => Some(Err(())),
        }
    }

    pub fn read<R>(
        &self,
        authenticated: Option<u32>,
        f: impl FnOnce(&PlayerDocument) -> R,
    ) -> Option<R> {
        (authenticated == Some(self.account_id)).then(|| self.store.read(f))
    }

    pub fn write<R, E>(
        &self,
        authenticated: Option<u32>,
        f: impl FnOnce(&mut PlayerDocument) -> Result<R, E>,
    ) -> Option<Result<R, StoreError<E>>> {
        if authenticated != Some(self.account_id) {
            return None;
        }
        let _guard = self.operations.lock().ok()?;
        Some(self.store.write(f))
    }

    pub(crate) fn write_island_presence<R, E>(
        &self,
        commander: u32,
        timestamp: Option<u32>,
        update: impl FnOnce(&mut PlayerDocument) -> Result<R, E>,
    ) -> Option<Result<R, StoreError<E>>> {
        let mut heartbeat = self.island_heartbeat.lock().ok()?;
        let result = self.write(Some(commander), update)?;
        if result.is_ok() {
            *heartbeat = timestamp;
        }
        Some(result)
    }

    pub(crate) fn refresh_island_heartbeat(&self, commander: u32, now: u32) {
        if commander == self.account_id
            && let Ok(mut heartbeat) = self.island_heartbeat.lock()
            && heartbeat.is_some()
        {
            *heartbeat = Some(now);
        }
    }

    pub(crate) fn island_heartbeat(&self, commander: u32) -> Option<u32> {
        if commander != self.account_id {
            return None;
        }
        *self.island_heartbeat.lock().ok()?
    }

    pub fn replace_rivals(&self, frame: &Frame, authenticated: Option<u32>) -> Option<Vec<Frame>> {
        if authenticated != Some(self.account_id) {
            return None;
        }
        let _guard = self.operations.lock().ok()?;
        let progress = self.store.read(Clone::clone);
        let candidates = progress.exercise_rivals.as_deref().unwrap_or_default();
        exercise::replace_rivals(frame, &progress.exercise, candidates, |selected| {
            self.store
                .write(|updated| {
                    updated.exercise.flash_target_count =
                        updated.exercise.flash_target_count.saturating_sub(1);
                    updated.exercise.target_list =
                        selected.iter().map(Message::encode_to_vec).collect();
                    Ok::<_, ()>(())
                })
                .is_ok()
        })
    }

    pub fn fleet_groups(&self, authenticated: Option<u32>) -> Option<Vec<Vec<u8>>> {
        if authenticated != Some(self.account_id) {
            return None;
        }
        self.read(authenticated, |p| p.fleet_groups.clone())
            .flatten()
    }

    pub fn respond(&self, frame: &Frame, authenticated: Option<u32>) -> Option<Frame> {
        self.respond_with_snapshot(frame, authenticated, None)
    }

    pub fn respond_with_snapshot(
        &self,
        frame: &Frame,
        authenticated: Option<u32>,
        snapshot: Option<&crate::login::snapshot::Snapshot>,
    ) -> Option<Frame> {
        if authenticated != Some(self.account_id) {
            return None;
        }
        let _guard = self.operations.lock().ok()?;
        match frame.packet_id {
            18001 | 18_104 => {
                let progress = self.store.read(Clone::clone);
                if frame.packet_id == 18_104 {
                    exercise::rival_info(
                        frame,
                        &progress.exercise,
                        progress.exercise_rivals.as_deref().unwrap_or_default(),
                    )
                } else {
                    exercise::handle(frame, Some(&progress.exercise))
                }
            }
            18_006 => self.store.read(|progress| {
                exercise::power_rank(
                    frame,
                    progress.exercise_rivals.as_deref().unwrap_or_default(),
                )
            }),
            18_008 => exercise::update(frame, &self.owned_ship_ids, |vanguard, main| {
                self.store
                    .write(|updated| {
                        updated.exercise.vanguard_ship_id_list = vanguard.to_vec();
                        updated.exercise.main_ship_id_list = main.to_vec();
                        Ok::<_, ()>(())
                    })
                    .is_ok()
            }),
            60_037 => {
                let now = crate::network::router::Clock::unix_seconds(
                    &crate::network::router::SystemClock,
                );
                if frame.marker == 0
                    && frame.payload == [8, 0]
                    && self.store.read(|doc| {
                        doc.guild_info
                            .as_deref()
                            .and_then(|bytes| crate::proto::Sc60000::decode(bytes).ok())
                            .is_some_and(|info| {
                                info.guild.base.kick_leader_cd != 0
                                    && info.guild.base.kick_leader_cd <= now
                            })
                    })
                {
                    self.store
                        .write(|doc| {
                            crate::guild::member_packets::settle_impeachment(doc, now);
                            Ok::<_, ()>(())
                        })
                        .ok()?;
                }
                let (created, weekly, logistics, requests, membership, info, commander_id) =
                    self.store.read(|p| {
                        (
                            p.guild.clone(),
                            p.guild_weekly_technology.clone(),
                            p.guild_logistics.clone(),
                            p.guild_requests.clone(),
                            p.guild_membership,
                            p.guild_info.clone(),
                            p.commander_id,
                        )
                    });
                let display = crate::guild::packets::profile_display(snapshot);
                let liveness = logistics.as_ref().map_or(0, |state| state.liveness);
                let operations = requests.as_ref().map(|state| (state, commander_id));
                if let Some(guild) = created.filter(|_| info.is_none()) {
                    let response = guild::handle_created(
                        frame,
                        &guild,
                        weekly.as_ref(),
                        logistics.as_ref(),
                        operations,
                        now,
                    )?;
                    return guild::project_member(
                        response,
                        commander_id,
                        display.as_ref(),
                        liveness,
                    );
                }
                let membership = match membership {
                    Membership::NotJoined => guild::GuildMembership::NotJoined,
                    Membership::Joined => guild::GuildMembership::Joined,
                    Membership::Unknown => guild::GuildMembership::Unknown,
                };
                let response = guild::handle(
                    frame,
                    guild::CommanderAuthentication::Authenticated,
                    membership,
                    info.as_deref(),
                )?;
                if membership == guild::GuildMembership::Joined {
                    let response = guild::project_saved_guild(
                        response,
                        logistics.as_ref(),
                        operations,
                        weekly.as_ref(),
                        now,
                    )?;
                    guild::project_member(response, commander_id, display.as_ref(), liveness)
                } else {
                    Some(response)
                }
            }
            _ => None,
        }
    }

    pub fn respond_fleet(&self, frame: &Frame, authenticated: Option<u32>) -> Option<Vec<u8>> {
        self.respond_fleet_with_created_snapshot(frame, authenticated, None, None)
    }

    pub fn respond_fleet_with_created_snapshot(
        &self,
        frame: &Frame,
        authenticated: Option<u32>,
        snapshot: Option<&crate::login::snapshot::Snapshot>,
        grant: Option<&crate::ship::grant::GrantPlan>,
    ) -> Option<Vec<u8>> {
        if authenticated != Some(self.account_id) {
            return None;
        }
        let _guard = self.operations.lock().ok()?;
        let (groups, owned) = self.store.read(|p| {
            let groups = p
                .fleet_groups
                .clone()
                .or_else(|| snapshot.and_then(|s| s.fleet_groups()))
                .unwrap_or_default();
            let owned = snapshot.map_or_else(
                || self.owned_ship_ids.clone(),
                |s| {
                    crate::login::roster::Roster::new(s, grant, p)
                        .owned_ids()
                        .clone()
                },
            );
            (groups, owned)
        });
        let persist = |groups| {
            self.store
                .write(|updated| {
                    updated.fleet_groups = Some(groups);
                    Ok::<_, ()>(())
                })
                .is_ok()
        };
        match frame.packet_id {
            12102 => crate::fleet::formation::update(frame, &groups, &owned, persist),
            12104 => crate::fleet::formation::rename(frame, &groups, persist),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PlayerDocument as PlayerStateDocument;
    use super::*;
    use crate::protocol::encode_frame;
    use prost::Message;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    const STATE: &str = r#"{"region":"JP","account_id":190001,"commander_id":190001,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#;

    #[test]
    fn reload_keeps_overrides_for_newly_acquired_ships() {
        let path = path();
        let mut document: PlayerStateDocument = serde_json::from_str(STATE).unwrap();
        let ship = crate::proto::Shipinfo {
            id: 3,
            template_id: 301051,
            ..Default::default()
        };
        document
            .regular_build_exchange_ships
            .insert(3, ship.encode_to_vec());
        document.ship_locks.insert(3, true);
        document.ship_preferences.insert(3, 1);
        document.ship_names.insert(
            3,
            crate::player::document::ShipProgress {
                name: "Renamed".into(),
                rename_time: 42,
            },
        );
        fs::write(&path, serde_json::to_vec(&document).unwrap()).unwrap();
        let state =
            PlayerState::load(&path, Region::Jp, profile(), &BTreeSet::from([1, 2])).unwrap();
        state
            .read(Some(190001), |doc| {
                assert_eq!(doc.ship_locks.get(&3), Some(&true));
                assert_eq!(doc.ship_preferences.get(&3), Some(&1));
                assert_eq!(doc.ship_names.get(&3).unwrap().name, "Renamed");
            })
            .unwrap();
        drop(state);
        fs::remove_file(&path).unwrap();
        fs::remove_file(path.with_extension("lock")).unwrap();
    }

    fn path() -> PathBuf {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        std::env::temp_dir().join(format!(
            "shokaku-player-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ))
    }

    fn profile() -> AuthenticatedProfile {
        AuthenticatedProfile {
            account_id: 190001,
            commander_id: 190001,
            level: 1,
        }
    }

    fn owned() -> BTreeSet<u32> {
        (1..=6).collect()
    }

    fn request(vanguard: Vec<u32>, main: Vec<u32>) -> Frame {
        Frame {
            marker: 0,
            packet_id: 18_008,
            packet_index: 0xabcd,
            payload: exercise::UpdateRequest {
                vanguard_ship_id_list: vanguard,
                main_ship_id_list: main,
            }
            .encode_to_vec(),
        }
    }

    fn update(state: &PlayerState, vanguard: Vec<u32>, main: Vec<u32>) -> Frame {
        state
            .respond(&request(vanguard, main), Some(190001))
            .unwrap()
    }

    #[test]
    fn created_account_fleet_persists_and_projects() {
        use crate::login::{
            new_account::{NewAccount, generate_created_without_data},
            projection,
        };
        use crate::protocol::read_frame;
        use shokaku_core::proto::{Sc12001, Sc12101};

        let snapshot = generate_created_without_data(
            NewAccount {
                name: "Player".into(),
                ship_id: 301051,
                account_id: 190001,
                now: 1_700_000_000,
            },
            Region::Jp,
        )
        .unwrap();
        let ships = Sc12001::decode(snapshot.payload(12001).unwrap())
            .unwrap()
            .shiplist;
        assert_eq!(
            ships
                .iter()
                .map(|s| (s.id, s.template_id))
                .collect::<Vec<_>>(),
            vec![(1, 301051), (2, 106011), (3, 307054)]
        );
        let path = path();
        std::fs::write(&path, STATE).unwrap();
        let state = PlayerState::load(&path, Region::Jp, profile(), &BTreeSet::new()).unwrap();
        let request = |payload| Frame {
            marker: 0,
            packet_id: 12102,
            packet_index: 1,
            payload,
        };
        let response = state
            .respond_fleet_with_created_snapshot(
                &request(vec![8, 1, 16, 1, 16, 2]),
                Some(190001),
                Some(&snapshot),
                None,
            )
            .unwrap();
        assert!(crate::fleet::formation::successful(
            &read_frame(&mut response.as_slice()).unwrap().unwrap()
        ));
        let rename = Frame {
            marker: 0,
            packet_id: 12104,
            packet_index: 1,
            payload: vec![8, 1, 18, 4, b'T', b'e', b's', b't'],
        };
        let response = state
            .respond_fleet_with_created_snapshot(&rename, Some(190001), Some(&snapshot), None)
            .unwrap();
        assert!(crate::fleet::formation::successful(
            &read_frame(&mut response.as_slice()).unwrap().unwrap()
        ));
        let response = state
            .respond_fleet_with_created_snapshot(
                &request(vec![8, 1, 16, 99]),
                Some(190001),
                Some(&snapshot),
                None,
            )
            .unwrap();
        assert!(!crate::fleet::formation::successful(
            &read_frame(&mut response.as_slice()).unwrap().unwrap()
        ));
        let mut built = ships[0].clone();
        built.id = 4;
        assert!(
            state
                .write(Some(190001), |doc| {
                    doc.regular_build_exchange_ships
                        .insert(4, built.encode_to_vec());
                    Ok::<_, ()>(())
                })
                .unwrap()
                .is_ok()
        );
        let response = state
            .respond_fleet_with_created_snapshot(
                &request(vec![8, 2, 16, 4, 16, 3]),
                Some(190001),
                Some(&snapshot),
                None,
            )
            .unwrap();
        assert!(crate::fleet::formation::successful(
            &read_frame(&mut response.as_slice()).unwrap().unwrap()
        ));
        drop(state);
        let state = PlayerState::load(&path, Region::Jp, profile(), &BTreeSet::new()).unwrap();
        let login = Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 2,
            payload: vec![8, 0],
        };
        let output = state
            .read(Some(190001), |doc| {
                projection::project(&snapshot, 190001, &login, doc, 1_700_000_000)
            })
            .unwrap()
            .unwrap();
        let mut input = output.as_slice();
        let mut groups = None;
        while let Some(frame) = read_frame(&mut input).unwrap() {
            if frame.packet_id == 12101 {
                groups = Some(
                    Sc12101::decode(frame.payload.as_slice())
                        .unwrap()
                        .group_list,
                );
            }
        }
        let groups = groups.unwrap();
        assert_eq!(
            groups.iter().find(|g| g.id == 1).unwrap().ship_list,
            vec![1, 2]
        );
        assert_eq!(groups.iter().find(|g| g.id == 1).unwrap().name, "Test");
        assert_eq!(
            groups.iter().map(|g| g.id).collect::<Vec<_>>(),
            vec![1, 2, 11, 12]
        );
        drop(state);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn state_lock_prevents_concurrent_open_and_releases_on_drop() {
        let path = path();
        std::fs::write(&path, STATE).unwrap();
        let owned = BTreeSet::new();
        let first = PlayerState::load(&path, Region::Jp, profile(), &owned).unwrap();
        assert!(PlayerState::load(&path, Region::Jp, profile(), &owned).is_err());
        drop(first);
        assert!(PlayerState::load(&path, Region::Jp, profile(), &owned).is_ok());
    }

    #[test]
    fn identity_and_go_wire() {
        let mut missing: serde_json::Value = serde_json::from_str(STATE).unwrap();
        missing.as_object_mut().unwrap().remove("guild_membership");
        assert!(serde_json::from_value::<PlayerStateDocument>(missing).is_err());
        let path = path();
        std::fs::write(&path, STATE).unwrap();
        let owned = owned();
        let state = PlayerState::load(&path, Region::Jp, profile(), &owned).unwrap();
        assert!(PlayerState::load(&path, Region::En, profile(), &owned).is_err());
        assert!(
            PlayerState::load(
                &path,
                Region::Jp,
                AuthenticatedProfile {
                    account_id: 190002,
                    ..profile()
                },
                &owned
            )
            .is_err()
        );
        assert!(
            PlayerState::load(
                &path,
                Region::Jp,
                AuthenticatedProfile {
                    commander_id: 190002,
                    ..profile()
                },
                &owned
            )
            .is_err()
        );
        for (id, expected) in [
            (
                18001,
                &[0, 15, 0, 70, 82, 171, 205, 8, 0, 16, 0, 24, 5, 32, 0, 40, 2][..],
            ),
            (
                60037,
                &[
                    0, 53, 0, 234, 96, 171, 205, 10, 46, 10, 22, 8, 0, 16, 1, 24, 1, 34, 0, 40, 1,
                    50, 0, 58, 0, 64, 0, 72, 0, 80, 0, 88, 0, 34, 20, 8, 0, 18, 6, 8, 0, 16, 0, 24,
                    0, 24, 0, 40, 0, 48, 0, 56, 0, 64, 0,
                ][..],
            ),
        ] {
            let frame = Frame {
                marker: 0,
                packet_id: id,
                packet_index: 0xabcd,
                payload: vec![8, 0],
            };
            assert!(state.respond(&frame, None).is_none());
            assert!(state.respond(&frame, Some(190002)).is_none());
            let response = state.respond(&frame, Some(190001)).unwrap();
            assert_eq!(
                encode_frame(response.packet_id, response.packet_index, &response.payload).unwrap(),
                expected
            );
            let compressed = Frame { marker: 1, ..frame };
            assert!(state.respond(&compressed, Some(190001)).is_none());
        }
        drop(state);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn exercise_update_persists_and_reloads() {
        let path = path();
        std::fs::write(&path, STATE).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        let owned = owned();
        let state = PlayerState::load(&path, Region::Jp, profile(), &owned).unwrap();
        let success = update(&state, vec![1, 2], vec![3]);
        assert_eq!(success.packet_id, 18_009);
        assert_eq!(success.packet_index, 0xabcd);
        assert_eq!(success.payload, [8, 0]);
        let stored = std::fs::read_to_string(&path).unwrap();
        let value: serde_json::Value = serde_json::from_str(&stored).unwrap();
        assert_eq!(
            value["exercise"]["vanguard_ship_id_list"],
            serde_json::json!([1, 2])
        );
        assert_eq!(
            value["exercise"]["main_ship_id_list"],
            serde_json::json!([3])
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        drop(state);
        let reloaded = PlayerState::load(&path, Region::Jp, profile(), &owned).unwrap();
        let status = reloaded
            .respond(
                &Frame {
                    marker: 0,
                    packet_id: 18_001,
                    packet_index: 4,
                    payload: vec![8, 0],
                },
                Some(190001),
            )
            .unwrap();
        let exercise = exercise::ExerciseData::decode(status.payload.as_slice()).unwrap();
        assert_eq!(exercise.vanguard_ship_id_list, [1, 2]);
        assert_eq!(exercise.main_ship_id_list, [3]);
        drop(reloaded);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn rival_replacement_persists_consumption_targets_and_candidate_pool() {
        #[derive(Clone, PartialEq, Message)]
        struct Response {
            #[prost(uint32, required, tag = "1")]
            result: u32,
            #[prost(bytes = "vec", repeated, tag = "2")]
            target_list: Vec<Vec<u8>>,
        }

        fn replace_frame(index: u16) -> Frame {
            Frame {
                marker: 0,
                packet_id: 18_003,
                packet_index: index,
                payload: vec![8, 0],
            }
        }

        fn status(state: &PlayerState) -> exercise::ExerciseData {
            let response = state
                .respond(
                    &Frame {
                        marker: 0,
                        packet_id: 18_001,
                        packet_index: 9,
                        payload: vec![8, 0],
                    },
                    Some(190001),
                )
                .unwrap();
            exercise::ExerciseData::decode(response.payload.as_slice()).unwrap()
        }

        let path = path();
        let mut config: serde_json::Value = serde_json::from_str(STATE).unwrap();
        config["exercise"]["target_list"] = serde_json::to_value(vec![
            exercise::RivalData {
                id: 200002,
                level: 110,
                name: "Next".into(),
                score: 20,
                rank: 2,
            }
            .encode_to_vec(),
        ])
        .unwrap();
        config["exercise_rivals"] = serde_json::json!([
            {"id": 200001, "level": 120, "name": "Closest", "score": 10, "rank": 1},
            {"id": 200002, "level": 110, "name": "Next", "score": 20, "rank": 2},
            {"id": 0, "level": 1, "name": "Invalid", "score": 0, "rank": 1},
            {"id": 190001, "level": 1, "name": "Self", "score": 0, "rank": 1},
            {"id": 200001, "level": 1, "name": "Duplicate", "score": 0, "rank": 1}
        ]);
        std::fs::write(&path, serde_json::to_vec(&config).unwrap()).unwrap();
        let owned = owned();
        let state = PlayerState::load(&path, Region::Jp, profile(), &owned).unwrap();
        let success = state
            .replace_rivals(&replace_frame(7), Some(190001))
            .unwrap();
        assert_eq!(
            success
                .iter()
                .map(|frame| frame.packet_id)
                .collect::<Vec<_>>(),
            [18_004, 18_005]
        );
        assert_eq!(success[0].packet_index, 7);
        assert_eq!(success[1].packet_index, 7);
        let response = Response::decode(success[0].payload.as_slice()).unwrap();
        assert_eq!(response.result, 0);
        let chosen = exercise::RivalData::decode(response.target_list[0].as_slice()).unwrap();
        assert_eq!(chosen.id, 200001);
        let current = status(&state);
        assert_eq!(current.flash_target_count, 3);
        assert_eq!(
            exercise::RivalData::decode(current.target_list[0].as_slice())
                .unwrap()
                .id,
            200001
        );
        let stored: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(stored["exercise"]["flash_target_count"], 2);
        assert_eq!(
            stored["exercise"]["target_list"].as_array().unwrap().len(),
            1
        );
        assert_eq!(stored["exercise_rivals"].as_array().unwrap().len(), 2);

        let moved = path.with_extension("saved");
        std::fs::rename(&path, &moved).unwrap();
        std::fs::create_dir(&path).unwrap();
        let failed = state
            .replace_rivals(&replace_frame(8), Some(190001))
            .unwrap();
        assert_eq!(failed.len(), 1);
        assert_eq!(failed[0].packet_id, 18_004);
        assert_eq!(
            Response::decode(failed[0].payload.as_slice())
                .unwrap()
                .result,
            1
        );
        let unchanged = status(&state);
        assert_eq!(unchanged.flash_target_count, 3);
        assert_eq!(
            exercise::RivalData::decode(unchanged.target_list[0].as_slice())
                .unwrap()
                .id,
            200001
        );
        std::fs::remove_dir(&path).unwrap();
        std::fs::rename(&moved, &path).unwrap();

        drop(state);
        let reloaded = PlayerState::load(&path, Region::Jp, profile(), &owned).unwrap();
        let after_restart = status(&reloaded);
        assert_eq!(after_restart.flash_target_count, 3);
        assert_eq!(
            exercise::RivalData::decode(after_restart.target_list[0].as_slice())
                .unwrap()
                .id,
            200001
        );
        drop(reloaded);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn invalid_fleet_and_failed_persistence_preserve_state() {
        let path = path();
        std::fs::write(&path, STATE).unwrap();
        let owned = owned();
        let state = PlayerState::load(&path, Region::Jp, profile(), &owned).unwrap();
        let original = std::fs::read(&path).unwrap();
        assert_eq!(update(&state, vec![], vec![1]).payload, [8, 1]);
        assert_eq!(update(&state, vec![1, 2, 3, 4], vec![5]).payload, [8, 1]);
        assert_eq!(update(&state, vec![999], vec![1]).payload, [8, 1]);
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert!(
            state
                .respond(
                    &Frame {
                        marker: 0,
                        packet_id: 18_008,
                        packet_index: 8,
                        payload: vec![0x80],
                    },
                    Some(190001),
                )
                .is_none()
        );
        let moved = path.with_extension("saved");
        std::fs::rename(&path, &moved).unwrap();
        std::fs::create_dir(&path).unwrap();
        assert_eq!(update(&state, vec![1], vec![2]).payload, [8, 1]);
        let status = state
            .respond(
                &Frame {
                    marker: 0,
                    packet_id: 18_001,
                    packet_index: 4,
                    payload: vec![8, 0],
                },
                Some(190001),
            )
            .unwrap();
        let exercise = exercise::ExerciseData::decode(status.payload.as_slice()).unwrap();
        assert!(exercise.vanguard_ship_id_list.is_empty());
        assert!(exercise.main_ship_id_list.is_empty());
        std::fs::remove_dir(&path).unwrap();
        std::fs::rename(moved, &path).unwrap();
        drop(state);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn ship_lock_and_exercise_share_atomic_persisted_progress() {
        let path = path();
        let mut document: serde_json::Value = serde_json::from_str(STATE).unwrap();
        document["ship_locks"] = serde_json::json!({"99": true});
        std::fs::write(&path, serde_json::to_vec(&document).unwrap()).unwrap();
        let owned = owned();
        fn lock_test(state: &PlayerState, frame: &Frame, owned: &BTreeSet<u32>) -> Option<Frame> {
            crate::ship::lock::handle(frame, owned, |ids, locked| {
                state
                    .write(Some(190001), |doc| {
                        for id in ids {
                            doc.ship_locks.insert(*id, locked);
                        }
                        Ok::<_, ()>(())
                    })
                    .unwrap()
                    .is_ok()
            })
        }
        let state = PlayerState::load(&path, Region::Jp, profile(), &owned).unwrap();
        assert!(
            state
                .read(Some(190001), |p| p.ship_locks.clone())
                .unwrap()
                .is_empty()
        );
        let lock = Frame {
            marker: 0,
            packet_id: 12_022,
            packet_index: 19,
            payload: vec![8, 1, 8, 2, 16, 1],
        };
        let response = lock_test(&state, &lock, &owned).unwrap();
        assert_eq!(response.packet_id, 12_023);
        assert_eq!(response.packet_index, 19);
        assert_eq!(response.payload, [8, 0]);
        assert_eq!(
            state.read(Some(190001), |p| p.ship_locks.clone()).unwrap(),
            BTreeMap::from([(1, true), (2, true)])
        );
        assert!(state.read(None, |p| p.ship_locks.clone()).is_none());
        let unlock = Frame {
            payload: vec![8, 1, 8, 1, 16, 0],
            packet_index: 20,
            ..lock
        };
        assert_eq!(lock_test(&state, &unlock, &owned).unwrap().payload, [8, 0]);
        let fleet = update(&state, vec![1, 2], vec![3]);
        assert_eq!(fleet.payload, [8, 0]);
        let stored: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(
            stored["ship_locks"],
            serde_json::json!({"1": false, "2": true})
        );
        assert_eq!(
            stored["exercise"]["vanguard_ship_id_list"],
            serde_json::json!([1, 2])
        );
        drop(state);
        let reloaded = PlayerState::load(&path, Region::Jp, profile(), &owned).unwrap();
        assert_eq!(
            reloaded
                .read(Some(190001), |p| p.ship_locks.clone())
                .unwrap(),
            BTreeMap::from([(1, false), (2, true)])
        );
        let invalid = Frame {
            payload: vec![8, 1, 8, 99, 16, 0],
            ..lock
        };
        assert_eq!(
            lock_test(&reloaded, &invalid, &owned).unwrap().payload,
            [8, 1]
        );
        assert_eq!(
            reloaded
                .read(Some(190001), |p| p.ship_locks.clone())
                .unwrap(),
            BTreeMap::from([(1, false), (2, true)])
        );
        drop(reloaded);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn rejects_overlarge_meowfficer_state_on_load() {
        let path = path();
        let mut document: serde_json::Value = serde_json::from_str(STATE).unwrap();
        let over_limit = crate::meowfficer::overview::MAX_COMMANDERS + 1;
        let commanders: serde_json::Map<String, serde_json::Value> = (1..=over_limit)
            .map(|id| {
                (
                    id.to_string(),
                    serde_json::json!({ "template_id": 1, "level": 1, "exp": 0, "is_locked": 0,
                        "ability": [], "ability_origin": [], "ability_time": 0, "skill": [],
                        "used_pt": 0, "name": "", "rename_time": 0,
                        "home_clean_time": null, "home_play_time": null, "home_feed_time": null }),
                )
            })
            .collect();
        document["meowfficer"] = serde_json::json!({ "commanders": commanders });
        std::fs::write(&path, serde_json::to_vec(&document).unwrap()).unwrap();
        let error = match PlayerState::load(&path, Region::Jp, profile(), &owned()) {
            Ok(_) => panic!("oversized state was accepted"),
            Err(error) => error,
        };
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        std::fs::remove_file(path).unwrap();
    }
}
