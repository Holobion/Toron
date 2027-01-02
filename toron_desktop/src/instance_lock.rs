use std::{
    fs::{self, File, TryLockError},
    io,
    path::Path,
};
use thiserror::Error;

/// The reason the application cannot claim its data folder.
#[derive(Debug, Error)]
pub enum InstanceLockError {
    #[error("the application is already running")]
    AlreadyRunning,
    #[error("cannot lock the data folder: {0}")]
    Io(#[from] io::Error),
}

/// Proves that this process is the only one using the data folder: two web engines writing the
/// same cookies would sign the user out. Released when dropped.
#[derive(Debug)]
pub struct InstanceLock {
    _file: File,
}

impl InstanceLock {
    /// Claims `folder`, created when missing.
    ///
    /// Returns [`InstanceLockError::AlreadyRunning`] when another process holds it, and
    /// [`InstanceLockError::Io`] when the folder cannot be written.
    pub fn acquire(folder: &Path) -> Result<Self, InstanceLockError> {
        fs::create_dir_all(folder)?;
        let file = File::create(folder.join("instance.lock"))?;
        match file.try_lock() {
            Ok(()) => Ok(Self { _file: file }),
            Err(TryLockError::WouldBlock) => Err(InstanceLockError::AlreadyRunning),
            Err(TryLockError::Error(error)) => Err(error.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_instance_at_a_time() {
        let folder = tempfile::tempdir().expect("folder");
        let first = InstanceLock::acquire(folder.path()).expect("first");
        assert!(matches!(
            InstanceLock::acquire(folder.path()),
            Err(InstanceLockError::AlreadyRunning)
        ));
        drop(first);
        assert!(InstanceLock::acquire(folder.path()).is_ok());
    }
}
