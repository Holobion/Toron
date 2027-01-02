use std::{
    fs::{self, DirBuilder, File, Permissions, TryLockError},
    io,
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    path::Path,
};
use thiserror::Error;

const OWNER_ONLY: u32 = 0o700;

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
    /// Claims `folder`, created when missing, and closes it to the other users of the computer: it
    /// holds the session cookie.
    ///
    /// Returns [`InstanceLockError::AlreadyRunning`] when another process holds it, and
    /// [`InstanceLockError::Io`] when the folder cannot be written.
    pub fn acquire(folder: &Path) -> Result<Self, InstanceLockError> {
        DirBuilder::new()
            .recursive(true)
            .mode(OWNER_ONLY)
            .create(folder)?;
        fs::set_permissions(folder, Permissions::from_mode(OWNER_ONLY))?;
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

    #[test]
    fn other_users_cannot_open_the_folder() {
        let parent = tempfile::tempdir().expect("folder");
        let existing = parent.path().join("existing");
        fs::create_dir(&existing).expect("folder");
        fs::set_permissions(&existing, Permissions::from_mode(0o775)).expect("permissions");
        for folder in [existing, parent.path().join("new")] {
            let _lock = InstanceLock::acquire(&folder).expect("lock");
            let mode = fs::metadata(&folder)
                .expect("metadata")
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, OWNER_ONLY);
        }
    }
}
