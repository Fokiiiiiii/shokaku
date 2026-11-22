use crate::protocol::{Frame, read_frame};
use std::io::{self, BufReader, ErrorKind, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const MAX_CONNECTIONS: usize = 64;
const ACCEPT_INTERVAL: Duration = Duration::from_millis(25);

struct Connection {
    socket: TcpStream,
    worker: JoinHandle<()>,
}

pub fn serve<H: FnMut(Frame) -> Option<Vec<u8>> + Send + 'static>(
    listener: TcpListener,
    stop: Receiver<()>,
    handle: impl Fn(SocketAddr) -> H + Send + Sync + 'static,
) -> io::Result<()> {
    serve_many(vec![listener], stop, handle)
}

pub fn serve_many<H>(
    listeners: Vec<TcpListener>,
    stop: Receiver<()>,
    handle: impl Fn(SocketAddr) -> H + Send + Sync + 'static,
) -> io::Result<()>
where
    H: FnMut(Frame) -> Option<Vec<u8>> + Send + 'static,
{
    if listeners.is_empty() {
        return Err(io::Error::new(ErrorKind::InvalidInput, "no listeners"));
    }
    for listener in &listeners {
        listener.set_nonblocking(true)?;
    }
    let handle = Arc::new(handle);
    let mut connections: Vec<Connection> = Vec::new();

    let result = (|| {
        while matches!(stop.try_recv(), Err(TryRecvError::Empty)) {
            connections.retain(|connection| !connection.worker.is_finished());
            let mut accepted = false;
            for listener in &listeners {
                match listener.accept() {
                    Ok((stream, peer)) if connections.len() < MAX_CONNECTIONS => {
                        stream.set_nonblocking(false)?;
                        let socket = stream.try_clone()?;
                        let handle = Arc::clone(&handle);
                        let worker = thread::Builder::new().spawn(move || {
                            let _ = receive(stream, handle(peer));
                        })?;
                        connections.push(Connection { socket, worker });
                        accepted = true;
                    }
                    Ok(_) => accepted = true,
                    Err(err) if err.kind() == ErrorKind::Interrupted => {}
                    Err(err) if err.kind() == ErrorKind::WouldBlock => {}
                    Err(err) => return Err(err),
                }
            }
            if !accepted
                && !matches!(
                    stop.recv_timeout(ACCEPT_INTERVAL),
                    Err(RecvTimeoutError::Timeout)
                )
            {
                break;
            }
        }
        Ok(())
    })();

    drop(listeners);
    for connection in &connections {
        let _ = connection.socket.shutdown(Shutdown::Both);
    }
    for connection in connections {
        let _ = connection.worker.join();
    }
    result
}

pub fn parse_listen_addresses(value: &str) -> io::Result<Vec<SocketAddr>> {
    let invalid = || io::Error::new(ErrorKind::InvalidInput, "invalid listen addresses");
    let parts: Vec<_> = value.split(',').collect();
    if parts.is_empty() || parts.len() > 8 {
        return Err(invalid());
    }
    let mut addresses: Vec<SocketAddr> = Vec::with_capacity(parts.len());
    for part in parts {
        if part.is_empty() {
            return Err(invalid());
        }
        let address = part.parse::<SocketAddr>().map_err(|_| invalid())?;
        if address.port() != 0 && addresses.contains(&address) {
            return Err(invalid());
        }
        addresses.push(address);
    }
    Ok(addresses)
}

fn receive(stream: TcpStream, mut handle: impl FnMut(Frame) -> Option<Vec<u8>>) -> io::Result<()> {
    let mut stream = BufReader::new(stream);
    while let Some(frame) = read_frame(&mut stream)? {
        if let Some(reply) = handle(frame) {
            stream.get_mut().write_all(&reply)?;
        }
    }
    Ok(())
}
