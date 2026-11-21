#![forbid(unsafe_code)]

use shokaku::{
    hiryu::{Lobby, LocalAccount, Region},
    kaga::serve,
    zuikaku,
};
use std::env;
use std::error::Error;
use std::io::{self, ErrorKind, Write, stderr};
use std::net::{SocketAddr, TcpListener};
use std::sync::mpsc;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let usage = || {
        io::Error::new(
            ErrorKind::InvalidInput,
            "usage: shokaku <IP:PORT> [JP|EN|CN]",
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
    writeln!(stderr().lock(), "listening on {address}")?;
    serve(listener, stop_rx, move |peer, frame| {
        lobby
            .dispatch(peer, &frame)
            .or_else(|| zuikaku::dispatch(&frame))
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
