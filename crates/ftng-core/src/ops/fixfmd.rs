//! `fixfmd` command: set file mtime from the standard file name.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{Local, LocalResult, TimeZone};

use crate::contract::name::ParsedName;

/// Result of fixing one file mtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixfmdOutcome {
    /// Input path.
    pub source: PathBuf,
    /// Date parsed from the name, formatted `YYYY-MM-DD HH:MM:SS`.
    pub date: String,
    /// Whether the write was skipped because of `--no-run`.
    pub no_run: bool,
}

/// Errors produced by `fixfmd`.
#[derive(Debug)]
pub enum FixfmdError {
    /// Source is not a regular file.
    NotAFile(PathBuf),
    /// The file name does not contain a full standard date-time.
    NotStandard(PathBuf),
    /// The parsed date is not representable in the local timezone.
    InvalidDate(PathBuf),
    /// Filesystem failure.
    Io(PathBuf, std::io::Error),
}

impl fmt::Display for FixfmdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAFile(path) => write!(f, "{}: not a file", path.display()),
            Self::NotStandard(path) => {
                write!(f, "{}: wrong date-time-in-the-name", path.display())
            }
            Self::InvalidDate(path) => {
                write!(
                    f,
                    "{}: date-time cannot be represented locally",
                    path.display()
                )
            }
            Self::Io(path, err) => write!(f, "{}: {err}", path.display()),
        }
    }
}

impl std::error::Error for FixfmdError {}

/// Set mtime to the date embedded in a standard name.
///
/// atime is left untouched (phtools set it to the current time).
pub fn fixfmd_one(path: &Path, no_run: bool) -> Result<FixfmdOutcome, FixfmdError> {
    if !path.is_file() {
        return Err(FixfmdError::NotAFile(path.to_path_buf()));
    }
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .ok_or_else(|| FixfmdError::NotStandard(path.to_path_buf()))?;
    let parsed =
        ParsedName::parse(stem).ok_or_else(|| FixfmdError::NotStandard(path.to_path_buf()))?;
    let datetime = parsed
        .datetime()
        .ok_or_else(|| FixfmdError::NotStandard(path.to_path_buf()))?;
    let local = match Local.from_local_datetime(&datetime) {
        LocalResult::Single(value) => value,
        LocalResult::Ambiguous(first, _) => first,
        LocalResult::None => return Err(FixfmdError::InvalidDate(path.to_path_buf())),
    };
    let date = datetime.format("%Y-%m-%d %H:%M:%S").to_string();

    if !no_run {
        let system_time: std::time::SystemTime = local.into();
        fs::OpenOptions::new()
            .write(true)
            .open(path)
            .and_then(|file| file.set_modified(system_time))
            .map_err(|err| FixfmdError::Io(path.to_path_buf(), err))?;
    }

    Ok(FixfmdOutcome {
        source: path.to_path_buf(),
        date,
        no_run,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};
    use tempfile::tempdir;

    fn file(path: &Path, bytes: &[u8]) {
        fs::write(path, bytes).unwrap();
    }

    fn old_mtime(path: &Path) {
        let file = fs::OpenOptions::new().write(true).open(path).unwrap();
        file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_600_000_000))
            .unwrap();
    }

    #[test]
    fn sets_mtime_from_standard_name() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("20010101-010101_ANB file.JPG");
        file(&path, b"x");
        old_mtime(&path);
        let outcome = fixfmd_one(&path, false).unwrap();
        assert_eq!(outcome.date, "2001-01-01 01:01:01");
        let expected = Local
            .with_ymd_and_hms(2001, 1, 1, 1, 1, 1)
            .single()
            .unwrap()
            .into();
        assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), expected);
    }

    #[test]
    fn no_run_leaves_mtime() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("20010101-010101_ANB file.JPG");
        file(&path, b"x");
        old_mtime(&path);
        let before = fs::metadata(&path).unwrap().modified().unwrap();
        fixfmd_one(&path, true).unwrap();
        assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), before);
    }

    #[test]
    fn rejects_nonstandard_name() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("DSC0001.JPG");
        file(&path, b"x");
        assert!(matches!(
            fixfmd_one(&path, false),
            Err(FixfmdError::NotStandard(_))
        ));
    }
}
