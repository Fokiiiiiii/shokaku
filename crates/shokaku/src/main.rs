#![forbid(unsafe_code)]

mod runtime;

use runtime::handlers::{Handlers, ItemUseReplay};
use shokaku::{
    bootstrap::{update_check::Gateway, version_check::VersionCheckSettings},
    login::snapshot::Snapshot,
    login::{Lobby, LocalAccount, Region, SdkAccount},
    network::session::Session,
    network::transport::{parse_listen_addresses, serve_many_with_pushes},
};
use std::env;
use std::error::Error;
use std::io::{self, ErrorKind, Write, stderr};
use std::net::{SocketAddr, TcpListener};
use std::num::NonZeroU32;
use std::sync::{Arc, mpsc};

struct MeowfficerDisconnectGuard {
    handlers: Handlers,
    account_id: u32,
    opened: bool,
}

impl MeowfficerDisconnectGuard {
    fn record(&mut self, account_id: u32, scene_open: Option<bool>) {
        self.account_id = account_id;
        if let Some(scene_open) = scene_open {
            self.opened = scene_open;
        }
    }
}

impl Drop for MeowfficerDisconnectGuard {
    fn drop(&mut self) {
        if self.account_id == 0 || !self.opened {
            return;
        }
        if let Some(state) = self.handlers.player_state.as_ref().as_ref() {
            let now = shokaku::network::router::Clock::unix_seconds(
                &shokaku::network::router::SystemClock,
            );
            shokaku::meowfficer::home::disconnect_scene(
                state,
                self.account_id,
                self.handlers.gamedata.as_ref().as_ref(),
                now,
            );
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let usage = || {
        io::Error::new(
            ErrorKind::InvalidInput,
            "usage: shokaku <IP:PORT>[,<IP:PORT>...] [JP|EN|CN|KR|TW]",
        )
    };
    let addresses = args
        .next()
        .and_then(|s| s.into_string().ok())
        .and_then(|s| parse_listen_addresses(&s).ok())
        .ok_or_else(usage)?;
    let region = match args.next() {
        None => Region::Jp,
        Some(value) => Region::parse(value.to_str().ok_or_else(usage)?).ok_or_else(usage)?,
    };
    if args.next().is_some() {
        return Err(usage().into());
    }
    let grant_path = env::var_os("SHOKAKU_GRANT");
    if grant_path.is_some() {
        for name in [
            "SHOKAKU_GAMEDATA",
            "SHOKAKU_PLAYER_STATE",
            "SHOKAKU_LOGIN_SNAPSHOT",
        ] {
            if env::var_os(name).is_none() {
                return Err(io::Error::new(
                    ErrorKind::InvalidInput,
                    format!("SHOKAKU_GRANT requires {name}"),
                )
                .into());
            }
        }
    }
    runtime::data_update::run();
    let gamedata = Arc::new(
        env::var_os("SHOKAKU_GAMEDATA")
            .map(shokaku::player::gamedata::GameData::load)
            .transpose()?,
    );
    let grant = if let Some(path) = grant_path {
        let bytes = std::fs::read(path)?;
        let config: shokaku::ship::grant::GrantConfig = serde_json::from_slice(&bytes)?;
        let plan = shokaku::ship::grant::build(gamedata.as_ref().as_ref().unwrap(), &config)
            .map_err(|e| {
                io::Error::new(
                    ErrorKind::InvalidInput,
                    format!("grant build failed: {e:?}"),
                )
            })?;
        let frames = plan.ship_frames().map_err(|e| {
            io::Error::new(
                ErrorKind::InvalidInput,
                format!("grant frames failed: {e:?}"),
            )
        })?;
        if frames.skins.len() != 1 {
            return Err(io::Error::new(ErrorKind::InvalidInput, "スキン一覧が大きすぎる").into());
        }
        let mut reasons = std::collections::BTreeMap::new();
        for excluded in &plan.excluded {
            *reasons.entry(&excluded.reason).or_insert(0usize) += 1;
        }
        eprintln!(
            "config: grant ships={} skins={} dock={} meta_unsupported={} excluded={reasons:?}",
            plan.ships.len(),
            plan.skins.len(),
            plan.dock_capacity,
            plan.meta_count
        );
        Some(plan)
    } else {
        None
    };
    let grant = Arc::new(grant);
    let version_check = env::var_os("SHOKAKU_VERSION_CHECK")
        .map(|value| {
            let json = value.into_string().map_err(|_| {
                io::Error::new(
                    ErrorKind::InvalidInput,
                    "version-check configuration must be UTF-8",
                )
            })?;
            serde_json::from_str::<VersionCheckSettings>(&json)
                .map_err(|error| io::Error::new(ErrorKind::InvalidInput, error))
        })
        .transpose()?;
    if version_check
        .as_ref()
        .is_some_and(|config| !config.is_valid())
    {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "invalid version-check gateway address or store URLs",
        )
        .into());
    }
    if version_check.as_ref().is_some_and(|config| {
        !config.region.eq_ignore_ascii_case(match region {
            Region::Jp => "JP",
            Region::En => "EN",
            Region::Cn => "CN",
            Region::Kr => "KR",
            Region::Tw => "TW",
        })
    }) {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "version-check region must match the server region",
        )
        .into());
    }
    let version_check = Arc::new(version_check);
    let account = local_account()?;
    let sdk_account = sdk_account()?;
    let registration_id = match env::var("SHOKAKU_LOCAL_REGISTER_ID") {
        Ok(value) => Some(value.parse::<NonZeroU32>().map_err(|_| {
            io::Error::new(ErrorKind::InvalidInput, "invalid SHOKAKU_LOCAL_REGISTER_ID")
        })?),
        Err(env::VarError::NotPresent) => None,
        Err(error) => return Err(error.into()),
    };
    let state_path = env::var_os("SHOKAKU_PLAYER_STATE");
    if registration_id.is_some()
        && (account.is_some()
            || sdk_account.is_some()
            || env::var_os("SHOKAKU_LOGIN_SNAPSHOT").is_some()
            || state_path.is_none()
            || addresses.iter().any(|address| !address.ip().is_loopback()))
    {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "local registration requires a loopback listener and player state without other accounts or a snapshot",
        )
        .into());
    }
    if account.is_some() && sdk_account.is_some() {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "local and SDK accounts cannot be configured together",
        )
        .into());
    }
    let account_id = account
        .as_ref()
        .map(LocalAccount::id)
        .or_else(|| sdk_account.as_ref().map(SdkAccount::id))
        .or(registration_id.map(NonZeroU32::get));
    if account.is_some() && addresses.iter().any(|address| !address.ip().is_loopback()) {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "local authentication requires a loopback listener",
        )
        .into());
    }
    let gm = env::var_os("SHOKAKU_GM").is_none_or(|value| value != "0");
    let mut snapshot = env::var_os("SHOKAKU_LOGIN_SNAPSHOT")
        .map(|path| {
            let account_id = account_id.ok_or_else(|| {
                io::Error::new(ErrorKind::InvalidInput, "snapshot requires a local account")
            })?;
            Snapshot::load(path, region, account_id)
        })
        .transpose()?;
    if let Some(snapshot) = &mut snapshot {
        snapshot.set_gm(gm);
    }
    if account.is_some() && snapshot.is_none() {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "configured account requires SHOKAKU_LOGIN_SNAPSHOT for login synchronization",
        )
        .into());
    }
    if snapshot.is_none()
        && (sdk_account.is_some() || registration_id.is_some())
        && !shokaku::login::new_account::creation_sync_ready(
            region,
            account_id.unwrap(),
            gamedata.as_ref().as_ref(),
        )
    {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "new account login synchronization cannot be projected",
        )
        .into());
    }
    if sdk_account.is_some() && snapshot.is_none() && state_path.is_none() {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "new SDK account requires SHOKAKU_PLAYER_STATE",
        )
        .into());
    }
    if snapshot.is_some() && state_path.is_none() {
        if env::var_os("SHOKAKU_ALLOW_STATELESS").is_none_or(|v| v != "1") {
            return Err(io::Error::new(ErrorKind::InvalidInput, "login snapshot requires SHOKAKU_PLAYER_STATE (or SHOKAKU_ALLOW_STATELESS=1 for development)").into());
        }
        eprintln!("warning: state-dependent features are disabled");
    }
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
            if let Some(snapshot) = snapshot.as_ref() {
                let profile = snapshot.authenticated_profile(account_id).ok_or_else(|| {
                    io::Error::new(
                        ErrorKind::InvalidInput,
                        "player state requires a login snapshot",
                    )
                })?;
                let doc = shokaku::player::document::PlayerDocument::default();
                let roster =
                    shokaku::login::roster::Roster::new(snapshot, grant.as_ref().as_ref(), &doc);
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
                        region: match region {
                            Region::Jp => "JP",
                            Region::En => "EN",
                            Region::Cn => "CN",
                            Region::Kr => "KR",
                            Region::Tw => "TW",
                        }
                        .into(),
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
    if let Some(snapshot) = snapshot.as_ref() {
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
                grant.as_ref().as_ref(),
                &shokaku::player::rename::RenameRules::from_gamedata(gamedata.as_ref().as_ref()),
                gamedata.as_ref().as_ref(),
            )
            .is_some()
        };
        let valid = match player_state.as_ref() {
            Some(state) => state.read(Some(id), can_project).unwrap_or(false),
            None => can_project(&shokaku::player::document::PlayerDocument::default()),
        };
        if !valid {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "login snapshot and player state cannot be projected",
            )
            .into());
        }
    }
    if snapshot.is_none()
        && let Some(state) = player_state.as_ref()
    {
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
                let snapshot = match gamedata.as_ref().as_ref() {
                    Some(data) => {
                        shokaku::login::new_account::generate_created(account, data, region)
                    }
                    None => {
                        shokaku::login::new_account::generate_created_without_data(account, region)
                    }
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
                        grant.as_ref().as_ref(),
                        &shokaku::player::rename::RenameRules::from_gamedata(
                            gamedata.as_ref().as_ref(),
                        ),
                        gamedata.as_ref().as_ref(),
                    )
                    .is_some()
                })
            })
            .unwrap_or(false);
        if !valid {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "created account cannot be projected",
            )
            .into());
        }
    }
    let player_state = Arc::new(player_state);
    let gateway = env::var_os("SHOKAKU_GATEWAY_SNAPSHOT")
        .map(|path| Gateway::load(path, region))
        .transpose()?;
    let gateway = Arc::new(gateway);
    let live_clock = env::var_os("SHOKAKU_GATEWAY_LIVE_CLOCK").is_some_and(|v| v == "1");
    let observe_packets = env::var_os("SHOKAKU_PACKET_TRACE").is_some_and(|v| v == "1");
    let frame_log =
        env::var_os("SHOKAKU_FRAME_LOG").and_then(|path| match runtime::frame_log::FrameLog::open(
            path,
        ) {
            Ok(log) => Some(Arc::new(log)),
            Err(error) => {
                eprintln!("frame log open failed: {error}");
                None
            }
        });
    let (stop_tx, stop_rx) = mpsc::sync_channel(1);
    ctrlc::set_handler(move || {
        let _ = stop_tx.try_send(());
    })?;
    let listeners: Vec<_> = addresses
        .iter()
        .map(TcpListener::bind)
        .collect::<io::Result<_>>()?;
    let bound_addresses: Vec<SocketAddr> = listeners
        .iter()
        .map(TcpListener::local_addr)
        .collect::<io::Result<_>>()?;
    let advertised = match env::var("SHOKAKU_ADVERTISE") {
        Ok(value) => value
            .parse::<SocketAddr>()
            .map_err(|_| io::Error::new(ErrorKind::InvalidInput, "invalid SHOKAKU_ADVERTISE"))?,
        Err(env::VarError::NotPresent) => bound_addresses[0],
        Err(_) => {
            return Err(
                io::Error::new(ErrorKind::InvalidInput, "invalid SHOKAKU_ADVERTISE").into(),
            );
        }
    };
    if advertised.ip().is_unspecified() || advertised.port() == 0 {
        return Err(
            io::Error::new(ErrorKind::InvalidInput, "an advertised address is required").into(),
        );
    }
    let relay_advertise = match env::var("SHOKAKU_GATEWAY_RELAY_ADVERTISE") {
        Ok(value) => value.parse::<SocketAddr>().map_err(|_| {
            io::Error::new(
                ErrorKind::InvalidInput,
                "invalid SHOKAKU_GATEWAY_RELAY_ADVERTISE",
            )
        })?,
        Err(env::VarError::NotPresent) => {
            if bound_addresses[0].ip().is_unspecified() {
                advertised
            } else {
                bound_addresses[0]
            }
        }
        Err(_) => {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "invalid SHOKAKU_GATEWAY_RELAY_ADVERTISE",
            )
            .into());
        }
    };
    if relay_advertise.ip().is_unspecified() || relay_advertise.port() == 0 {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "invalid SHOKAKU_GATEWAY_RELAY_ADVERTISE",
        )
        .into());
    }
    let relay = match env::var("SHOKAKU_GATEWAY_RELAY") {
        Ok(upstream) => {
            let (host, port) = upstream.rsplit_once(':').ok_or_else(|| {
                io::Error::new(ErrorKind::InvalidInput, "invalid SHOKAKU_GATEWAY_RELAY")
            })?;
            if host.is_empty()
                || host.contains(char::is_whitespace)
                || port.parse::<u16>().ok().filter(|p| *p != 0).is_none()
                || (host.contains(':') && !(host.starts_with('[') && host.ends_with(']')))
            {
                return Err(io::Error::new(
                    ErrorKind::InvalidInput,
                    "invalid SHOKAKU_GATEWAY_RELAY",
                )
                .into());
            }
            Some(shokaku::bootstrap::relay::Relay::new(
                upstream,
                relay_advertise,
            ))
        }
        Err(env::VarError::NotPresent) => None,
        Err(_) => {
            return Err(
                io::Error::new(ErrorKind::InvalidInput, "invalid SHOKAKU_GATEWAY_RELAY").into(),
            );
        }
    };
    let mut lobby = match sdk_account {
        Some(account) => Lobby::with_sdk_advertised_address(region, advertised, account),
        None => Lobby::with_advertised_address(region, advertised, account),
    };
    if let Some(id) = registration_id {
        lobby.enable_local_registration(id, Arc::clone(&player_state));
    }
    if snapshot.is_none() && player_state.is_some() {
        let state = Arc::clone(&player_state);
        let id = account_id.unwrap();
        lobby.set_creation_reader(move || {
            state
                .as_ref()
                .as_ref()
                .and_then(|s| {
                    s.read(Some(id), |doc| {
                        doc.account_creation.as_ref().map_or(0, |c| c.id)
                    })
                })
                .unwrap_or(0)
        });
    }
    let lobby = Arc::new(lobby);
    let snapshot = Arc::new(snapshot);
    for address in &bound_addresses {
        writeln!(stderr().lock(), "listening on {address}")?;
    }
    eprintln!(
        "config: region={} listen={:?} advertise={} snapshot={} new_account={} state={} (single process only) GameData={}{} gateway_snapshot={}{} version_check={}{} frame_recording={}{}",
        match region {
            Region::Jp => "JP",
            Region::En => "EN",
            Region::Cn => "CN",
            Region::Kr => "KR",
            Region::Tw => "TW",
        },
        bound_addresses,
        advertised,
        snapshot.is_some(),
        snapshot.is_none() && account_id.is_some(),
        state_path
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| "none".into()),
        gamedata.is_some(),
        if gamedata.is_none() {
            " (nonzero skin changes rejected)"
        } else {
            ""
        },
        gateway.is_some(),
        if gateway.is_none() {
            " (10800 receives no response)"
        } else {
            ""
        },
        version_check.is_some(),
        if version_check.is_none() {
            " (10996 receives no response)"
        } else {
            ""
        },
        frame_log.is_some(),
        sdk_account_channel(&lobby)
    );
    eprintln!(
        "config: gateway_relay={} upstream={} advertise={}",
        relay.is_some(),
        relay.as_ref().map_or("none", |r| r.upstream.as_str()),
        relay_advertise
    );
    if gamedata.is_none() {
        eprintln!("GameData is unavailable; IDOL_LINK ship rename exclusion is inactive");
    }
    let router = shokaku::network::routes::router_with_gm(gm);
    let router = if gamedata.is_some() {
        shokaku::operations::exercise_npc::router(router)
    } else {
        router
    };
    let handlers = Handlers {
        region,
        relay,
        grant,
        router: Arc::new(router),
        gm,
        gamedata,
        lobby,
        snapshot,
        created_snapshot: Arc::new(Default::default()),
        level_snapshot: Arc::default(),
        gateway,
        player_state,
        version_check,
        live_clock,
        observe_packets,
        frame_log,
    };
    let clients = Arc::new(runtime::admin_http::Clients::default());
    let admin =
        runtime::admin_http::Server::start(handlers.clone(), account_id, Arc::clone(&clients))?;
    let admin_enabled = admin.is_some();
    let order = admin_enabled.then(|| Arc::clone(&clients.order));
    serve_many_with_pushes(listeners, stop_rx, order, move |peer, writer| {
        let handlers = handlers.clone();
        let mut disconnect = MeowfficerDisconnectGuard {
            handlers: handlers.clone(),
            account_id: 0,
            opened: false,
        };
        let client = admin_enabled.then(|| clients.register(peer, Arc::clone(&writer)));
        let auction_generation = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut session = Session::new(peer);
        let mut item_use = ItemUseReplay::default();
        move |frame| {
            let packet = frame.packet_id;
            let scene_open = (packet == 25036)
                .then(|| {
                    <shokaku::proto::Cs25036 as prost::Message>::decode(frame.payload.as_slice())
                        .ok()
                })
                .flatten()
                .filter(|request| request.is_open <= 1)
                .map(|request| request.is_open == 0);
            let mut reply = handlers.dispatch(&mut session, frame, &mut item_use);
            disconnect.record(
                session.authenticated.unwrap_or(0),
                session.authenticated.and(scene_open),
            );
            if matches!(packet, 23405 | 23409 | 23418)
                && let Some(bytes) = &mut reply
            {
                runtime::handlers::schedule_auction_push(bytes, &writer, &auction_generation);
            }
            if let Some(client) = &client {
                client.set_account(session.authenticated);
            }
            reply
        }
    })?;
    Ok(())
}

