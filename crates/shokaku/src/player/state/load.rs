use super::{MAX_STATE_BYTES, PlayerDocument, PlayerState, Store};
use crate::{login::Region, player::commander_lookup::AuthenticatedProfile};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, Permissions},
    io::{self, Read},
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
        let path = path.as_ref();
        let lock = lock_state(path)?;
        let (mut document, state_permissions) = read_document(path)?;
        reset_meowfficer_scene(&mut document);
        validation::validate_document(&document, region, &profile)?;
        normalize_document(&mut document, owned_ship_ids, snapshot_fleet_groups);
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
}

fn lock_state(path: &Path) -> io::Result<File> {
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
    Ok(lock)
}

fn read_document(path: &Path) -> io::Result<(PlayerDocument, Permissions)> {
    let state_permissions = fs::metadata(path)?.permissions();
    let mut data = Vec::new();
    File::open(path)?
        .take((MAX_STATE_BYTES + 1) as u64)
        .read_to_end(&mut data)?;
    if data.len() > MAX_STATE_BYTES {
        return Err(validation::invalid());
    }
    let document: PlayerDocument =
        serde_json::from_slice(&data).map_err(|_| validation::invalid())?;
    Ok((document, state_permissions))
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
) {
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
}
