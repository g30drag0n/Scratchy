//! Makes sure only one Scratchy runs, so two copies can't overwrite each other's notes.

use std::fs::{self, File, TryLockError};
use std::io;
use std::path::Path;

/// Takes the lock, or returns `None` if another copy holds it.
/// Windows releases it when the returned `File` is dropped, even after a crash.
pub fn lock(path: &Path) -> io::Result<Option<File>> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let file = File::create(path)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_lock_is_refused_until_the_first_is_dropped() {
        let name = format!("scratchy-{}.lock", std::process::id());
        let path = std::env::temp_dir().join(name);
        let first = lock(&path).unwrap();
        assert!(first.is_some());
        assert!(lock(&path).unwrap().is_none());
        drop(first);
        assert!(lock(&path).unwrap().is_some());
        let _ = fs::remove_file(&path);
    }
}
