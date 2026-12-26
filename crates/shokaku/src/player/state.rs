use super::{
    document::{Membership, PlayerDocument},
    exercise, guild,
    store::{Store, StoreError},
};
use crate::protocol::Frame;
use prost::Message;
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io,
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

mod load;

impl PlayerDocument {
    pub(crate) fn finish_current_values(&mut self) {
        self.take_weapon_owners();
        if self.ship_build_queue.is_some() && self.build_counters.is_some() {
            self.collected_build_slots = None;
        }
        crate::dorm3d::rows::adopt(self);
        if let (Some(rows), Some(battle)) = (&mut self.daily_rows, &self.battle_packets) {
            rows.release_counts(battle);
        }
        if self.meowfficer.is_some() {
            self.cat_fields = None;
            self.cat_usage = None;
        }
        if self.meowfficer_economy.is_some() {
            self.cat_usage = None;
        }
        self.store_training();
        self.take_activity_fields();
        if let (Some(tasks), Some(dorm)) = (
            &mut self.tasks,
            self.dorm3d.as_ref().and_then(|s| s.weekly_task.as_ref()),
        ) {
            tasks.store_dorm_task(dorm.id);
        }
        if self.activity_permanent.is_some() {
            self.empty_permanent_list = false;
        }
        self.take_profile_values();
        self.take_profile_groups();
        self.take_stories();
        if self.profile_slots.is_some() {
            self.take_manga_words();
        }
        self.take_capacities();
        if self.mailbox.is_some() {
            self.mail_counts = None;
        }
        if self.compensation.is_some() {
            self.compensation_counts = None;
        }
        self.take_research_fields();
        self.take_academy_fields();
        self.take_handbook_fields();
        self.migrate_collection_awards();
        if self.trophies.is_none() {
            self.import_trophies();
        }
        self.store_trophies();
        self.take_chapter_fields();
        self.store_letters();
        if let (Some(tasks), Some(research)) = (&mut self.tasks, &mut self.technology_research) {
            tasks.import_research(research);
        }
    }
}

impl PlayerState {
    pub fn prepared_login_source(
        &self,
        region: crate::login::Region,
        grant: Option<&crate::ship::grant::GrantPlan>,
        data: Option<&crate::player::gamedata::GameData>,
    ) -> io::Result<crate::login::tables::Source> {
        let source = self.login_source(region)?;
        if !matches!(source, crate::login::tables::Source::Empty) {
            return Ok(source);
        }
        let Some(creation) = self.store.read(|d| d.account_creation.clone()) else {
            return Ok(source);
        };
        let snapshot = creation
            .snapshot(region, data)
            .ok_or_else(|| io::Error::other("invalid saved account creation"))?;
        self.store
            .write_with_login(|doc| {
                crate::login::tables::seed_document(doc, &snapshot);
                doc.configure_account(grant, data)?;
                doc.finish_current_values();
                Ok::<_, io::Error>(((), Some(snapshot)))
            })
            .map_err(|e| match e {
                StoreError::Persist(e) | StoreError::Rejected(e) => e,
            })?;
        self.login_source(region)
    }
    pub fn login_source(
        &self,
        region: crate::login::Region,
    ) -> io::Result<crate::login::tables::Source> {
        crate::login::tables::source(&self.state_path, region, self.account_id)
    }

    pub fn set_peer_state_paths(&mut self, paths: Vec<PathBuf>) {
        self.peer_state_paths = paths;
    }

    fn peer_fields(path: &Path) -> Option<super::database::Fields> {
        match super::database::inspect(path).ok()? {
            Some(fields) => Some(fields),
            None => serde_json::from_slice(&super::store::legacy(path).ok()??).ok(),
        }
    }

    fn peer_state_path(&self, commander_id: u32) -> Option<&Path> {
        let region = self.store.read(|document| document.region.clone());
        self.peer_state_paths
            .iter()
            .map(PathBuf::as_path)
            .find(|path| {
                Self::peer_fields(path).is_some_and(|doc| {
                    doc.get("region").and_then(|v| v.as_str()) == Some(&region)
                        && doc.get("commander_id").and_then(|v| v.as_u64())
                            == Some(u64::from(commander_id))
                })
            })
    }

    pub fn peer_island(&self, commander_id: u32) -> Option<crate::proto::Sc21201> {
        let mut fields = Self::peer_fields(self.peer_state_path(commander_id)?)?;
        let saved: crate::island::snapshot::IslandState =
            serde_json::from_value(fields.remove("island")?).ok()?;
        if !saved.valid(commander_id) {
            return None;
        }
        crate::proto::Sc21201::decode(saved.snapshot.as_slice()).ok()
    }

    fn update_island_inbox<R>(path: &Path, update: impl FnOnce(&mut Vec<u32>) -> R) -> Option<R> {
        use redb::{ReadableTable, TableDefinition};
        const TABLE: TableDefinition<&str, &[u8]> = TableDefinition::new("island_invites");
        if super::database::inspect(path).ok()?.is_none() {
            let fields = Self::peer_fields(path)?;
            let db = redb::Database::create(super::database::path(path)).ok()?;
            super::database::update(&db, None, &fields).ok()?;
        }
        let db = super::database::open(&super::database::path(path)).ok()?;
        let tx = db.begin_write().ok()?;
        let result = {
            let mut table = tx.open_table(TABLE).ok()?;
            let mut invites = if let Some(bytes) = table.get("pending").ok()? {
                serde_json::from_slice(bytes.value()).ok()?
            } else {
                match fs::read(path.with_extension("island-inbox")) {
                    Ok(bytes) => serde_json::from_slice(&bytes).ok()?,
                    Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
                    Err(_) => return None,
                }
            };
            let result = update(&mut invites);
            table
                .insert("pending", serde_json::to_vec(&invites).ok()?.as_slice())
                .ok()?;
            result
        };
        tx.commit().ok()?;
        Some(result)
    }

