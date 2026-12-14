pub mod state;

use std::{
    fs,
    io::{self, BufRead, BufReader},
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command},
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc::{self, Receiver, SyncSender, TryRecvError},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

pub const LOGIN_TIMEOUT: Duration = Duration::from_secs(30);
pub const TCP_READ_TIMEOUT: Duration = Duration::from_secs(10);

pub fn server_command() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_shokaku"));
    command.env("SHOKAKU_DATA_UPDATE", "0");
    command
}

pub fn fresh_dir(path: &Path) -> io::Result<PathBuf> {
    let mut candidate = path.to_path_buf();
    let mut suffix = 0;
    loop {
        match fs::create_dir(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                suffix += 1;
                let mut next = path.as_os_str().to_os_string();
                next.push(format!("-{suffix}"));
                candidate = next.into();
            }
            Err(error) => return Err(error),
        }
    }
}

pub fn listening_address(child: &mut Child) -> SocketAddr {
    let mut stderr = BufReader::new(child.stderr.take().unwrap());
    let mut line = String::new();
    loop {
        line.clear();
        assert_ne!(
            stderr.read_line(&mut line).unwrap(),
            0,
            "server exited before listening"
        );
        if let Some(address) = line.trim().strip_prefix("listening on ") {
            let address = address.parse().unwrap();
            thread::spawn(move || {
                let _ = std::io::copy(&mut stderr, &mut std::io::sink());
            });
            return address;
        }
    }
}

pub struct Server(pub Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

thread_local! {
    static TEMP: TempDir = {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let name = format!("shokaku-it-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        TempDir(fresh_dir(&std::env::temp_dir().join(name)).unwrap())
    };
}

pub fn temp_dir() -> PathBuf {
    TEMP.with(|dir| dir.0.clone())
}

pub struct ServerThread<T> {
    stop: SyncSender<()>,
    worker: Option<JoinHandle<T>>,
}

impl<T: Send + 'static> ServerThread<T> {
    pub fn spawn(run: impl FnOnce(Receiver<()>) -> T + Send + 'static) -> Self {
        let (stop, receiver) = mpsc::sync_channel(1);
        Self {
            stop,
            worker: Some(thread::spawn(move || run(receiver))),
        }
    }

    pub fn stop(&self) {
        self.stop.send(()).unwrap();
    }

    pub fn join(mut self) -> thread::Result<T> {
        self.worker.take().unwrap().join()
    }
}

impl<T> Drop for ServerThread<T> {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            let _ = self.stop.try_send(());
            let _ = worker.join();
        }
    }
}

pub fn accept(listener: &TcpListener, stop: &Receiver<()>) -> Option<TcpStream> {
    listener.set_nonblocking(true).unwrap();
    while matches!(stop.try_recv(), Err(TryRecvError::Empty)) {
        match listener.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(false).unwrap();
                stream.set_read_timeout(Some(TCP_READ_TIMEOUT)).unwrap();
                return Some(stream);
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(5));
            }
            Err(error) => panic!("accept failed: {error}"),
        }
    }
    None
}
