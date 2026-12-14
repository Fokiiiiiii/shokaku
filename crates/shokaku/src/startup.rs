mod account;
mod network;
mod state;

use crate::runtime::{self, frame_log::FrameLog, handlers::Handlers};
use shokaku::{
    bootstrap::{update_check::Gateway, version_check::VersionCheckSettings},
    login::{Lobby, Region},
    network::transport::parse_listen_addresses,
    player::{gamedata::GameData, state::PlayerState},
    ship::grant::GrantPlan,
};
use std::{
    env,
    error::Error,
    ffi::OsString,
    io::{self, ErrorKind, Write, stderr},
    net::{SocketAddr, TcpListener},
    sync::{Arc, mpsc},
};

pub(super) struct Server {
    pub(super) listeners: Vec<TcpListener>,
    pub(super) stop_rx: mpsc::Receiver<()>,
    pub(super) handlers: Handlers,
    pub(super) account_id: Option<u32>,
}

const HELP: &str = "Usage: shokaku <IP:PORT>[,<IP:PORT>...] [JP|EN|CN|KR|TW]

Options:
  -h, --help     Print this help
  -V, --version  Print the version

Environment:
  SHOKAKU_GAMEDATA     GameData directory (ShareCfg tables)
  SHOKAKU_ADVERTISE    Address advertised to clients
  SHOKAKU_GM           Set to 0 to disable the in-game GM console
  SHOKAKU_ADMIN_API    Set to off to disable the admin HTTP API
  SHOKAKU_DATA_UPDATE  Set to 0 to skip the GameData git update
  SHOKAKU_SDK_TRUST    Set to 1 to accept official SDK logins (loopback only)
";

pub(super) fn arguments() -> io::Result<(Vec<SocketAddr>, Region)> {
    let mut args = env::args_os().skip(1);
    match args.next().as_deref().and_then(|arg| arg.to_str()) {
        Some("-h" | "--help") => {
            print!("{HELP}");
            std::process::exit(0);
        }
        Some("-V" | "--version") => {
            println!("shokaku {}", env!("CARGO_PKG_VERSION"));
            std::process::exit(0);
        }
        _ => {}
    }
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
        return Err(usage());
    }
    Ok((addresses, region))
}

pub(super) fn prepare(addresses: &[SocketAddr], region: Region) -> Result<Server, Box<dyn Error>> {
    let grant_path = grant_path()?;
    runtime::data_update::run();
    let gamedata = Arc::new(
        env::var_os("SHOKAKU_GAMEDATA")
            .map(GameData::load)
            .transpose()?,
    );
    let grant = Arc::new(load_grant(grant_path, gamedata.as_ref().as_ref())?);
    let version_check = Arc::new(version_check(region)?);
    let mut accounts = account::Accounts::load(addresses)?;
    let gm = env::var_os("SHOKAKU_GM").is_none_or(|value| value != "0");
    let snapshot = accounts.load_snapshot(region, gamedata.as_ref().as_ref(), gm)?;
    let player_state = Arc::new(state::load(
        &accounts,
        region,
        snapshot.as_ref(),
        grant.as_ref().as_ref(),
        gamedata.as_ref().as_ref(),
    )?);
    let snapshot = match (snapshot, player_state.as_ref()) {
        (Some(_), Some(state)) => match state.prepared_login_source(
            region,
            grant.as_ref().as_ref(),
            gamedata.as_ref().as_ref(),
        )? {
            shokaku::login::tables::Source::Saved(mut current) => {
                current.set_gm(gm);
                Some(current)
            }
            _ => return Err(io::Error::other("missing stored account login").into()),
        },
        (other, _) => other,
    };
    let settings = NetworkSettings::load(region)?;
    let (stop_tx, stop_rx) = mpsc::sync_channel(1);
    ctrlc::set_handler(move || {
        let _ = stop_tx.try_send(());
    })?;
    let network = network::BoundNetwork::bind(addresses)?;
    let account_id = accounts.account_id;
    let lobby = build_lobby(
        region,
        network.advertised,
        &mut accounts,
        &player_state,
        snapshot.is_some(),
    );
    let snapshot = Arc::new(snapshot);
    log_startup(
        region,
        &network,
        &settings,
        &lobby,
        &StartupStatus {
            has_snapshot: snapshot.is_some(),
            account_id,
            state_path: accounts.state_path.as_ref(),
            has_gamedata: gamedata.is_some(),
            has_version_check: version_check.is_some(),
        },
    )?;
    let NetworkSettings {
        gateway,
        live_clock,
        observe_packets,
        frame_log,
    } = settings;
    let network::BoundNetwork {
        listeners, relay, ..
    } = network;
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
    Ok(Server {
        listeners,
        stop_rx,
        handlers,
        account_id,
    })
}

fn grant_path() -> Result<Option<OsString>, Box<dyn Error>> {
    let grant_path = env::var_os("SHOKAKU_GRANT");
    if grant_path.is_some() {
        for name in [
            "SHOKAKU_GAMEDATA",
            "SHOKAKU_PLAYER_STATE",
            "SHOKAKU_LOGIN_SNAPSHOT",
        ] {
            if env::var_os(name).is_none() {
                if name == "SHOKAKU_LOGIN_SNAPSHOT"
                    && let Some(path) = env::var_os("SHOKAKU_PLAYER_STATE")
                    && shokaku::player::database::inspect(std::path::Path::new(&path))?.is_some_and(
                        |fields| {
                            fields.contains_key("ship_layout")
                                || fields.contains_key("account_creation")
                        },
                    )
                {
                    continue;
                }
                return Err(io::Error::new(
                    ErrorKind::InvalidInput,
                    format!("SHOKAKU_GRANT requires {name}"),
                )
                .into());
            }
        }
    }
    Ok(grant_path)
}

