use super::{commander_lookup::AuthenticatedProfile, exercise, guild};
use crate::{login::Region, protocol::Frame};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

const MAX_STATE_BYTES: usize = 1_048_576;

#[derive(Clone)]
struct PlayerProgress {
    exercise: exercise::ExerciseData,
    ship_locks: BTreeMap<u32, bool>,
    fleet_groups: Option<Vec<Vec<u8>>>,
}

pub struct PlayerState {
    region: String,
    account_id: u32,
    commander_id: u32,
    progress: Mutex<PlayerProgress>,
    guild_membership: Membership,
    state_path: PathBuf,
    state_permissions: fs::Permissions,
    owned_ship_ids: BTreeSet<u32>,
    exercise_rivals: Option<Vec<exercise::RivalData>>,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Membership {
    NotJoined,
    Joined,
    Unknown,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlayerStateDocument {
    region: String,
    account_id: u32,
    commander_id: u32,
    exercise: exercise::ExerciseData,
    guild_membership: Membership,
    #[serde(default)]
    exercise_rivals: Option<Vec<exercise::RivalData>>,
    #[serde(default)]
    ship_locks: BTreeMap<u32, bool>,
    #[serde(default)]
    fleet_groups: Option<Vec<Vec<u8>>>,
}

#[derive(Serialize)]
struct PersistedPlayerState<'a> {
    region: &'a str,
    account_id: u32,
    commander_id: u32,
    exercise: &'a exercise::ExerciseData,
    guild_membership: &'a Membership,
    #[serde(skip_serializing_if = "Option::is_none")]
    exercise_rivals: &'a Option<Vec<exercise::RivalData>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    ship_locks: &'a BTreeMap<u32, bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fleet_groups: &'a Option<Vec<Vec<u8>>>,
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
        let path = path.as_ref();
        let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid player state");
        let state_permissions = fs::metadata(path)?.permissions();
        let mut data = Vec::new();
        File::open(path)?
            .take((MAX_STATE_BYTES + 1) as u64)
            .read_to_end(&mut data)?;
        if data.len() > MAX_STATE_BYTES {
            return Err(invalid());
        }
        let document: PlayerStateDocument = serde_json::from_slice(&data).map_err(|_| invalid())?;
        let matches_region = matches!(
            (Region::parse(&document.region), region),
            (Some(Region::Jp), Region::Jp)
                | (Some(Region::En), Region::En)
                | (Some(Region::Cn), Region::Cn)
                | (Some(Region::Kr), Region::Kr)
                | (Some(Region::Tw), Region::Tw)
        );
        if !matches_region
            || document.account_id != profile.account_id
            || document.commander_id != profile.commander_id
        {
            return Err(invalid());
        }
        let mut exercise_rivals = document.exercise_rivals;
        if let Some(rivals) = exercise_rivals.as_mut() {
            let mut rival_ids = BTreeSet::new();
            rivals.retain(|rival| {
                rival.id != 0
                    && rival.id != document.commander_id
                    && rival_ids.insert(rival.id)
                    && !rival.name.is_empty()
                    && rival.name.len() <= 256
            });
        }
        let mut ship_locks = document.ship_locks;
        ship_locks.retain(|id, _| owned_ship_ids.contains(id));
        Ok(Self {
            region: document.region,
            account_id: document.account_id,
            commander_id: document.commander_id,
            progress: Mutex::new(PlayerProgress {
                exercise: document.exercise,
                ship_locks,
                fleet_groups: document
                    .fleet_groups
                    .or_else(|| snapshot_fleet_groups.map(|groups| groups.to_vec())),
            }),
            guild_membership: document.guild_membership,
            state_path: path.to_path_buf(),
            state_permissions,
            owned_ship_ids: owned_ship_ids.clone(),
            exercise_rivals,
        })
    }

