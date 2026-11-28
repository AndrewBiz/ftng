//! `move` command: move media files into an archive folder.

use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::contract::media_type::{self, MediaKind};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Destination layout for one move batch.
#[derive(Debug, Clone)]
pub struct MoveTargets {
    root: PathBuf,
    raw: Option<PathBuf>,
    video: Option<PathBuf>,
}

/// Result of moving one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveOutcome {
    /// Input path.
    pub source: PathBuf,
    /// Final path (or planned path in dry-run).
    pub target: PathBuf,
    /// Whether the file was moved (false when already in place).
    pub changed: bool,
}

/// Errors produced by `move`.
#[derive(Debug)]
pub enum MoveError {
    /// Target root does not exist.
    TargetMissing(PathBuf),
    /// Target root is not a directory.
    TargetNotDirectory(PathBuf),
    /// Could not create a subdirectory.
    CreateDir(PathBuf, io::Error),
    /// Source is not a regular file.
    NotAFile(PathBuf),
    /// Extension is not a supported media type.
    Unsupported(PathBuf),
    /// Target already exists and `--force` was not set.
    TargetExists(PathBuf),
    /// Filesystem failure for a specific path.
    Io(PathBuf, io::Error),
}

impl fmt::Display for MoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TargetMissing(path) => {
                write!(f, "{}: target folder does not exist", path.display())
            }
            Self::TargetNotDirectory(path) => {
                write!(f, "{}: target is not a directory", path.display())
            }
            Self::CreateDir(path, err) => {
                write!(f, "{}: cannot create directory: {err}", path.display())
            }
            Self::NotAFile(path) => write!(f, "{}: not a file", path.display()),
            Self::Unsupported(path) => write!(f, "{}: unsupported media type", path.display()),
            Self::TargetExists(path) => {
                write!(f, "{}: target already exists (use --force)", path.display())
            }
            Self::Io(path, err) => write!(f, "{}: {err}", path.display()),
        }
    }
}

impl std::error::Error for MoveError {}

impl MoveTargets {
    /// Validate the target and create `RAW`/`VIDEO` for `--arrange`.
    ///
    /// In dry-run mode directories are validated but not created.
    pub fn new(target: &Path, arrange: bool, dry_run: bool) -> Result<Self, MoveError> {
        let root =
            fs::canonicalize(target).map_err(|_| MoveError::TargetMissing(target.to_path_buf()))?;
        if !root.is_dir() {
            return Err(MoveError::TargetNotDirectory(target.to_path_buf()));
        }
        let raw = arrange.then(|| root.join("RAW"));
        let video = arrange.then(|| root.join("VIDEO"));
        if arrange && !dry_run {
            for dir in [&raw, &video].into_iter().flatten() {
                if !dir.exists() {
                    fs::create_dir(dir)
                        .map_err(|err| MoveError::CreateDir(dir.to_path_buf(), err))?;
                } else if !dir.is_dir() {
                    return Err(MoveError::TargetNotDirectory(dir.to_path_buf()));
                }
            }
        }
        Ok(Self { root, raw, video })
    }

    /// Absolute target root.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Remove empty `RAW`/`VIDEO` directories after an arranged move.
    pub fn finish(&self) -> Result<(), MoveError> {
        for dir in [&self.raw, &self.video].into_iter().flatten() {
            match fs::read_dir(dir) {
                Ok(mut entries) => {
                    if entries.next().is_none() {
                        fs::remove_dir(dir).map_err(|err| MoveError::Io(dir.to_path_buf(), err))?;
                    }
                }
                Err(err) if err.kind() == io::ErrorKind::NotFound => {}
                Err(err) => return Err(MoveError::Io(dir.to_path_buf(), err)),
            }
        }
        Ok(())
    }

    fn destination(&self, source: &Path, kind: MediaKind) -> PathBuf {
        let dir = match kind {
            MediaKind::Raw => self.raw.as_deref().unwrap_or(&self.root),
            MediaKind::Video => self.video.as_deref().unwrap_or(&self.root),
            MediaKind::Image | MediaKind::Audio => &self.root,
        };
        dir.join(source.file_name().unwrap_or_default())
    }
}

