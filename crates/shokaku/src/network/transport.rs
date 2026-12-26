use crate::protocol::{Frame, read_frame};
use std::io::{self, ErrorKind, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const FRAME_TIMEOUT: Duration = Duration::from_secs(30);
const IDLE_TIMEOUT: Duration = Duration::from_secs(180);
const WRITE_TIMEOUT: Duration = Duration::from_secs(3);
const KICK_TIMEOUT: Duration = Duration::from_millis(50);

const MAX_CONNECTIONS: usize = 64;
const ACCEPT_INTERVAL: Duration = Duration::from_millis(25);

struct Connection {
    socket: TcpStream,
    worker: JoinHandle<()>,
}

pub struct GameWriter {
    stream: TcpStream,
    lock: Mutex<()>,
    kicked: AtomicBool,
}

impl GameWriter {
    fn new(stream: TcpStream) -> Self {
        Self {
            stream,
            lock: Mutex::new(()),
            kicked: AtomicBool::new(false),
        }
    }

    pub fn send(&self, bytes: &[u8]) -> io::Result<()> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        if self.kicked.load(Ordering::Relaxed) {
            return Err(ErrorKind::NotConnected.into());
        }
        let result = self.write(bytes, WRITE_TIMEOUT);
        if result.is_err() {
            let _ = self.stream.shutdown(Shutdown::Both);
        }
        result
    }

    pub fn kick(&self, bytes: &[u8]) -> bool {
        self.kicked.store(true, Ordering::Relaxed);
        let delivered = self
            .lock
            .try_lock()
            .is_ok_and(|_guard| self.write(bytes, KICK_TIMEOUT).is_ok());
        let _ = self.stream.shutdown(Shutdown::Both);
        delivered
    }

    fn write(&self, bytes: &[u8], timeout: Duration) -> io::Result<()> {
        let mut stream = &self.stream;
        write_until(bytes, Instant::now() + timeout, |bytes, remaining| {
            stream.set_write_timeout(Some(remaining.max(Duration::from_millis(1))))?;
            stream.write(bytes)
        })
    }
}

fn write_until(
    mut bytes: &[u8],
    deadline: Instant,
    mut write: impl FnMut(&[u8], Duration) -> io::Result<usize>,
) -> io::Result<()> {
    while !bytes.is_empty() {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .ok_or_else(|| io::Error::new(ErrorKind::TimedOut, "game write deadline exceeded"))?;
        match write(bytes, remaining) {
            Ok(0) => return Err(ErrorKind::WriteZero.into()),
            Ok(written) => bytes = &bytes[written..],
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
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
    serve_many_with_pushes(listeners, stop, None, move |peer, _| handle(peer))
}

pub fn serve_many_with_pushes<H>(
    listeners: Vec<TcpListener>,
    stop: Receiver<()>,
    order: Option<Arc<Mutex<()>>>,
    handle: impl Fn(SocketAddr, Arc<GameWriter>) -> H + Send + Sync + 'static,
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
                        let writer = Arc::new(GameWriter::new(stream.try_clone()?));
                        let order = order.clone();
                        let handle = Arc::clone(&handle);
                        let worker = thread::Builder::new().spawn(move || {
                            let received = receive(
                                stream,
                                &writer,
                                order.as_deref(),
                                handle(peer, Arc::clone(&writer)),
                            );
                            if let Err(error) = received
                                && error.kind() == ErrorKind::Other
                            {
                                eprintln!("connection {peer} closed: {error}");
                            }
                            let _ = writer.stream.shutdown(Shutdown::Both);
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
    writer: &GameWriter,
    order: Option<&Mutex<()>>,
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
        // A failed handler leaves nothing half done here: the player store
        // works on a copy and keeps it only once it is saved.
        let _turn = order.map(|order| order.lock().unwrap_or_else(|e| e.into_inner()));
        if writer.kicked.load(Ordering::Relaxed) {
            break;
        }
        let packet_id = frame.packet_id;
        let reply = catch_unwind(AssertUnwindSafe(|| handle(frame)))
            .map_err(|_| io::Error::other(format!("handler for packet {packet_id} panicked")))?;
        if let Some(reply) = reply {
            writer.send(&reply)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod deadline_tests {
    use super::*;

    fn socket_pair() -> (TcpStream, GameWriter) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let (server, _) = listener.accept().unwrap();
        (client, GameWriter::new(server))
    }

    #[test]
    fn kick_closes_the_socket_while_the_writer_is_locked() {
        let (mut client, writer) = socket_pair();
        let _busy = writer.lock.lock().unwrap();
        assert!(!writer.kick(&[1]));
        assert_eq!(client.read(&mut [0]).unwrap(), 0);
    }

    #[test]
    fn partial_game_writes_do_not_extend_the_send_deadline() {
        let deadline = Instant::now() + Duration::from_millis(50);
        let error = write_until(&[1, 2], deadline, |bytes, remaining| {
            assert_eq!(bytes, [1, 2]);
            thread::sleep(remaining + Duration::from_millis(10));
            Ok(1)
        })
        .unwrap_err();
        assert_eq!(error.kind(), ErrorKind::TimedOut);
    }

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
    fn a_failed_handler_closes_only_its_own_connection() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (stop_tx, stop_rx) = std::sync::mpsc::channel();
        let order = Arc::new(Mutex::new(()));
        let worker = thread::spawn(move || {
            serve_many_with_pushes(vec![listener], stop_rx, Some(order), |_, _| {
                |frame: Frame| {
                    assert_ne!(frame.packet_id, 10101, "a broken handler");
                    crate::protocol::encode_frame(frame.packet_id, 1, &[])
                }
            })
            .unwrap();
        });
        let connect = || {
            let client = TcpStream::connect(address).unwrap();
            client
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            client
        };
        let send = |mut client: &TcpStream, id| {
            client
                .write_all(&crate::protocol::encode_frame(id, 1, &[]).unwrap())
                .unwrap();
        };
        let (mut open, mut broken) = (connect(), connect());
        send(&broken, 10101);
        assert_eq!(broken.read(&mut [0]).unwrap(), 0);
        send(&open, 10100);
        assert_eq!(read_frame(&mut open).unwrap().unwrap().packet_id, 10100);
        let mut later = connect();
        send(&later, 10100);
        assert_eq!(read_frame(&mut later).unwrap().unwrap().packet_id, 10100);
        stop_tx.send(()).unwrap();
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
        drop(clients);
        worker.join().unwrap();
    }
}