    fn persist_progress(&self, progress: &PlayerProgress) -> io::Result<()> {
        static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);
        let document = PersistedPlayerState {
            region: &self.region,
            account_id: self.account_id,
            commander_id: self.commander_id,
            exercise: &progress.exercise,
            guild_membership: &self.guild_membership,
            exercise_rivals: &self.exercise_rivals,
            ship_locks: &progress.ship_locks,
            fleet_groups: &progress.fleet_groups,
        };
        let bytes = serde_json::to_vec(&document)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        if bytes.len() > MAX_STATE_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "player state exceeds size limit",
            ));
        }
        let parent = self
            .state_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let name = self.state_path.file_name().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "invalid player state path")
        })?;
        let mut last_error = None;
        for _ in 0..32 {
            let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
            let mut temp_name = name.to_os_string();
            temp_name.push(format!(".{}.{}.tmp", std::process::id(), id));
            let temp_path = parent.join(temp_name);
            let mut file = match OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temp_path)
            {
                Ok(file) => file,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    last_error = Some(error);
                    continue;
                }
                Err(error) => return Err(error),
            };
            let result = file
                .set_permissions(self.state_permissions.clone())
                .and_then(|()| file.write_all(&bytes))
                .and_then(|()| file.sync_all());
            drop(file);
            if let Err(error) = result {
                let _ = fs::remove_file(&temp_path);
                return Err(error);
            }
            if let Err(error) = fs::rename(&temp_path, &self.state_path) {
                let _ = fs::remove_file(&temp_path);
                return Err(error);
            }
            return Ok(());
        }
        Err(last_error.unwrap_or_else(|| {
            io::Error::new(
                io::ErrorKind::AlreadyExists,
                "could not create player state file",
            )
        }))
    }

    pub fn replace_rivals(&self, frame: &Frame, authenticated: Option<u32>) -> Option<Vec<Frame>> {
        if authenticated != Some(self.account_id) {
            return None;
        }
        let mut progress = self.progress.lock().ok()?;
        let candidates = self.exercise_rivals.as_deref().unwrap_or_default();
        let mut pending = None;
        let responses =
            exercise::replace_rivals(frame, &progress.exercise, candidates, |selected| {
                let mut updated = progress.clone();
                updated.exercise.flash_target_count =
                    updated.exercise.flash_target_count.saturating_sub(1);
                updated.exercise.target_list =
                    selected.iter().map(Message::encode_to_vec).collect();
                if self.persist_progress(&updated).is_err() {
                    return false;
                }
                pending = Some(updated);
                true
            });
        if let Some(updated) = pending {
            *progress = updated;
        }
        responses
    }

    pub fn ship_locks(&self, authenticated: Option<u32>) -> Option<BTreeMap<u32, bool>> {
        if authenticated != Some(self.account_id) {
            return None;
        }
        Some(self.progress.lock().ok()?.ship_locks.clone())
    }

    pub fn fleet_groups(&self, authenticated: Option<u32>) -> Option<Vec<Vec<u8>>> {
        if authenticated != Some(self.account_id) {
            return None;
        }
        self.progress.lock().ok()?.fleet_groups.clone()
    }

    pub fn respond(&self, frame: &Frame, authenticated: Option<u32>) -> Option<Frame> {
        if authenticated != Some(self.account_id) {
            return None;
        }
        match frame.packet_id {
            18001 | 18_104 => {
                let progress = self.progress.lock().ok()?;
                if frame.packet_id == 18_104 {
                    exercise::rival_info(
                        frame,
                        &progress.exercise,
                        self.exercise_rivals.as_deref().unwrap_or_default(),
                    )
                } else {
                    exercise::handle(frame, Some(&progress.exercise))
                }
            }
            18_006 => {
                exercise::power_rank(frame, self.exercise_rivals.as_deref().unwrap_or_default())
            }
            18_008 => {
                let mut progress = self.progress.lock().ok()?;
                exercise::update(frame, &self.owned_ship_ids, |vanguard, main| {
                    let mut updated = progress.clone();
                    updated.exercise.vanguard_ship_id_list = vanguard.to_vec();
                    updated.exercise.main_ship_id_list = main.to_vec();
                    if self.persist_progress(&updated).is_err() {
                        return false;
                    }
                    *progress = updated;
                    true
                })
            }
            12_022 => {
                let mut progress = self.progress.lock().ok()?;
                crate::ship_lock::handle(frame, &self.owned_ship_ids, |ship_ids, locked| {
                    let mut updated = progress.clone();
                    for ship_id in ship_ids {
                        updated.ship_locks.insert(*ship_id, locked);
                    }
                    if self.persist_progress(&updated).is_err() {
                        return false;
                    }
                    *progress = updated;
                    true
                })
            }
            60_037 => {
                let membership = match self.guild_membership {
                    Membership::NotJoined => guild::GuildMembership::NotJoined,
                    Membership::Joined => guild::GuildMembership::Joined,
                    Membership::Unknown => guild::GuildMembership::Unknown,
                };
                guild::handle(
                    frame,
                    guild::CommanderAuthentication::Authenticated,
                    membership,
                )
            }
            _ => None,
        }
    }

    pub fn respond_fleet(&self, frame: &Frame, authenticated: Option<u32>) -> Option<Vec<u8>> {
        if authenticated != Some(self.account_id) {
            return None;
        }
        let mut progress = self.progress.lock().ok()?;
        let groups = progress.fleet_groups.clone().unwrap_or_default();
        let persist = |groups| {
            let mut updated = progress.clone();
            updated.fleet_groups = Some(groups);
            if self.persist_progress(&updated).is_err() {
                return false;
            }
            *progress = updated;
            true
        };
        match frame.packet_id {
            12102 => crate::fleet::update(frame, &groups, &self.owned_ship_ids, persist),
            12104 => crate::fleet::rename(frame, &groups, persist),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::encode_frame;
    use prost::Message;
    use std::sync::atomic::{AtomicU64, Ordering};

    const STATE: &str = r#"{"region":"JP","account_id":190001,"commander_id":190001,"exercise":{"score":0,"rank":0,"fight_count":5,"fight_count_reset_time":0,"flash_target_count":3,"vanguard_ship_id_list":[],"main_ship_id_list":[],"target_list":[]},"guild_membership":"not_joined"}"#;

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
                    0, 53, 0, 234, 96, 171, 205, 10, 46, 10, 22, 8, 0, 16, 0, 24, 0, 34, 0, 40, 0,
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
        let state = PlayerState::load(&path, Region::Jp, profile(), &owned).unwrap();
        assert!(state.ship_locks(Some(190001)).unwrap().is_empty());
        let lock = Frame {
            marker: 0,
            packet_id: 12_022,
            packet_index: 19,
            payload: vec![8, 1, 8, 2, 16, 1],
        };
        let response = state.respond(&lock, Some(190001)).unwrap();
        assert_eq!(response.packet_id, 12_023);
        assert_eq!(response.packet_index, 19);
        assert_eq!(response.payload, [8, 0]);
        assert_eq!(
            state.ship_locks(Some(190001)).unwrap(),
            BTreeMap::from([(1, true), (2, true)])
        );
        assert!(state.ship_locks(None).is_none());
        let unlock = Frame {
            payload: vec![8, 1, 8, 1, 16, 0],
            packet_index: 20,
            ..lock
        };
        assert_eq!(
            state.respond(&unlock, Some(190001)).unwrap().payload,
            [8, 0]
        );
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
            reloaded.ship_locks(Some(190001)).unwrap(),
            BTreeMap::from([(1, false), (2, true)])
        );
        let invalid = Frame {
            payload: vec![8, 1, 8, 99, 16, 0],
            ..lock
        };
        assert_eq!(
            reloaded.respond(&invalid, Some(190001)).unwrap().payload,
            [8, 1]
        );
        assert_eq!(
            reloaded.ship_locks(Some(190001)).unwrap(),
            BTreeMap::from([(1, false), (2, true)])
        );
        drop(reloaded);
        std::fs::remove_file(path).unwrap();
    }
}
