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
    fs::{self, File},
    io::{self, Read},
    path::Path,
    sync::Mutex,
};

pub struct PlayerState {
    account_id: u32,
    store: Store<PlayerDocument>,
    operations: Mutex<()>,
    owned_ship_ids: BTreeSet<u32>,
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
        _ship_rename_info: &BTreeMap<u32, crate::ship_rename::ShipRenameInfo>,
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
        let mut document: PlayerDocument = serde_json::from_slice(&data).map_err(|_| invalid())?;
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
        document
            .ship_locks
            .retain(|id, _| owned_ship_ids.contains(id));
        document
            .ship_preferences
            .retain(|id, flag| owned_ship_ids.contains(id) && *flag <= 1);
        document
            .ship_names
            .retain(|id, _| owned_ship_ids.contains(id));
        if document.fleet_groups.is_none() {
            document.fleet_groups = snapshot_fleet_groups.map(|groups| groups.to_vec());
        }
        Ok(Self {
            account_id: document.account_id,
            store: Store::open(path, document, state_permissions),
            operations: Mutex::new(()),
            owned_ship_ids: owned_ship_ids.clone(),
        })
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
                let membership = match self.store.read(|p| p.guild_membership) {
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
        let _guard = self.operations.lock().ok()?;
        let groups = self
            .store
            .read(|p| p.fleet_groups.clone().unwrap_or_default());
        let persist = |groups| {
            self.store
                .write(|updated| {
                    updated.fleet_groups = Some(groups);
                    Ok::<_, ()>(())
                })
                .is_ok()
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
    use super::PlayerDocument as PlayerStateDocument;
    use super::*;
    use crate::protocol::encode_frame;
    use prost::Message;
    use std::path::PathBuf;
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
        fn lock_test(state: &PlayerState, frame: &Frame, owned: &BTreeSet<u32>) -> Option<Frame> {
            crate::ship_lock::handle(frame, owned, |ids, locked| {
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
}