    pub fn queue_peer_island_invite(&self, receiver_id: u32, inviter_id: u32) -> bool {
        self.peer_state_path(receiver_id)
            .and_then(|path| {
                Self::update_island_inbox(path, |invites| {
                    if invites.contains(&inviter_id) {
                        return true;
                    }
                    if invites.len() >= 500 {
                        return false;
                    }
                    invites.push(inviter_id);
                    true
                })
            })
            .unwrap_or(false)
    }

    pub fn take_island_invites(&self, commander_id: u32) -> Option<Vec<u32>> {
        (commander_id == self.account_id)
            .then(|| Self::update_island_inbox(&self.state_path, std::mem::take))?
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
        let _operations = self.operations.lock().unwrap_or_else(|e| e.into_inner());
        Some((|| {
            let path = self.peer_state_path(peer_id).ok_or(())?;
            let _peer_lock = load::lock_state(path).map_err(|_| ())?;
            let original = Self::peer_fields(path).ok_or(())?;
            let mut peer: PlayerDocument =
                serde_json::from_value(serde_json::Value::Object(original.clone()))
                    .map_err(|_| ())?;
            if peer.commander_id != peer_id || !self.store.read(|doc| doc.region == peer.region) {
                return Err(());
            }
            let db = redb::Database::create(super::database::path(path)).map_err(|_| ())?;
            let previous = super::database::read(&db).map_err(|_| ())?;
            let mut committed = None;
            match self.store.write(|doc| {
                let result = update(doc, &mut peer).ok_or(())?;
                let fields = super::database::fields(&peer).map_err(|_| ())?;
                super::database::update(&db, previous.as_ref(), &fields).map_err(|_| ())?;
                committed = Some(fields);
                Ok(result)
            }) {
                Ok(result) => Ok(result),
                Err(StoreError::Persist(_)) => {
                    if let Some(committed) = committed {
                        super::database::update(&db, Some(&committed), &original)
                            .map_err(|_| ())?;
                    }
                    Err(())
                }
                Err(StoreError::Rejected(())) => Err(()),
            }
        })())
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
        let _guard = self.operations.lock().unwrap_or_else(|e| e.into_inner());
        Some(self.store.apply_with_login(
            |doc| {
                let before = doc.counters();
                let commissions = doc.repeated_commissions();
                let result = f(doc)?;
                doc.forget_replaced_commissions(&commissions);
                doc.update_stats(before);
                Ok((result, None))
            },
            |doc| {
                doc.take_ship_writes()?;
                doc.finish_current_values();
                Ok(())
            },
        ))
    }

    pub(crate) fn create_login(
        &self,
        commander: u32,
        grant: Option<&crate::ship::grant::GrantPlan>,
        data: Option<&crate::player::gamedata::GameData>,
        f: impl FnOnce(&mut PlayerDocument) -> Result<crate::login::snapshot::Snapshot, u32>,
    ) -> Option<Result<(), StoreError<u32>>> {
        if commander != self.account_id {
            return None;
        }
        let _guard = self.operations.lock().unwrap_or_else(|e| e.into_inner());
        Some(self.store.write_with_login(|doc| {
            let snapshot = f(doc)?;
            crate::login::tables::seed_document(doc, &snapshot);
            doc.configure_account(grant, data).map_err(|_| 1u32)?;
            doc.finish_current_values();
            Ok(((), Some(snapshot)))
        }))
    }

    pub(crate) fn write_island_presence<R, E>(
        &self,
        commander: u32,
        timestamp: Option<u32>,
        update: impl FnOnce(&mut PlayerDocument) -> Result<R, E>,
    ) -> Option<Result<R, StoreError<E>>> {
        let mut heartbeat = self
            .island_heartbeat
            .lock()
            .unwrap_or_else(|e| e.into_inner());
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
        *self
            .island_heartbeat
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    pub fn replace_rivals(&self, frame: &Frame, authenticated: Option<u32>) -> Option<Vec<Frame>> {
        if authenticated != Some(self.account_id) {
            return None;
        }
        let _guard = self.operations.lock().unwrap_or_else(|e| e.into_inner());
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
        let _guard = self.operations.lock().unwrap_or_else(|e| e.into_inner());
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
            60_037 => self.respond_guild(frame, snapshot),
            _ => None,
        }
    }

    fn respond_guild(
        &self,
        frame: &Frame,
        snapshot: Option<&crate::login::snapshot::Snapshot>,
    ) -> Option<Frame> {
        let now = crate::network::router::Clock::unix_seconds(&crate::network::router::SystemClock);
        if frame.marker == 0
            && frame.payload == [8, 0]
            && self.store.read(|doc| {
                doc.guild_info
                    .as_deref()
                    .and_then(|bytes| crate::proto::Sc60000::decode(bytes).ok())
                    .is_some_and(|info| {
                        info.guild.base.kick_leader_cd != 0 && info.guild.base.kick_leader_cd <= now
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
        let display = crate::guild::guild_profile::profile_display(snapshot);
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
            return guild::project_member(response, commander_id, display.as_ref(), liveness);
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
        let _guard = self.operations.lock().unwrap_or_else(|e| e.into_inner());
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
mod tests;