fn load_grant(
    grant_path: Option<OsString>,
    gamedata: Option<&GameData>,
) -> Result<Option<GrantPlan>, Box<dyn Error>> {
    let grant = if let Some(path) = grant_path {
        let bytes = std::fs::read(path)?;
        let config: shokaku::ship::grant::GrantConfig = serde_json::from_slice(&bytes)?;
        let plan = shokaku::ship::grant::build(gamedata.unwrap(), &config).map_err(|e| {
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
    Ok(grant)
}

fn version_check(region: Region) -> Result<Option<VersionCheckSettings>, Box<dyn Error>> {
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
    if version_check
        .as_ref()
        .is_some_and(|config| !config.region.eq_ignore_ascii_case(region_code(region)))
    {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "version-check region must match the server region",
        )
        .into());
    }
    Ok(version_check)
}

struct NetworkSettings {
    gateway: Arc<Option<Gateway>>,
    live_clock: bool,
    observe_packets: bool,
    frame_log: Option<Arc<FrameLog>>,
}

impl NetworkSettings {
    fn load(region: Region) -> Result<Self, Box<dyn Error>> {
        let gateway = env::var_os("SHOKAKU_GATEWAY_SNAPSHOT")
            .map(|path| Gateway::load(path, region))
            .transpose()?;
        let gateway = Arc::new(gateway);
        let live_clock = env::var_os("SHOKAKU_GATEWAY_LIVE_CLOCK").is_some_and(|v| v == "1");
        let observe_packets = env::var_os("SHOKAKU_PACKET_TRACE").is_some_and(|v| v == "1");
        let frame_log =
            env::var_os("SHOKAKU_FRAME_LOG").and_then(|path| match FrameLog::open(path) {
                Ok(log) => Some(Arc::new(log)),
                Err(error) => {
                    eprintln!("frame log open failed: {error}");
                    None
                }
            });
        Ok(Self {
            gateway,
            live_clock,
            observe_packets,
            frame_log,
        })
    }
}

fn build_lobby(
    region: Region,
    advertised: SocketAddr,
    accounts: &mut account::Accounts,
    player_state: &Arc<Option<PlayerState>>,
    has_snapshot: bool,
) -> Arc<Lobby> {
    let mut lobby = match accounts.sdk.take() {
        Some(account) => Lobby::with_sdk_advertised_address(region, advertised, account),
        None => Lobby::with_advertised_address(region, advertised, accounts.local.take()),
    };
    if let Some(id) = accounts.registration_id {
        lobby.enable_local_registration(id, Arc::clone(player_state));
    }
    if !has_snapshot && player_state.is_some() {
        let state = Arc::clone(player_state);
        let id = accounts.account_id.unwrap();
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
    Arc::new(lobby)
}

struct StartupStatus<'a> {
    has_snapshot: bool,
    account_id: Option<u32>,
    state_path: Option<&'a OsString>,
    has_gamedata: bool,
    has_version_check: bool,
}

fn log_startup(
    region: Region,
    network: &network::BoundNetwork,
    settings: &NetworkSettings,
    lobby: &Lobby,
    status: &StartupStatus<'_>,
) -> io::Result<()> {
    let network::BoundNetwork {
        bound_addresses,
        advertised,
        relay,
        relay_advertise,
        ..
    } = network;
    for address in bound_addresses {
        writeln!(stderr().lock(), "listening on {address}")?;
    }
    eprintln!(
        "config: region={} listen={:?} advertise={} snapshot={} new_account={} state={} (single process only) GameData={}{} gateway_snapshot={}{} version_check={}{} frame_recording={}{}",
        region_code(region),
        bound_addresses,
        advertised,
        status.has_snapshot,
        !status.has_snapshot && status.account_id.is_some(),
        status
            .state_path
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| "none".into()),
        status.has_gamedata,
        if !status.has_gamedata {
            " (nonzero skin changes rejected)"
        } else {
            ""
        },
        settings.gateway.is_some(),
        if settings.gateway.is_none() {
            " (10800 receives no response)"
        } else {
            ""
        },
        status.has_version_check,
        if !status.has_version_check {
            " (10996 receives no response)"
        } else {
            ""
        },
        settings.frame_log.is_some(),
        sdk_account_channel(lobby)
    );
    eprintln!(
        "config: gateway_relay={} upstream={} advertise={}",
        relay.is_some(),
        relay.as_ref().map_or("none", |r| r.upstream.as_str()),
        relay_advertise
    );
    if !status.has_gamedata {
        eprintln!("GameData is unavailable; IDOL_LINK ship rename exclusion is inactive");
    }
    Ok(())
}

fn region_code(region: Region) -> &'static str {
    match region {
        Region::Jp => "JP",
        Region::En => "EN",
        Region::Cn => "CN",
        Region::Kr => "KR",
        Region::Tw => "TW",
    }
}

fn sdk_account_channel(lobby: &Lobby) -> String {
    lobby
        .sdk_channel()
        .map(|channel| format!(" sdk_login=unverified-token channel={channel}"))
        .unwrap_or_default()
}
