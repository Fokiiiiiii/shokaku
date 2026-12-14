use super::{PlayerDocument, PlayerState, Store};
use crate::{login::Region, player::commander_lookup::AuthenticatedProfile};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io,
    path::Path,
    sync::Mutex,
};

mod validation;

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
        Self::load_account(
            path,
            region,
            profile,
            owned_ship_ids,
            snapshot_fleet_groups,
            None,
            |_| Ok(()),
        )
    }

    pub fn load_account(
        path: impl AsRef<Path>,
        region: Region,
        profile: AuthenticatedProfile,
        owned_ship_ids: &BTreeSet<u32>,
        snapshot_fleet_groups: Option<&[Vec<u8>]>,
        snapshot: Option<&crate::login::snapshot::Snapshot>,
        validate_login: impl FnOnce(&PlayerDocument) -> io::Result<()>,
    ) -> io::Result<Self> {
        Self::load_prepared(
            path,
            region,
            profile,
            owned_ship_ids,
            snapshot_fleet_groups,
            snapshot,
            |doc| validate_login(doc),
        )
    }
    pub fn load_prepared(
        path: impl AsRef<Path>,
        region: Region,
        profile: AuthenticatedProfile,
        owned_ship_ids: &BTreeSet<u32>,
        snapshot_fleet_groups: Option<&[Vec<u8>]>,
        snapshot: Option<&crate::login::snapshot::Snapshot>,
        prepare: impl FnOnce(&mut PlayerDocument) -> io::Result<()>,
    ) -> io::Result<Self> {
        let path = path.as_ref();
        let lock = lock_state(path)?;
        let previous = crate::player::database::load_existing(path)?;
        let mut document: PlayerDocument = if let Some(fields) = &previous {
            serde_json::from_value(serde_json::Value::Object(fields.clone()))?
        } else if let Some(bytes) = crate::player::store::legacy(path)? {
            let imported = serde_json::from_slice(&bytes).map_err(|_| validation::invalid())?;
            validation::validate_document(&imported, region, &profile)?;
            imported
        } else {
            PlayerDocument {
                region: region.code().into(),
                account_id: profile.account_id,
                commander_id: profile.commander_id,
                ..Default::default()
            }
        };
        reset_meowfficer_scene(&mut document);
        let mut stored_input = None;
        if previous.is_some() && document.account_rows_version < 2 {
            if let crate::login::tables::Source::Saved(saved) =
                crate::login::tables::source(path, region, profile.account_id)?
            {
                crate::login::tables::seed_document(&mut document, &saved);
                stored_input = Some(saved);
            } else {
                document.account_rows_version = 2;
            }
        }
        if previous.is_none()
            && let Some(snapshot) = snapshot
        {
            crate::login::tables::seed_document(&mut document, snapshot);
        }
        validation::validate_document(&document, region, &profile)?;
        normalize_document(&mut document, owned_ship_ids, snapshot_fleet_groups)?;
        prepare(&mut document)?;
        Ok(Self {
            _lock: lock,
            state_path: path.to_path_buf(),
            account_id: document.account_id,
            store: Store::open(
                path,
                document,
                previous.as_ref(),
                stored_input
                    .as_ref()
                    .or(snapshot.filter(|_| previous.is_none())),
            )?,
            operations: Mutex::new(()),
            island_heartbeat: Mutex::new(None),
            owned_ship_ids: owned_ship_ids.clone(),
            peer_state_paths: Vec::new(),
        })
    }
}

pub(super) fn lock_state(path: &Path) -> io::Result<File> {
    let mut lock_path = super::super::database::path(path).into_os_string();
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
    Ok(lock)
}

fn reset_meowfficer_scene(document: &mut PlayerDocument) {
    if let Some(home) = document
        .meowfficer
        .as_mut()
        .and_then(|meowfficer| meowfficer.home.as_mut())
    {
        home.scene_open = false;
    }
}

fn normalize_document(
    document: &mut PlayerDocument,
    owned_ship_ids: &BTreeSet<u32>,
    snapshot_fleet_groups: Option<&[Vec<u8>]>,
) -> io::Result<()> {
    document.prune_consumed_ship_rows();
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
    document
        .migrate_built_ships()
        .ok_or_else(validation::invalid)?;
    document
        .migrate_ship_profile()
        .ok_or_else(validation::invalid)?;
    document.finish_current_values();
    let effective_owned =
        crate::login::roster::Roster::effective_owned_ids(owned_ship_ids.clone(), document);
    let owns_ship = |id: &u32| owned_ship_ids.contains(id) || effective_owned.contains(id);
    document.ship_locks.retain(|id, _| owns_ship(id));
    document
        .ship_preferences
        .retain(|id, flag| owns_ship(id) && *flag <= 1);
    document.ship_names.retain(|id, _| owns_ship(id));
    if document.fleet_groups.is_none() {
        document.fleet_groups = snapshot_fleet_groups.map(|groups| groups.to_vec());
    }
    Ok(())
}
