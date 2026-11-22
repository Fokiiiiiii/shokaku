#![forbid(unsafe_code)]

mod frame_log;
mod handlers;

use handlers::Handlers;
use shokaku::{
    bootstrap::{update_check::Gateway, version_check::VersionCheckSettings},
    login::snapshot::Snapshot,
    login::{Lobby, LocalAccount, Region},
    session::Session,
    transport::{parse_listen_addresses, serve_many},
};
use std::env;
use std::error::Error;
use std::io::{self, ErrorKind, Write, stderr};
use std::net::{SocketAddr, TcpListener};
use std::sync::{Arc, mpsc};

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
    if account.is_some() && addresses.iter().any(|address| !address.ip().is_loopback()) {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "local authentication requires a loopback listener",
        )
        .into());
    }
    let snapshot = env::var_os("SHOKAKU_LOGIN_SNAPSHOT")
        .map(|path| {
            let account = account.as_ref().ok_or_else(|| {
                io::Error::new(ErrorKind::InvalidInput, "snapshot requires a local account")
            })?;
            Snapshot::load(path, region, account.id())
        })
        .transpose()?;
    let player_state = env::var_os("SHOKAKU_PLAYER_STATE")
        .map(|path| {
            let account = account.as_ref().ok_or_else(|| {
                io::Error::new(
                    ErrorKind::InvalidInput,
                    "player state requires a local account",
                )
            })?;
            let snapshot = snapshot.as_ref().ok_or_else(|| {
                io::Error::new(
                    ErrorKind::InvalidInput,
                    "player state requires a login snapshot",
                )
            })?;
            let profile = snapshot
                .authenticated_profile(account.id())
                .ok_or_else(|| {
                    io::Error::new(
                        ErrorKind::InvalidInput,
                        "player state requires a login snapshot",
                    )
                })?;
            shokaku::player::state::PlayerState::load_with_fleets_and_ship_rename_info(
                path,
                region,
                profile,
                snapshot.owned_ship_ids(),
                snapshot.fleet_groups().as_deref(),
                snapshot.ship_rename_info(),
            )
        })
        .transpose()?;
    let player_state = Arc::new(player_state);
    let gamedata = Arc::new(
        env::var_os("SHOKAKU_GAMEDATA")
            .map(shokaku::gamedata::GameData::load)
            .transpose()?,
    );
    let gateway = env::var_os("SHOKAKU_GATEWAY_SNAPSHOT")
        .map(|path| Gateway::load(path, region))
        .transpose()?;
    let gateway = Arc::new(gateway);
    let live_clock = env::var_os("SHOKAKU_GATEWAY_LIVE_CLOCK").is_some_and(|v| v == "1");
    let observe_packets = env::var_os("SHOKAKU_PACKET_TRACE").is_some_and(|v| v == "1");
    let frame_log =
        env::var_os("SHOKAKU_FRAME_LOG").and_then(|path| match frame_log::FrameLog::open(path) {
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
    let lobby = Lobby::new(region, bound_addresses[0], account).ok_or_else(|| {
        io::Error::new(
            ErrorKind::InvalidInput,
            "local authentication requires a loopback listener",
        )
    })?;
    let lobby = Arc::new(lobby);
    let snapshot = Arc::new(snapshot);
    for address in &bound_addresses {
        writeln!(stderr().lock(), "listening on {address}")?;
    }
    let handlers = Handlers {
        router: Arc::new(shokaku::routes::router()),
        gamedata,
        lobby,
        snapshot,
        gateway,
        player_state,
        version_check,
        live_clock,
        observe_packets,
        frame_log,
    };
    serve_many(listeners, stop_rx, move |peer| {
        let handlers = handlers.clone();
        let mut session = Session::new(peer);
        move |frame| handlers.dispatch(&mut session, frame)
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
