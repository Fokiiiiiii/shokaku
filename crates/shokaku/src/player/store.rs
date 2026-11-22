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
    document: Mutex<D>,
}

impl<D: Serialize + DeserializeOwned + Clone> Store<D> {
    pub fn open(path: impl AsRef<Path>, document: D, permissions: fs::Permissions) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
            permissions,
            document: Mutex::new(document),
        }
    }

    pub fn read<R>(&self, f: impl FnOnce(&D) -> R) -> R {
        let document = self
            .document
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        f(&document)
    }

    pub fn write<R, E>(&self, f: impl FnOnce(&mut D) -> Result<R, E>) -> Result<R, StoreError<E>> {
        let mut document = self
            .document
            .lock()
            .map_err(|_| StoreError::Persist(io::Error::other("store lock poisoned")))?;
        let mut updated = document.clone();
        let result = f(&mut updated).map_err(StoreError::Rejected)?;
        persist(&self.path, &self.permissions, &updated).map_err(StoreError::Persist)?;
        *document = updated;
        Ok(result)
    }
}

fn persist<D: Serialize>(
    path: &Path,
    permissions: &fs::Permissions,
    document: &D,
) -> io::Result<()> {
    static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);
    let bytes = serde_json::to_vec(document)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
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
        let result = file
            .set_permissions(permissions.clone())
            .and_then(|()| file.write_all(&bytes))
            .and_then(|()| file.sync_all());
        drop(file);
        if let Err(error) = result {
            let _ = fs::remove_file(&temp_path);
            return Err(error);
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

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
