//! `rename` command: convert files to the standard ftng name.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::contract::author::AuthorError;
use crate::contract::dates::{self, DateSource};
use crate::contract::name::ParsedName;

/// Outcome for one rename operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameOutcome {
    /// Input path.
    pub source: PathBuf,
    /// Resulting path (or planned path in dry-run).
    pub target: PathBuf,
    /// Whether the target differs from the source.
    pub changed: bool,
    /// Date source used for a non-standard name.
    pub date_source: Option<&'static str>,
    /// Whether the date/time came from an already-standard filename.
    pub kept_name_date: bool,
}

/// Errors produced by rename.
#[derive(Debug)]
pub enum RenameError {
    /// Invalid author nickname.
    InvalidAuthor(AuthorError),
    /// A name has no usable date.
    NoDate(PathBuf),
    /// Target already exists and `--force` was not set.
    TargetExists(PathBuf),
    /// Source is not a file.
    NotAFile(PathBuf),
    /// Source has no filename or extension.
    MissingName(PathBuf),
    /// Filesystem failure.
    Io(std::io::Error),
}

impl fmt::Display for RenameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidAuthor(err) => write!(f, "{err}"),
            Self::NoDate(path) => write!(f, "{}: no date-time found", path.display()),
            Self::TargetExists(path) => {
                write!(f, "{}: target already exists (use --force)", path.display())
            }
            Self::NotAFile(path) => write!(f, "{}: not a file", path.display()),
            Self::MissingName(path) => write!(f, "{}: missing filename", path.display()),
            Self::Io(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for RenameError {}

impl From<std::io::Error> for RenameError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

/// Rename one file to the standard name.
pub fn rename_one(
    path: &Path,
    author: &str,
    dry_run: bool,
    force: bool,
) -> Result<RenameOutcome, RenameError> {
    if !path.is_file() {
        return Err(RenameError::NotAFile(path.to_path_buf()));
    }
    let _file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| RenameError::MissingName(path.to_path_buf()))?;
    let extension = path.extension().and_then(|ext| ext.to_str());
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .ok_or_else(|| RenameError::MissingName(path.to_path_buf()))?;

    let parsed = ParsedName::parse(stem);
    let standard_like = parsed
        .as_ref()
        .filter(|name| name.datetime().is_some() && name.author.is_some());
    let (date_time, date_source, original) = if let Some(name) = standard_like {
        (
            name.datetime().expect("checked above"),
            None,
            name.original.clone(),
        )
    } else {
        let report = crate::read_metadata(path);
        let source = dates::resolve(&report)
            .or_else(|| file_modify_date(path))
            .ok_or_else(|| RenameError::NoDate(path.to_path_buf()))?;
        (source.value, Some(source.tag), stem.to_string())
    };

    let id = parsed.as_ref().and_then(|name| name.id.clone());
    let flags = parsed.as_ref().and_then(|name| name.flags.clone());
    let standard = ParsedName {
        date: Some(date_time.date()),
        time: Some(date_time.time()),
        year: None,
        author: Some(author.to_string()),
        id,
        flags,
        original,
    };
    let new_stem = standard
        .format_standard()
        .map_err(RenameError::InvalidAuthor)?;
    let target = match extension {
        Some(extension) => path.with_file_name(format!("{new_stem}.{extension}")),
        None => path.with_file_name(new_stem),
    };
    let changed = target != path;
    if target != path && target.exists() && !force {
        return Err(RenameError::TargetExists(target));
    }
    if changed && !dry_run {
        if target.exists() {
            fs::remove_file(&target)?;
        }
        fs::rename(path, &target)?;
    }
    let kept_name_date = standard_like.is_some();
    Ok(RenameOutcome {
        source: path.to_path_buf(),
        target,
        changed,
        date_source,
        kept_name_date,
    })
}

fn file_modify_date(path: &Path) -> Option<DateSource> {
    let modified = fs::metadata(path).ok()?.modified().ok()?;
    let value = chrono::DateTime::<chrono::Local>::from(modified).naive_local();
    Some(DateSource {
        tag: "FileModifyDate",
        value,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::OpenOptions;
    use std::time::{Duration, SystemTime};
    use tempfile::tempdir;

    fn empty_file(path: &Path) {
        fs::write(path, b"").unwrap();
    }

    fn set_mtime(path: &Path, unix: u64) {
        let file = OpenOptions::new().write(true).open(path).unwrap();
        file.set_times(
            fs::FileTimes::new().set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(unix)),
        )
        .unwrap();
    }

    #[test]
    fn changes_author_without_touching_date() {
        let dir = tempdir().unwrap();
        let source = dir.path().join("20130108-124145_OLD DSC03455.JPG");
        empty_file(&source);
        let outcome = rename_one(&source, "anb", false, false).unwrap();
        assert!(outcome.changed);
        assert_eq!(
            outcome.target.file_name().unwrap().to_str().unwrap(),
            "20130108-124145_ANB DSC03455.JPG"
        );
        assert!(outcome.target.exists());
        assert!(!source.exists());
    }

    #[test]
    fn dry_run_does_not_touch_disk() {
        let dir = tempdir().unwrap();
        let source = dir.path().join("DSC0001.JPG");
        empty_file(&source);
        set_mtime(&source, 1_704_067_200);
        let outcome = rename_one(&source, "ANB", true, false).unwrap();
        assert!(outcome.changed);
        assert!(!outcome.target.exists());
        assert!(source.exists());
    }

    #[test]
    fn refuses_to_overwrite_target() {
        let dir = tempdir().unwrap();
        let source = dir.path().join("DSC0001.JPG");
        empty_file(&source);
        set_mtime(&source, 1_704_067_200);
        let outcome = rename_one(&source, "ANB", true, false).unwrap();
        empty_file(&outcome.target);
        assert!(rename_one(&source, "ANB", false, false).is_err());
    }
}
