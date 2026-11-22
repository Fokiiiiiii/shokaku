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
    listener.set_nonblocking(true)?;
    let handle = Arc::new(handle);
    let mut connections: Vec<Connection> = Vec::new();

    let result = (|| {
        while matches!(stop.try_recv(), Err(TryRecvError::Empty)) {
            connections.retain(|connection| !connection.worker.is_finished());
            match listener.accept() {
                Ok((stream, peer)) if connections.len() < MAX_CONNECTIONS => {
                    stream.set_nonblocking(false)?;
                    let socket = stream.try_clone()?;
                    let handle = Arc::clone(&handle);
                    let worker = thread::Builder::new().spawn(move || {
                        let _ = receive(stream, handle(peer));
                    })?;
                    connections.push(Connection { socket, worker });
                }
                Ok(_) => {}
                Err(err) if err.kind() == ErrorKind::Interrupted => continue,
                Err(err) if err.kind() == ErrorKind::WouldBlock => {
                    if !matches!(
                        stop.recv_timeout(ACCEPT_INTERVAL),
                        Err(RecvTimeoutError::Timeout)
                    ) {
                        break;
                    }
                }
                Err(err) => return Err(err),
            }
        }
        Ok(())
    })();

    drop(listener);
    for connection in &connections {
        let _ = connection.socket.shutdown(Shutdown::Both);
    }
    for connection in connections {
        let _ = connection.worker.join();
    }
    result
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
