#![forbid(unsafe_code)]

mod handlers;
mod session;

use handlers::Handlers;
use session::Session;
use shokaku::{
    bootstrap::{update_check::Gateway, version_check::VersionCheckSettings},
    login::snapshot::Snapshot,
    login::{Lobby, LocalAccount, Region},
    transport::serve,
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
            "usage: shokaku <IP:PORT> [JP|EN|CN|KR|TW]",
        )
    };
    let address: SocketAddr = args
        .next()
        .and_then(|s| s.into_string().ok())
        .and_then(|s| s.parse().ok())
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
            shokaku::player::state::PlayerState::load_with_fleets(
                path,
                region,
                profile,
                snapshot.owned_ship_ids(),
                snapshot.fleet_groups().as_deref(),
            )
        })
        .transpose()?;
    let player_state = Arc::new(player_state);
    let gateway = env::var_os("SHOKAKU_GATEWAY_SNAPSHOT")
        .map(|path| Gateway::load(path, region))
        .transpose()?;
    let gateway = Arc::new(gateway);
    let live_clock = env::var_os("SHOKAKU_GATEWAY_LIVE_CLOCK").is_some_and(|v| v == "1");
    let observe_packets = env::var_os("SHOKAKU_PACKET_TRACE").is_some_and(|v| v == "1");
    let (stop_tx, stop_rx) = mpsc::sync_channel(1);
    ctrlc::set_handler(move || {
        let _ = stop_tx.try_send(());
    })?;
    let listener = TcpListener::bind(address)?;
    let address = listener.local_addr()?;
    let lobby = Lobby::new(region, address, account).ok_or_else(|| {
        io::Error::new(
            ErrorKind::InvalidInput,
            "local authentication requires a loopback listener",
        )
    })?;
    let lobby = Arc::new(lobby);
    let snapshot = Arc::new(snapshot);
    writeln!(stderr().lock(), "listening on {address}")?;
    let handlers = Handlers {
        lobby,
        snapshot,
        gateway,
        player_state,
        version_check,
        live_clock,
        observe_packets,
    };
    serve(listener, stop_rx, move |peer| {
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
