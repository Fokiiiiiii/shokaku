#![forbid(unsafe_code)]

use shokaku::{kaga::serve, zuikaku};
use std::error::Error;
use std::io::{ErrorKind, Write, stderr};
use std::net::{SocketAddr, TcpListener};
use std::sync::mpsc;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let address: SocketAddr = args
        .next()
        .and_then(|value| value.into_string().ok())
        .and_then(|value| value.parse().ok())
        .filter(|_| args.next().is_none())
        .ok_or_else(|| std::io::Error::new(ErrorKind::InvalidInput, "usage: shokaku <IP:PORT>"))?;
    let (stop_tx, stop_rx) = mpsc::sync_channel(1);
    ctrlc::set_handler(move || {
        let _ = stop_tx.try_send(());
    })?;
    let listener = TcpListener::bind(address)?;
    writeln!(stderr().lock(), "listening on {}", listener.local_addr()?)?;
    serve(listener, stop_rx, |_, frame| zuikaku::dispatch(&frame))?;
    Ok(())
}
