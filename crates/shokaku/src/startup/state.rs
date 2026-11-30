use super::{account::Accounts, region_code};
use shokaku::{
    login::{Region, snapshot::Snapshot},
    player::{gamedata::GameData, state::PlayerState},
    ship::grant::GrantPlan,
};
use std::{
    env,
    error::Error,
    io::{self, ErrorKind},
};

pub(super) fn load(
    accounts: &Accounts,
    region: Region,
    snapshot: Option<&Snapshot>,
    grant: Option<&GrantPlan>,
    gamedata: Option<&GameData>,
) -> Result<Option<PlayerState>, Box<dyn Error>> {
    let Accounts {
        state_path,
        account_id,
        ..
    } = accounts;
    let peer_state_paths = env::var_os("SHOKAKU_PEER_PLAYER_STATES")
        .map(|paths| env::split_paths(&paths).collect::<Vec<_>>())
        .unwrap_or_default();
    let mut player_state = state_path
        .as_deref()
        .map(|path| {
            let account_id = account_id.ok_or_else(|| {
                io::Error::new(
                    ErrorKind::InvalidInput,
                    "player state requires a configured account",
                )
            })?;
            if let Some(snapshot) = snapshot {
                let profile = snapshot.authenticated_profile(account_id).ok_or_else(|| {
                    io::Error::new(
                        ErrorKind::InvalidInput,
                        "player state requires a login snapshot",
                    )
                })?;
                let doc = shokaku::player::document::PlayerDocument::default();
                let roster = shokaku::login::roster::Roster::new(snapshot, grant, &doc);
                shokaku::player::state::PlayerState::load_with_fleets(
                    path,
                    region,
                    profile,
                    roster.owned_ids(),
                    snapshot.fleet_groups().as_deref(),
                )
            } else {
                let path = std::path::Path::new(path);
                if !path.exists() {
                    let doc = shokaku::player::document::PlayerDocument {
                        region: region_code(region).into(),
                        account_id,
                        commander_id: account_id,
                        ..Default::default()
                    };
                    shokaku::player::store::initialize(path, &doc)?;
                }
                let profile = shokaku::player::commander_lookup::AuthenticatedProfile {
                    account_id,
                    commander_id: account_id,
                    level: 1,
                };
                shokaku::player::state::PlayerState::load(
                    path,
                    region,
                    profile,
                    &std::collections::BTreeSet::from([1, 2, 3]),
                )
            }
        })
        .transpose()?;
    if let Some(state) = player_state.as_mut() {
        state.set_peer_state_paths(peer_state_paths);
    }
    if let Some(snapshot) = snapshot {
        validate_snapshot(
            snapshot,
            *account_id,
            player_state.as_ref(),
            grant,
            gamedata,
        )?;
    } else if let Some(state) = player_state.as_ref() {
        validate_created_account(state, *account_id, region, grant, gamedata)?;
    }
    Ok(player_state)
}

fn validate_snapshot(
    snapshot: &Snapshot,
    account_id: Option<u32>,
    player_state: Option<&PlayerState>,
    grant: Option<&GrantPlan>,
    gamedata: Option<&GameData>,
) -> io::Result<()> {
    let id = account_id.unwrap();
    let request = shokaku::protocol::Frame {
        marker: 0,
        packet_id: 11001,
        packet_index: 0,
        payload: vec![8, 0],
    };
    let can_project = |doc: &shokaku::player::document::PlayerDocument| {
        shokaku::login::projection::project_with_data(
            snapshot,
            id,
            &request,
            doc,
            1_700_000_000,
            grant,
            &shokaku::player::rename::RenameRules::from_gamedata(gamedata),
            gamedata,
        )
        .is_some()
    };
    let valid = match player_state {
        Some(state) => state.read(Some(id), can_project).unwrap_or(false),
        None => can_project(&shokaku::player::document::PlayerDocument::default()),
    };
    if !valid {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "login snapshot and player state cannot be projected",
        ));
    }
    Ok(())
}

fn validate_created_account(
    state: &PlayerState,
    account_id: Option<u32>,
    region: Region,
    grant: Option<&GrantPlan>,
    gamedata: Option<&GameData>,
) -> io::Result<()> {
    let id = account_id.unwrap();
    let valid = state
        .read(Some(id), |doc| {
            let Some(creation) = doc.account_creation.as_ref() else {
                return true;
            };
            let account = shokaku::login::new_account::NewAccount {
                name: creation.name.clone(),
                ship_id: creation.ship_id,
                account_id: creation.id,
                now: creation.created_at,
            };
            let snapshot = match gamedata {
                Some(data) => shokaku::login::new_account::generate_created(account, data, region),
                None => shokaku::login::new_account::generate_created_without_data(account, region),
            };
            let request = shokaku::protocol::Frame {
                marker: 0,
                packet_id: 11001,
                packet_index: 0,
                payload: vec![8, 0],
            };
            snapshot.as_ref().is_some_and(|snapshot| {
                shokaku::login::projection::project_with_data(
                    snapshot,
                    id,
                    &request,
                    doc,
                    1_700_000_000,
                    grant,
                    &shokaku::player::rename::RenameRules::from_gamedata(gamedata),
                    gamedata,
                )
                .is_some()
            })
        })
        .unwrap_or(false);
    if !valid {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "created account cannot be projected",
        ));
    }
    Ok(())
}
