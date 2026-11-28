//! `backup` command: copy media files into a backup folder.

use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Prepared backup directory.
#[derive(Debug, Clone)]
pub struct BackupTargets {
    root: PathBuf,
}

/// Result of backing up one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupOutcome {
    /// Input path, passed through unchanged.
    pub source: PathBuf,
    /// Backup path.
    pub target: PathBuf,
    /// Whether a copy was made.
    pub changed: bool,
}

/// Errors produced by `backup`.
#[derive(Debug)]
pub enum BackupError {
    /// Backup path exists but is not a directory.
    NotDirectory(PathBuf),
    /// Could not create the backup directory.
    CreateDir(PathBuf, io::Error),
    /// Source is not a regular file.
    NotAFile(PathBuf),
    /// Target already exists and `--force` was not set.
    TargetExists(PathBuf),
    /// Filesystem failure for a specific path.
    Io(PathBuf, io::Error),
}

impl fmt::Display for BackupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotDirectory(path) => {
                write!(f, "{}: backup path is not a directory", path.display())
            }
            Self::CreateDir(path, err) => {
                write!(
                    f,
                    "{}: cannot create backup directory: {err}",
                    path.display()
                )
            }
            Self::NotAFile(path) => write!(f, "{}: not a file", path.display()),
            Self::TargetExists(path) => {
                write!(
                    f,
                    "{}: backup target already exists (use --force)",
                    path.display()
                )
            }
            Self::Io(path, err) => write!(f, "{}: {err}", path.display()),
        }
    }
}

impl std::error::Error for BackupError {}

impl BackupTargets {
    /// Validate or create the backup directory.
    ///
    /// In dry-run mode a missing directory is planned but not created.
    pub fn new(directory: &Path, dry_run: bool) -> Result<Self, BackupError> {
        let root = if directory.exists() {
            if !directory.is_dir() {
                return Err(BackupError::NotDirectory(directory.to_path_buf()));
            }
            fs::canonicalize(directory)
                .map_err(|err| BackupError::Io(directory.to_path_buf(), err))?
        } else if dry_run {
            absolute(directory)
        } else {
            fs::create_dir_all(directory)
                .map_err(|err| BackupError::CreateDir(directory.to_path_buf(), err))?;
            fs::canonicalize(directory)
                .map_err(|err| BackupError::Io(directory.to_path_buf(), err))?
        };
        Ok(Self { root })
    }

    /// Absolute backup root.
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn destination(&self, source: &Path) -> PathBuf {
        self.root.join(source.file_name().unwrap_or_default())
    }
}

/// Copy one file into the backup directory.
pub fn backup_one(
    source: &Path,
    targets: &BackupTargets,
    dry_run: bool,
    force: bool,
) -> Result<BackupOutcome, BackupError> {
    if !source.is_file() {
        return Err(BackupError::NotAFile(source.to_path_buf()));
    }
    let destination = targets.destination(source);
    if is_same_file(source, &destination) {
        return Ok(BackupOutcome {
            source: source.to_path_buf(),
            target: destination,
            changed: false,
        });
    }
    if destination.exists() && !force {
        return Err(BackupError::TargetExists(destination));
    }
    if !dry_run {
        copy_path(source, &destination, force)?;
    }
    Ok(BackupOutcome {
        source: source.to_path_buf(),
        target: destination,
        changed: true,
    })
}

fn is_same_file(source: &Path, destination: &Path) -> bool {
    if source == destination {
        return true;
    }
    let same_parent = match (source.parent(), destination.parent()) {
        (Some(a), Some(b)) => canonical(a) == canonical(b),
        _ => false,
    };
    same_parent && source.file_name() == destination.file_name()
}

fn canonical(path: &Path) -> Option<PathBuf> {
    fs::canonicalize(path).ok()
}

