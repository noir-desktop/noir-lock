use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

pub struct InstanceLock {
    _file: File,
}

pub enum Acquire {
    Acquired(InstanceLock),
    AlreadyRunning,
}

pub fn acquire_at(path: &Path) -> io::Result<Acquire> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)?;
    match file.try_lock() {
        Ok(()) => Ok(Acquire::Acquired(InstanceLock { _file: file })),
        Err(TryLockError::WouldBlock) => Ok(Acquire::AlreadyRunning),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn path_from(runtime_dir: Option<&str>) -> Option<PathBuf> {
    let runtime_dir = Path::new(runtime_dir?);
    runtime_dir
        .is_absolute()
        .then(|| runtime_dir.join("noir-lock.lock"))
}

pub fn default_path() -> Option<PathBuf> {
    path_from(std::env::var("XDG_RUNTIME_DIR").ok().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn tmp(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("noir-lock-{name}-{}.lock", std::process::id()))
    }

    #[test]
    fn second_instance_is_refused() {
        let path = tmp("second");
        let first = acquire_at(&path).unwrap();
        assert!(matches!(first, Acquire::Acquired(_)));
        let second = acquire_at(&path).unwrap();
        assert!(matches!(second, Acquire::AlreadyRunning));
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn lock_is_free_after_release() {
        let path = tmp("release");
        let first = acquire_at(&path).unwrap();
        drop(first);
        let again = acquire_at(&path).unwrap();
        assert!(matches!(again, Acquire::Acquired(_)));
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn missing_runtime_dir_gives_no_path() {
        assert_eq!(path_from(None), None);
        assert_eq!(
            path_from(Some("/run/user/1000")),
            Some(PathBuf::from("/run/user/1000/noir-lock.lock"))
        );
    }
}
