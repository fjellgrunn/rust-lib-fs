fn rows() -> Vec<fjell_types::Item> {
    fjell_types::loads(include_str!("../fixtures/items.json")).unwrap()
}
use fjell_core::{Reader, Store, copy_verified};
use fjell_lib::MemoryStore;
use fjell_lib_fs::{FileStore, save_snapshot};
use fjell_types::{Error, Key, Result, loads};
use serde_json::json;
fn crud(store: &mut dyn Store) -> Result<()> {
    let items = rows();
    let mut from = MemoryStore::from_items(&items)?;
    for item in &items {
        let key = item.key();
        assert_eq!(store.get(key)?, None);
        assert!(copy_verified(&mut from, store, key)?);
        assert!(!copy_verified(&mut from, store, key)?);
        let changed = item.with_field("revision", json!(2))?;
        assert!(matches!(store.create(&changed), Err(Error::Duplicate)));
        assert_eq!(store.get(key)?.as_ref(), Some(item));
        store.replace(item, &changed)?;
        assert!(matches!(store.replace(item, item), Err(Error::Conflict)));
        assert!(matches!(store.remove(item), Err(Error::Conflict)));
        assert!(matches!(
            copy_verified(&mut from, store, key),
            Err(Error::Conflict)
        ));
        assert_eq!(store.get(key)?.as_ref(), Some(&changed));
        store.remove(&changed)?;
        assert_eq!(store.get(key)?, None);
        assert_eq!(from.get(key)?.as_ref(), Some(item));
    }
    assert!(matches!(
        store.replace(&items[2], &items[3]),
        Err(Error::Invalid(_))
    ));
    Ok(())
}

#[test]
fn portable_files_and_collision() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut files = FileStore::new(dir.path())?;
    crud(&mut files)?;
    let path = dir.path().join("entries.json");
    save_snapshot(&path, &rows())?;
    assert!(matches!(save_snapshot(&path, &[]), Err(Error::Duplicate)));
    assert_eq!(loads(&std::fs::read_to_string(&path)?)?, rows());
    let wrong = &rows()[0];
    let item = &rows()[2];
    std::fs::write(files.path(item.key()), wrong.to_json())?;
    assert!(files.get(item.key()).is_err());
    Ok(())
}

#[test]
fn concurrent_creates_keep_one_winner() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut files = FileStore::new(dir.path())?;
    let entry = &rows()[2];
    let mut workers = vec![];
    for i in 0..8 {
        let item = entry.with_field("revision", json!(i))?;
        let mut other = FileStore::new(dir.path())?;
        workers.push(std::thread::spawn(move || {
            other.create(&item).map(|()| item)
        }));
    }
    let mut winners = vec![];
    for worker in workers {
        match worker.join().unwrap() {
            Ok(item) => winners.push(item),
            Err(Error::Duplicate) => {}
            Err(e) => return Err(e),
        }
    }
    assert_eq!(winners.len(), 1);
    assert_eq!(files.get(entry.key())?, winners.pop());
    Ok(())
}

#[test]
fn shared_path_and_reopen() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let row = &rows()[2];
    let mut store = FileStore::new(dir.path())?;
    store.create(row)?;
    assert!(
        store
            .path(row.key())
            .ends_with("26/269f0d343145b82c8a06926cc5d54c6db7cbce8a5be7b2846a57b83cb2ca7e06.json")
    );
    let mut other = FileStore::new(dir.path())?;
    assert_eq!(other.get(row.key())?.as_ref(), Some(row));
    assert!(
        other
            .path(&Key::new("account", "../escape")?)
            .starts_with(dir.path().canonicalize()?)
    );
    Ok(())
}
