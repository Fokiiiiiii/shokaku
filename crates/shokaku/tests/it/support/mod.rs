pub mod state;

use shokaku::{
    login::{
        Region,
        new_account::{NewAccount, generate_created_without_data, starter_ships},
    },
    protocol::encode_frame,
};
use std::{
    fs,
    io::{self, BufRead, BufReader},
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command},
    sync::{
        Mutex,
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

/// The login snapshot that the tests start from: the file in
/// `SHOKAKU_TEST_SNAPSHOT_FILE`, or else one of a newly created account.
pub fn snapshot_file() -> PathBuf {
    std::env::var_os("SHOKAKU_TEST_SNAPSHOT_FILE")
        .map_or_else(|| created_snapshot(Region::Jp), PathBuf::from)
}

/// The login snapshot of a newly created account.
pub fn created_snapshot(region: Region) -> PathBuf {
    static WRITING: Mutex<()> = Mutex::new(());
    let _writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let account = NewAccount {
        name: "Tester".into(),
        ship_id: starter_ships(region)[0],
        account_id: 190_001,
        now: 1_700_000_000,
    };
    let bytes: Vec<u8> = generate_created_without_data(account, region)
        .unwrap()
        .frames()
        .flat_map(|frame| {
            encode_frame(frame.packet_id, frame.packet_index, &frame.payload).unwrap()
        })
        .collect();
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let written = directory.join(format!("snapshot-{}", std::process::id()));
    let path = directory.join(format!("snapshot-{}.bin", region as u8));
    fs::create_dir_all(directory).unwrap();
    fs::write(&written, bytes).unwrap();
    fs::rename(written, &path).unwrap();
    path
}

/// The game data that a test cannot do without. Such tests are ignored unless
/// they are asked for, so that a run shows that they were left out.
pub fn real_gamedata() -> PathBuf {
    std::env::var_os("SHOKAKU_TEST_GAMEDATA")
        .expect("SHOKAKU_TEST_GAMEDATA must name the game data directory")
        .into()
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
