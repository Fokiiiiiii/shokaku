#![forbid(unsafe_code)]

use shokaku::{
    bootstrap::update_check::Gateway,
    heartbeat,
    login::snapshot::Snapshot,
    login::{Lobby, LocalAccount, Region},
    player::commander_lookup,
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
            let profile = snapshot
                .as_ref()
                .and_then(|snapshot| snapshot.authenticated_profile(account.id()))
                .ok_or_else(|| {
                    io::Error::new(
                        ErrorKind::InvalidInput,
                        "player state requires a login snapshot",
                    )
                })?;
            shokaku::player::state::PlayerState::load(path, region, profile)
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
    serve(listener, stop_rx, move |peer| {
        let lobby = Arc::clone(&lobby);
        let snapshot = Arc::clone(&snapshot);
        let gateway = Arc::clone(&gateway);
        let player_state = Arc::clone(&player_state);
        let mut authenticated = None;
        move |frame| {
            if observe_packets {
                eprintln!("packet in {} {}", frame.packet_id, frame.packet_index);
            }
            let response = (|| {
                if matches!(frame.packet_id, 18_001 | 60_037) {
                    let response = player_state
                        .as_ref()
                        .as_ref()?
                        .respond(&frame, authenticated)?;
                    return shokaku::protocol::encode_frame(
                        response.packet_id,
                        response.packet_index,
                        &response.payload,
                    );
                }
                if frame.packet_id == 10_800 {
                    return gateway
                        .as_ref()
                        .as_ref()?
                        .respond_with_clock(&frame, live_clock);
                }
                if frame.packet_id == 11_001 {
                    return snapshot.as_ref().as_ref()?.respond(authenticated?, &frame);
                }
                if frame.packet_id == 10_026 {
                    let profile = authenticated
                        .as_ref()
                        .and_then(|id| snapshot.as_ref().as_ref()?.authenticated_profile(*id));
                    return commander_lookup::handle(&frame, profile).and_then(|response| {
                        shokaku::protocol::encode_frame(
                            response.packet_id,
                            response.packet_index,
                            &response.payload,
                        )
                    });
                }
                lobby
                    .dispatch(peer, &frame, &mut authenticated)
                    .or_else(|| heartbeat::dispatch(&frame))
            })();
            if observe_packets && let Some(bytes) = response.as_ref() {
                let mut input = bytes.as_slice();
                while let Ok(Some(packet)) = shokaku::protocol::read_frame(&mut input) {
                    eprintln!("packet out {} {}", packet.packet_id, packet.packet_index);
                }
            }
            response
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