/// Move one file into the prepared target layout.
pub fn move_one(
    source: &Path,
    targets: &MoveTargets,
    dry_run: bool,
    force: bool,
) -> Result<MoveOutcome, MoveError> {
    if !source.is_file() {
        return Err(MoveError::NotAFile(source.to_path_buf()));
    }
    let kind =
        media_type::classify(source).ok_or_else(|| MoveError::Unsupported(source.to_path_buf()))?;
    let destination = targets.destination(source, kind);

    if is_same_file(source, &destination) {
        return Ok(MoveOutcome {
            source: source.to_path_buf(),
            target: destination,
            changed: false,
        });
    }
    if destination.exists() && !force {
        return Err(MoveError::TargetExists(destination));
    }
    if !dry_run {
        move_path(source, &destination, force)?;
    }
    Ok(MoveOutcome {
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

fn move_path(source: &Path, destination: &Path, force: bool) -> Result<(), MoveError> {
    if destination.exists() {
        if !force {
            return Err(MoveError::TargetExists(destination.to_path_buf()));
        }
        fs::remove_file(destination)
            .map_err(|err| MoveError::Io(destination.to_path_buf(), err))?;
    }
    match fs::rename(source, destination) {
        Ok(()) => Ok(()),
        Err(err) if is_cross_device(&err) => copy_then_remove(source, destination),
        Err(err) => Err(MoveError::Io(source.to_path_buf(), err)),
    }
}

fn is_cross_device(err: &io::Error) -> bool {
    #[cfg(unix)]
    {
        // EXDEV is 18 on Linux and macOS.
        err.raw_os_error() == Some(18)
    }
    #[cfg(windows)]
    {
        // ERROR_NOT_SAME_DEVICE
        err.raw_os_error() == Some(17)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = err;
        false
    }
}

fn copy_then_remove(source: &Path, destination: &Path) -> Result<(), MoveError> {
    let source_meta =
        fs::metadata(source).map_err(|err| MoveError::Io(source.to_path_buf(), err))?;
    let temp = temp_path(destination);
    fs::copy(source, &temp).map_err(|err| MoveError::Io(temp.clone(), err))?;

    let result = (|| -> Result<(), MoveError> {
        if let (Ok(modified), Ok(accessed)) = (source_meta.modified(), source_meta.accessed()) {
            let file = fs::OpenOptions::new()
                .write(true)
                .open(&temp)
                .map_err(|err| MoveError::Io(temp.clone(), err))?;
            file.set_times(
                fs::FileTimes::new()
                    .set_modified(modified)
                    .set_accessed(accessed),
            )
            .map_err(|err| MoveError::Io(temp.clone(), err))?;
        }
        fs::rename(&temp, destination)
            .map_err(|err| MoveError::Io(destination.to_path_buf(), err))?;
        fs::remove_file(source).map_err(|err| MoveError::Io(source.to_path_buf(), err))?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn file(path: &Path, bytes: &[u8]) {
        fs::write(path, bytes).unwrap();
    }

    #[test]
    fn moves_image_to_target_root() {
        let dir = tempdir().unwrap();
        let target = dir.path().join("target");
        fs::create_dir(&target).unwrap();
        let source = dir.path().join("photo.JPG");
        file(&source, b"x");
        let targets = MoveTargets::new(&target, false, false).unwrap();
        let outcome = move_one(&source, &targets, false, false).unwrap();
        assert!(outcome.changed);
        assert!(outcome.target.exists());
        assert!(!source.exists());
    }

    #[test]
    fn arranges_raw_and_video() {
        let dir = tempdir().unwrap();
        let target = dir.path().join("target");
        fs::create_dir(&target).unwrap();
        let raw = dir.path().join("a.CR2");
        let video = dir.path().join("b.MTS");
        file(&raw, b"r");
        file(&video, b"v");
        let targets = MoveTargets::new(&target, true, false).unwrap();
        move_one(&raw, &targets, false, false).unwrap();
        move_one(&video, &targets, false, false).unwrap();
        assert!(target.join("RAW/a.CR2").exists());
        assert!(target.join("VIDEO/b.MTS").exists());
    }

    #[test]
    fn removes_empty_arrange_dirs() {
        let dir = tempdir().unwrap();
        let target = dir.path().join("target");
        fs::create_dir(&target).unwrap();
        let source = dir.path().join("photo.JPG");
        file(&source, b"x");
        let targets = MoveTargets::new(&target, true, false).unwrap();
        move_one(&source, &targets, false, false).unwrap();
        targets.finish().unwrap();
        assert!(!target.join("RAW").exists());
        assert!(!target.join("VIDEO").exists());
    }

    #[test]
    fn refuses_overwrite_without_force() {
        let dir = tempdir().unwrap();
        let target = dir.path().join("target");
        fs::create_dir(&target).unwrap();
        let source = dir.path().join("photo.JPG");
        file(&source, b"x");
        file(&target.join("photo.JPG"), b"y");
        let targets = MoveTargets::new(&target, false, false).unwrap();
        assert!(matches!(
            move_one(&source, &targets, false, false),
            Err(MoveError::TargetExists(_))
        ));
    }

    #[test]
    fn force_replaces_existing_target() {
        let dir = tempdir().unwrap();
        let target = dir.path().join("target");
        fs::create_dir(&target).unwrap();
        let source = dir.path().join("photo.JPG");
        file(&source, b"new");
        file(&target.join("photo.JPG"), b"old");
        let targets = MoveTargets::new(&target, false, false).unwrap();
        move_one(&source, &targets, false, true).unwrap();
        assert_eq!(fs::read(target.join("photo.JPG")).unwrap(), b"new");
        assert!(!source.exists());
    }

    #[test]
    fn file_already_in_target_is_unchanged() {
        let dir = tempdir().unwrap();
        let target = dir.path().join("target");
        fs::create_dir(&target).unwrap();
        let source = target.join("photo.JPG");
        file(&source, b"x");
        let targets = MoveTargets::new(&target, false, false).unwrap();
        let outcome = move_one(&source, &targets, false, false).unwrap();
        assert!(!outcome.changed);
        assert!(source.exists());
    }

    #[test]
    fn dry_run_does_not_create_or_move() {
        let dir = tempdir().unwrap();
        let target = dir.path().join("target");
        fs::create_dir(&target).unwrap();
        let source = dir.path().join("photo.CR2");
        file(&source, b"x");
        let targets = MoveTargets::new(&target, true, true).unwrap();
        let outcome = move_one(&source, &targets, true, false).unwrap();
        assert!(outcome.changed);
        assert!(source.exists());
        assert!(!target.join("RAW").exists());
        assert!(!outcome.target.exists());
    }

    #[test]
    fn copy_then_remove_preserves_content_and_removes_source() {
        let dir = tempdir().unwrap();
        let source = dir.path().join("source.MTS");
        let destination = dir.path().join("destination.MTS");
        file(&source, b"video-bytes");
        copy_then_remove(&source, &destination).unwrap();
        assert_eq!(fs::read(&destination).unwrap(), b"video-bytes");
        assert!(!source.exists());
    }
}