fn copy_path(source: &Path, destination: &Path, force: bool) -> Result<(), BackupError> {
    let temp = temp_path(destination);
    crate::ops::file_copy::copy_preserving_times(source, &temp)
        .map_err(|err| BackupError::Io(temp.clone(), err))?;
    let result = (|| -> Result<(), BackupError> {
        if destination.exists() {
            if !force {
                return Err(BackupError::TargetExists(destination.to_path_buf()));
            }
            fs::remove_file(destination)
                .map_err(|err| BackupError::Io(destination.to_path_buf(), err))?;
        }
        fs::rename(&temp, destination)
            .map_err(|err| BackupError::Io(destination.to_path_buf(), err))?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

fn temp_path(destination: &Path) -> PathBuf {
    let suffix = format!(
        ".ftng-tmp-{}-{}",
        process::id(),
        TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
    );
    let mut name = OsString::from(".");
    name.push(
        destination
            .file_name()
            .map(|name| name.to_os_string())
            .unwrap_or_default(),
    );
    name.push(suffix);
    destination.with_file_name(name)
}

fn absolute(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};
    use tempfile::tempdir;

    fn file(path: &Path, bytes: &[u8]) {
        fs::write(path, bytes).unwrap();
    }

    #[test]
    fn creates_backup_dir_and_copies() {
        let dir = tempdir().unwrap();
        let source = dir.path().join("photo.JPG");
        file(&source, b"x");
        let backup = dir.path().join("backup");
        let targets = BackupTargets::new(&backup, false).unwrap();
        let outcome = backup_one(&source, &targets, false, false).unwrap();
        assert!(outcome.changed);
        assert!(backup.join("photo.JPG").exists());
        assert!(source.exists());
    }

    #[test]
    fn preserves_mtime() {
        let dir = tempdir().unwrap();
        let source = dir.path().join("photo.JPG");
        file(&source, b"x");
        let mtime = SystemTime::UNIX_EPOCH + Duration::from_secs(1_600_000_000);
        fs::File::options()
            .write(true)
            .open(&source)
            .unwrap()
            .set_times(fs::FileTimes::new().set_modified(mtime))
            .unwrap();
        let backup = dir.path().join("backup");
        let targets = BackupTargets::new(&backup, false).unwrap();
        backup_one(&source, &targets, false, false).unwrap();
        assert_eq!(
            fs::metadata(backup.join("photo.JPG"))
                .unwrap()
                .modified()
                .unwrap(),
            mtime
        );
    }

    #[test]
    fn refuses_overwrite_without_force() {
        let dir = tempdir().unwrap();
        let source = dir.path().join("photo.JPG");
        file(&source, b"x");
        let backup = dir.path().join("backup");
        fs::create_dir(&backup).unwrap();
        file(&backup.join("photo.JPG"), b"old");
        let targets = BackupTargets::new(&backup, false).unwrap();
        assert!(matches!(
            backup_one(&source, &targets, false, false),
            Err(BackupError::TargetExists(_))
        ));
    }

    #[test]
    fn force_overwrites_existing_backup() {
        let dir = tempdir().unwrap();
        let source = dir.path().join("photo.JPG");
        file(&source, b"new");
        let backup = dir.path().join("backup");
        fs::create_dir(&backup).unwrap();
        file(&backup.join("photo.JPG"), b"old");
        let targets = BackupTargets::new(&backup, false).unwrap();
        backup_one(&source, &targets, false, true).unwrap();
        assert_eq!(fs::read(backup.join("photo.JPG")).unwrap(), b"new");
    }

    #[test]
    fn dry_run_does_not_create_or_copy() {
        let dir = tempdir().unwrap();
        let source = dir.path().join("photo.JPG");
        file(&source, b"x");
        let backup = dir.path().join("backup");
        let targets = BackupTargets::new(&backup, true).unwrap();
        let outcome = backup_one(&source, &targets, true, false).unwrap();
        assert!(outcome.changed);
        assert!(source.exists());
        assert!(!backup.exists());
    }
}
