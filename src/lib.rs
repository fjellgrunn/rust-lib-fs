//! Local JSON files with typed sharding, exclusive creates and cooperative writer locks.
#![forbid(unsafe_code)]

use fjell_core::{Reader, Store};
use fjell_types::{Error, Item, Key, Result, check, dumps};
use fjell_validation::same_identity;
use std::{
    io::{ErrorKind, Write},
    path::Path,
};
/// Atomically create a new snapshot in a trusted local directory. No overwrite.
pub fn save_snapshot(path: &Path, items: &[Item]) -> Result<()> {
    let data = dumps(items)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(data.as_bytes())?;
    file.as_file().sync_all()?;
    file.persist_noclobber(path)
        .map_err(|err| match err.error.kind() {
            ErrorKind::AlreadyExists => Error::Duplicate,
            _ => Error::Io(err.error),
        })?;
    Ok(())
}

/// A trusted local directory with cooperating writers. This layout is shared with Python.
pub struct FileStore(std::path::PathBuf);
impl FileStore {
    pub fn new(root: impl AsRef<Path>) -> Result<Self> {
        std::fs::create_dir_all(&root)?;
        Ok(Self(root.as_ref().canonicalize()?))
    }
    pub fn path(&self, key: &Key) -> std::path::PathBuf {
        use sha2::{Digest, Sha256};
        let digest = hex::encode(Sha256::digest(key.token().as_bytes()));
        self.0.join(&digest[..2]).join(format!("{digest}.json"))
    }
    fn lock(&self) -> Result<std::fs::File> {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .read(true)
            .open(self.0.join(".fjell.lock"))?;
        file.lock()?;
        Ok(file)
    }
    fn publish(&self, item: &Item, replace: bool) -> Result<()> {
        let path = self.path(item.key());
        let parent = path.parent().ok_or(Error::Invalid("missing directory"))?;
        std::fs::create_dir_all(parent)?;
        let mut file = tempfile::NamedTempFile::new_in(parent)?;
        file.write_all(item.to_json().as_bytes())?;
        file.as_file().sync_all()?;
        if replace {
            file.persist(path).map_err(|err| Error::Io(err.error))?;
        } else {
            file.persist_noclobber(path)
                .map_err(|err| match err.error.kind() {
                    ErrorKind::AlreadyExists => Error::Duplicate,
                    _ => Error::Io(err.error),
                })?;
        }
        Ok(())
    }
}
impl Reader for FileStore {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        let text = match std::fs::read_to_string(self.path(key)) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        let item = Item::from_json(&text)?;
        check(item.key() == key, "file identity mismatch")?;
        Ok(Some(item))
    }
}
impl Store for FileStore {
    fn create(&mut self, item: &Item) -> Result<()> {
        let _lock = self.lock()?;
        self.publish(item, false)
    }
    fn replace(&mut self, expected: &Item, replacement: &Item) -> Result<()> {
        same_identity(expected, replacement)?;
        let _lock = self.lock()?;
        if self.get(expected.key())?.as_ref() != Some(expected) {
            return Err(Error::Conflict);
        }
        self.publish(replacement, true)
    }
    fn remove(&mut self, expected: &Item) -> Result<()> {
        let _lock = self.lock()?;
        if self.get(expected.key())?.as_ref() != Some(expected) {
            return Err(Error::Conflict);
        }
        std::fs::remove_file(self.path(expected.key()))?;
        Ok(())
    }
}
