use super::database::{self, Fields};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::Mutex,
};

pub const MAX_STATE_BYTES: usize = 1_048_576;

pub enum StoreError<E> {
    Rejected(E),
    Persist(io::Error),
}

pub struct Store<D> {
    path: PathBuf,
    document: Mutex<(D, Fields)>,
}

impl<D: Serialize + DeserializeOwned + Clone> Store<D> {
    pub(super) fn open(
        input: &Path,
        document: D,
        previous: Option<&Fields>,
        snapshot: Option<&crate::login::snapshot::Snapshot>,
    ) -> io::Result<Self> {
        let path = database::path(input);
        let fields = database::fields(&document)?;
        if previous != Some(&fields) || snapshot.is_some() {
            let db = redb::Database::create(&path).map_err(io::Error::other)?;
            database::update_with_login(&db, previous, &fields, snapshot)?;
        }
        Ok(Self {
            path,
            document: Mutex::new((document, fields)),
        })
    }

    pub fn read<R>(&self, f: impl FnOnce(&D) -> R) -> R {
        let doc = self.document.lock().unwrap_or_else(|e| e.into_inner());
        f(&doc.0)
    }

    pub fn write<R, E>(&self, f: impl FnOnce(&mut D) -> Result<R, E>) -> Result<R, StoreError<E>> {
        self.write_with_login(|doc| Ok((f(doc)?, None)))
    }

    pub(super) fn write_with_login<R, E>(
        &self,
        f: impl FnOnce(&mut D) -> Result<(R, Option<crate::login::snapshot::Snapshot>), E>,
    ) -> Result<R, StoreError<E>> {
        self.apply_with_login(f, |_| Ok(()))
    }
    pub(super) fn apply_with_login<R, E>(
        &self,
        f: impl FnOnce(&mut D) -> Result<(R, Option<crate::login::snapshot::Snapshot>), E>,
        prepare: impl FnOnce(&mut D) -> io::Result<()>,
    ) -> Result<R, StoreError<E>> {
        let mut doc = self
            .document
            .lock()
            .map_err(|_| StoreError::Persist(io::Error::other("store lock poisoned")))?;
        let mut updated = doc.0.clone();
        let (result, seed) = f(&mut updated).map_err(StoreError::Rejected)?;
        prepare(&mut updated).map_err(StoreError::Persist)?;
        let fields = database::fields(&updated).map_err(StoreError::Persist)?;
        let db = database::open(&self.path).map_err(StoreError::Persist)?;
        database::update_with_login(&db, Some(&doc.1), &fields, seed.as_ref())
            .map_err(StoreError::Persist)?;
        *doc = (updated, fields);
        Ok(result)
    }
}

pub fn legacy(input: &Path) -> io::Result<Option<Vec<u8>>> {
    let path = if input
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("json"))
    {
        input.to_owned()
    } else {
        input.with_extension("json")
    };
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

pub fn initialize(input: &Path, document: &impl Serialize) -> io::Result<()> {
    if database::inspect(input)?.is_some() || legacy(input)?.is_some() {
        return Ok(());
    }
    let db = redb::Database::create(database::path(input)).map_err(io::Error::other)?;
    database::update(&db, None, &database::fields(document)?)
}
