use serde::{Serialize, de::DeserializeOwned};
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

pub const MAX_STATE_BYTES: usize = 1_048_576;

pub enum StoreError<E> {
    Rejected(E),
    Persist(io::Error),
}

pub struct Store<D> {
    path: PathBuf,
    permissions: fs::Permissions,
    document: Mutex<StoredDocument<D>>,
}

struct StoredDocument<D> {
    value: D,
    persisted: Option<Vec<u8>>,
}

impl<D: Serialize + DeserializeOwned + Clone> Store<D> {
    pub fn open(path: impl AsRef<Path>, document: D, permissions: fs::Permissions) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
            permissions,
            document: Mutex::new(StoredDocument {
                value: document,
                persisted: None,
            }),
        }
    }

    pub fn read<R>(&self, f: impl FnOnce(&D) -> R) -> R {
        let document = self
            .document
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        f(&document.value)
    }

    pub fn write<R, E>(&self, f: impl FnOnce(&mut D) -> Result<R, E>) -> Result<R, StoreError<E>> {
        let mut document = self
            .document
            .lock()
            .map_err(|_| StoreError::Persist(io::Error::other("store lock poisoned")))?;
        let mut updated = document.value.clone();
        let result = f(&mut updated).map_err(StoreError::Rejected)?;
        let bytes = serde_json::to_vec(&updated).map_err(|error| {
            StoreError::Persist(io::Error::new(io::ErrorKind::InvalidData, error))
        })?;
        if document.persisted.as_ref() != Some(&bytes) {
            persist(&self.path, Some(&self.permissions), &bytes).map_err(StoreError::Persist)?;
            document.persisted = Some(bytes);
        }
        document.value = updated;
        Ok(result)
    }
}

pub fn initialize(path: &Path, document: &impl Serialize) -> io::Result<()> {
    let bytes = serde_json::to_vec(document)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    match persist(path, None, &bytes) {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        result => result,
    }
}

pub(crate) fn persist(
    path: &Path,
    permissions: Option<&fs::Permissions>,
    bytes: &[u8],
) -> io::Result<()> {
    retry_persist(|| persist_once(path, permissions, bytes))
}

fn persist_once(
    path: &Path,
    permissions: Option<&fs::Permissions>,
    bytes: &[u8],
) -> io::Result<()> {
    static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);
    if bytes.len() > MAX_STATE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "player state exceeds size limit",
        ));
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid player state path"))?;
    let mut last_error = None;
    for _ in 0..32 {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let mut temp_name = name.to_os_string();
        temp_name.push(format!(".{}.{}.tmp", std::process::id(), id));
        let temp_path = parent.join(temp_name);
        let mut file = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)
        {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                last_error = Some(error);
                continue;
            }
            Err(error) => return Err(error),
        };
        let result = permissions
            .map_or(Ok(()), |permissions| {
                file.set_permissions(permissions.clone())
            })
            .and_then(|()| file.write_all(bytes))
            .and_then(|()| file.sync_all());
        drop(file);
        if let Err(error) = result {
            let _ = fs::remove_file(&temp_path);
            return Err(error);
        }
        if permissions.is_none() {
            let result = fs::hard_link(&temp_path, path);
            let _ = fs::remove_file(&temp_path);
            return result;
        }
        if let Err(error) = fs::rename(&temp_path, path) {
            let _ = fs::remove_file(&temp_path);
            return Err(error);
        }
        return Ok(());
    }
    Err(last_error.unwrap_or_else(|| {
        io::Error::new(
            io::ErrorKind::AlreadyExists,
            "could not create player state file",
        )
    }))
}

fn retry_persist(mut attempt: impl FnMut() -> io::Result<()>) -> io::Result<()> {
    #[cfg(windows)]
    for delay_ms in [10, 20, 40, 80, 160, 320, 640] {
        match attempt() {
            Err(error) if matches!(error.raw_os_error(), Some(5 | 32 | 33)) => {
                std::thread::sleep(std::time::Duration::from_millis(delay_ms));
            }
            result => return result,
        }
    }
    attempt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[cfg(windows)]
    #[test]
    fn replaces_state_when_a_windows_file_lock_outlasts_the_initial_retries() {
        use std::os::windows::fs::OpenOptionsExt;

        let dir =
            std::env::temp_dir().join(format!("shokaku-store-replace-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("state");
        fs::write(&path, b"previous").unwrap();
        let permissions = fs::metadata(&path).unwrap().permissions();
        let mut locked = Some(
            OpenOptions::new()
                .read(true)
                .share_mode(1)
                .open(&path)
                .unwrap(),
        );

        let mut blocked_attempts = 0;
        let result = retry_persist(|| {
            let result = persist_once(&path, Some(&permissions), b"updated");
            if locked.is_some() {
                assert!(result.is_err());
                assert_eq!(fs::read(&path).unwrap(), b"previous");
                blocked_attempts += 1;
                if blocked_attempts == 6 {
                    drop(locked.take());
                }
            }
            result
        });
        drop(locked);

        let saved = fs::read(&path).unwrap();
        let entries = fs::read_dir(&dir).unwrap().count();
        fs::remove_file(&path).unwrap();
        fs::remove_dir(&dir).unwrap();
        assert_eq!(blocked_attempts, 6);
        result.unwrap();
        assert_eq!(saved, b"updated");
        assert_eq!(entries, 1);
    }

    #[test]
    fn initial_state_is_published_only_after_a_complete_write() {
        let dir = std::env::temp_dir().join(format!("shokaku-store-init-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("state");
        assert!(initialize(&path, &"x".repeat(MAX_STATE_BYTES)).is_err());
        assert!(!path.exists());
        initialize(&path, &"first").unwrap();
        initialize(&path, &"second").unwrap();
        assert_eq!(fs::read(&path).unwrap(), br#""first""#);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn writes_are_atomic_on_rejection_failure_and_size_limit() {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "shokaku-store-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("state");
        fs::write(&path, b"\"before\"").unwrap();
        let store = Store::open(
            &path,
            String::from("before"),
            fs::metadata(&path).unwrap().permissions(),
        );
        let rejected = store.write(|doc| {
            *doc = "rejected".into();
            Err::<(), _>("no")
        });
        assert!(matches!(rejected, Err(StoreError::Rejected("no"))));
        assert_eq!(store.read(Clone::clone), "before");
        let oversized = store.write(|doc| {
            *doc = "x".repeat(MAX_STATE_BYTES);
            Ok::<_, ()>(())
        });
        assert!(
            matches!(oversized, Err(StoreError::Persist(ref e)) if e.kind() == io::ErrorKind::InvalidData)
        );
        assert_eq!(store.read(Clone::clone), "before");
        assert_eq!(fs::read(&path).unwrap(), b"\"before\"");
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        let failed = store.write(|doc| {
            *doc = "failed".into();
            Ok::<_, ()>(())
        });
        assert!(matches!(failed, Err(StoreError::Persist(_))));
        assert_eq!(store.read(Clone::clone), "before");
        fs::remove_dir(&path).unwrap();
        store
            .write(|doc| {
                *doc = "after".into();
                Ok::<_, ()>(())
            })
            .unwrap_or_else(|_| panic!("write failed"));
        assert_eq!(store.read(Clone::clone), "after");
        assert_eq!(fs::read(&path).unwrap(), b"\"after\"");
        fs::remove_dir_all(dir).unwrap();
    }
}
