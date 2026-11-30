use super::{
    document::{Membership, PlayerDocument},
    exercise, guild,
    store::{MAX_STATE_BYTES, Store, StoreError},
};
use crate::protocol::Frame;
use prost::Message;
use std::{
    collections::BTreeSet,
    fs::{self, File, OpenOptions},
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

impl PlayerState {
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
mod tests;
