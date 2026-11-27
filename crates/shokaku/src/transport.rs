use crate::protocol::{Frame, read_frame};
use std::io::{self, ErrorKind, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const FRAME_TIMEOUT: Duration = Duration::from_secs(30);
const IDLE_TIMEOUT: Duration = Duration::from_secs(180);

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
    serve_many_with_pushes(listeners, stop, move |peer, _| handle(peer))
}

pub fn serve_many_with_pushes<H>(
    listeners: Vec<TcpListener>,
    stop: Receiver<()>,
    handle: impl Fn(SocketAddr, Arc<Mutex<TcpStream>>) -> H + Send + Sync + 'static,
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
                        let writer = Arc::new(Mutex::new(stream.try_clone()?));
                        let handle = Arc::clone(&handle);
                        let worker = thread::Builder::new().spawn(move || {
                            let _ = receive(stream, &writer, handle(peer, Arc::clone(&writer)));
                        })?;
                        connections.push(Connection { socket, worker });
                        accepted = true;
                    }
                    Ok((_, peer)) => {
                        eprintln!("connection rejected at limit: {peer}");
                        accepted = true;
                    }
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

struct DeadlineReader<'a> {
    stream: &'a mut TcpStream,
    deadline: Option<Instant>,
    idle: Duration,
    frame: Duration,
}

impl Read for DeadlineReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let timeout = match self.deadline {
            Some(deadline) => deadline
                .checked_duration_since(Instant::now())
                .filter(|d| !d.is_zero())
                .ok_or_else(|| io::Error::new(ErrorKind::TimedOut, "frame deadline exceeded"))?,
            None => self.idle,
        };
        self.stream.set_read_timeout(Some(timeout))?;
        let n = self.stream.read(buf)?;
        if n > 0 && self.deadline.is_none() {
            self.deadline = Some(Instant::now() + self.frame);
        }
        Ok(n)
    }
}

fn receive(
    mut stream: TcpStream,
    writer: &Mutex<TcpStream>,
    mut handle: impl FnMut(Frame) -> Option<Vec<u8>>,
) -> io::Result<()> {
    loop {
        let mut reader = DeadlineReader {
            stream: &mut stream,
            deadline: None,
            idle: IDLE_TIMEOUT,
            frame: FRAME_TIMEOUT,
        };
        let Some(frame) = read_frame(&mut reader)? else {
            break;
        };
        let mut writer = writer
            .lock()
            .map_err(|_| io::Error::other("game writer poisoned"))?;
        if let Some(reply) = handle(frame) {
            writer.write_all(&reply)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod deadline_tests {
    use super::*;
    #[test]
    fn stalled_frame_times_out_without_affecting_other_connections() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (mut server, _) = listener.accept().unwrap();
        client.write_all(&[0, 10, 0]).unwrap();
        let worker = thread::spawn(move || {
            let mut reader = DeadlineReader {
                stream: &mut server,
                deadline: None,
                idle: Duration::from_secs(1),
                frame: Duration::from_millis(80),
            };
            assert!(read_frame(&mut reader).is_err());
        });
        let mut other = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (mut server2, _) = listener.accept().unwrap();
        other
            .write_all(&crate::protocol::encode_frame(10100, 1, &[]).unwrap())
            .unwrap();
        assert_eq!(read_frame(&mut server2).unwrap().unwrap().packet_id, 10100);
        worker.join().unwrap();
    }
    #[test]
    fn connections_over_limit_are_rejected() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (stop_tx, stop_rx) = std::sync::mpsc::channel();
        let worker = thread::spawn(move || serve(listener, stop_rx, |_| |_| None).unwrap());
        let mut clients = Vec::new();
        for _ in 0..MAX_CONNECTIONS {
            let mut client = TcpStream::connect(address).unwrap();
            client
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            client
                .write_all(&crate::protocol::encode_frame(10100, 1, &[]).unwrap())
                .unwrap();
            clients.push(client);
        }
        thread::sleep(Duration::from_millis(100));
        let mut extra = TcpStream::connect(address).unwrap();
        extra
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut byte = [0];
        match extra.read(&mut byte) {
            Ok(0) => {}
            Err(error) if error.kind() == ErrorKind::ConnectionReset => {}
            result => panic!("expected rejected connection, got {result:?}"),
        }
        stop_tx.send(()).unwrap();
        worker.join().unwrap();
        drop(clients);
    }
}