fn local_account() -> io::Result<Option<LocalAccount>> {
    let fields = [
        "SHOKAKU_LOCAL_ACCOUNT",
        "SHOKAKU_LOCAL_PASSWORD_HASH",
        "SHOKAKU_LOCAL_ACCOUNT_ID",
    ];
    if fields.iter().all(|name| env::var_os(name).is_none()) {
        return Ok(None);
    }
    let invalid = || io::Error::new(ErrorKind::InvalidInput, "invalid local account settings");
    let [name, hash, id] = fields.map(env::var);
    let id = id
        .ok()
        .and_then(|value| value.parse().ok())
        .ok_or_else(invalid)?;
    LocalAccount::new(
        name.map_err(|_| invalid())?,
        hash.map_err(|_| invalid())?,
        id,
    )
    .map(Some)
    .ok_or_else(invalid)
}

fn sdk_account() -> io::Result<Option<SdkAccount>> {
    let value = match env::var("SHOKAKU_SDK_ACCOUNT") {
        Ok(value) => value,
        Err(env::VarError::NotPresent) => return Ok(None),
        Err(_) => {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "SHOKAKU_SDK_ACCOUNT must be UTF-8",
            ));
        }
    };
    let invalid = || io::Error::new(ErrorKind::InvalidInput, "invalid SHOKAKU_SDK_ACCOUNT");
    let mut parts = value.split(':');
    let channel = parts.next().ok_or_else(invalid)?;
    let uid = parts.next().ok_or_else(invalid)?;
    let id = parts
        .next()
        .filter(|_| parts.next().is_none())
        .filter(|value| !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|value| value.parse::<u32>().ok())
        .and_then(std::num::NonZeroU32::new)
        .ok_or_else(invalid)?;
    SdkAccount::new(channel.to_owned(), uid.to_owned(), id)
        .map(Some)
        .ok_or_else(invalid)
}

fn sdk_account_channel(lobby: &Lobby) -> String {
    lobby
        .sdk_channel()
        .map(|channel| format!(" sdk_login=unverified-token channel={channel}"))
        .unwrap_or_default()
}
