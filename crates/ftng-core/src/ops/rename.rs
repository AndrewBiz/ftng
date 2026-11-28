//! `rename` command: convert files to/from the standard ftng name.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{Duration, NaiveDateTime};

use crate::contract::author::AuthorError;
use crate::contract::dates::{self, DateSource};
use crate::contract::name::ParsedName;

/// Rename behaviour selected by the CLI.
#[derive(Debug, Clone)]
pub enum RenameMode {
    /// Normal rename to the standard name.
    Standard {
        /// Author nickname.
        author: String,
        /// Force one metadata tag as the date source.
        tag: Option<String>,
    },
    /// Strip the standard prefix (and optional header).
    Clean {
        /// Header to remove from the original part.
        header: Option<String>,
    },
    /// Add seconds to the date embedded in an existing standard name.
    ShiftTime {
        /// Seconds to add; may be negative.
        seconds: i64,
    },
    /// Apply a fixed date-time, optionally shifting it per file.
    Manual {
        /// Date-time for this file.
        datetime: NaiveDateTime,
        /// Author nickname.
        author: String,
        /// Header to prepend to the original part.
        header: Option<String>,
    },
}

/// Outcome for one rename operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameOutcome {
    /// Input path.
    pub source: PathBuf,
    /// Resulting path (or planned path in dry-run).
    pub target: PathBuf,
    /// Whether the target differs from the source.
    pub changed: bool,
    /// Date source used for this operation.
    pub date_source: Option<String>,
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
    /// A requested metadata tag was not found.
    NoTag(PathBuf, String),
    /// Shift/clean/manual requires an existing standard name.
    NotStandard(PathBuf),
    /// Date arithmetic overflow.
    InvalidDate,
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
            Self::NoTag(path, tag) => write!(f, "{}: tag {tag:?} not found", path.display()),
            Self::NotStandard(path) => {
                write!(f, "{}: not a standard name", path.display())
            }
            Self::InvalidDate => f.write_str("date-time out of range"),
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

/// Backwards-compatible wrapper for a basic standard rename.
pub fn rename_one(
    path: &Path,
    author: &str,
    dry_run: bool,
    force: bool,
) -> Result<RenameOutcome, RenameError> {
    rename_with_mode(
        path,
        &RenameMode::Standard {
            author: author.to_string(),
            tag: None,
        },
        dry_run,
        force,
    )
}

/// Rename one file using an explicit mode.
pub fn rename_with_mode(
    path: &Path,
    mode: &RenameMode,
    dry_run: bool,
    force: bool,
) -> Result<RenameOutcome, RenameError> {
    if !path.is_file() {
        return Err(RenameError::NotAFile(path.to_path_buf()));
    }
    let extension = path.extension().and_then(|ext| ext.to_str());
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .ok_or_else(|| RenameError::MissingName(path.to_path_buf()))?;
    let parsed = ParsedName::parse(stem);

    let (target_stem, date_source, kept_name_date) = match mode {
        RenameMode::Clean { header } => {
            let original = parsed
                .as_ref()
                .map(|name| name.original.clone())
                .unwrap_or_else(|| stem.to_string());
            let original = strip_header(&original, header.as_deref());
            (original, None, false)
        }
        RenameMode::ShiftTime { seconds } => {
            let Some(name) = parsed.as_ref() else {
                return Err(RenameError::NotStandard(path.to_path_buf()));
            };
            let Some(datetime) = name.datetime() else {
                return Err(RenameError::NotStandard(path.to_path_buf()));
            };
            let Some(author) = name.author.clone() else {
                return Err(RenameError::NotStandard(path.to_path_buf()));
            };
            let shifted = datetime
                .checked_add_signed(Duration::seconds(*seconds))
                .ok_or(RenameError::InvalidDate)?;
            let standard = standard_name(name, shifted, &author);
            (
                standard
                    .format_standard()
                    .map_err(RenameError::InvalidAuthor)?,
                Some("shift-time".to_string()),
                false,
            )
        }
        RenameMode::Manual {
            datetime,
            author,
            header,
        } => {
            let standard_like = parsed
                .as_ref()
                .filter(|name| name.datetime().is_some() && name.author.is_some());
            if let Some(name) = standard_like {
                (
                    name.format_standard().map_err(RenameError::InvalidAuthor)?,
                    None,
                    true,
                )
            } else {
                let original = parsed
                    .as_ref()
                    .map(|name| name.original.clone())
                    .unwrap_or_else(|| stem.to_string());
                let original = match header.as_deref().filter(|header| !header.is_empty()) {
                    Some(header) => format!("{header}{original}"),
                    None => original,
                };
                let standard = ParsedName {
                    date: Some(datetime.date()),
                    time: Some(datetime.time()),
                    year: None,
                    author: Some(author.clone()),
                    id: parsed.as_ref().and_then(|name| name.id.clone()),
                    flags: parsed.as_ref().and_then(|name| name.flags.clone()),
                    original,
                };
                (
                    standard
                        .format_standard()
                        .map_err(RenameError::InvalidAuthor)?,
                    Some("manual".to_string()),
                    false,
                )
            }
        }
        RenameMode::Standard { author, tag } => {
            let standard_like = parsed
                .as_ref()
                .filter(|name| name.datetime().is_some() && name.author.is_some());
            let (datetime, original, source, kept) = if let Some(tag) = tag {
                let report = crate::read_metadata(path);
                let source = dates::resolve_tag(&report, tag).or_else(|| {
                    (tag.eq_ignore_ascii_case("FileModifyDate"))
                        .then(|| file_modify_date(path))
                        .flatten()
                });
                let source =
                    source.ok_or_else(|| RenameError::NoTag(path.to_path_buf(), tag.clone()))?;
                let original = standard_like
                    .map(|name| name.original.clone())
                    .unwrap_or_else(|| stem.to_string());
                (source.value, original, Some(source.tag), false)
            } else if let Some(name) = standard_like {
                (
                    name.datetime().expect("checked above"),
                    name.original.clone(),
                    None,
                    true,
                )
            } else {
                let report = crate::read_metadata(path);
                let source = dates::resolve(&report)
                    .or_else(|| file_modify_date(path))
                    .ok_or_else(|| RenameError::NoDate(path.to_path_buf()))?;
                (source.value, stem.to_string(), Some(source.tag), false)
            };
            let standard = ParsedName {
                date: Some(datetime.date()),
                time: Some(datetime.time()),
                year: None,
                author: Some(author.clone()),
                id: parsed.as_ref().and_then(|name| name.id.clone()),
                flags: parsed.as_ref().and_then(|name| name.flags.clone()),
                original,
            };
            (
                standard
                    .format_standard()
                    .map_err(RenameError::InvalidAuthor)?,
                source,
                kept,
            )
        }
    };

    let target = match extension {
        Some(extension) => path.with_file_name(format!("{target_stem}.{extension}")),
        None => path.with_file_name(target_stem),
    };
    let changed = target != path;
    if changed && target.exists() && !force {
        return Err(RenameError::TargetExists(target));
    }
    if changed && !dry_run {
        if target.exists() {
            fs::remove_file(&target)?;
        }
        fs::rename(path, &target)?;
    }
    Ok(RenameOutcome {
        source: path.to_path_buf(),
        target,
        changed,
        date_source,
        kept_name_date,
    })
}

fn standard_name(name: &ParsedName, datetime: NaiveDateTime, author: &str) -> ParsedName {
    ParsedName {
        date: Some(datetime.date()),
        time: Some(datetime.time()),
        year: None,
        author: Some(author.to_string()),
        id: name.id.clone(),
        flags: name.flags.clone(),
        original: name.original.clone(),
    }
}

fn strip_header(original: &str, header: Option<&str>) -> String {
    match header.filter(|header| !header.is_empty()) {
        Some(header) => original
            .strip_prefix(header)
            .unwrap_or(original)
            .to_string(),
        None => original.to_string(),
    }
}

fn file_modify_date(path: &Path) -> Option<DateSource> {
    let modified = fs::metadata(path).ok()?.modified().ok()?;
    let value = chrono::DateTime::<chrono::Local>::from(modified).naive_local();
    Some(DateSource {
        tag: "FileModifyDate".to_string(),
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

    #[test]
    fn cleans_standard_name_and_header() {
        let dir = tempdir().unwrap();
        let source = dir.path().join("20130108-124145_ANB EVT DSC03455.JPG");
        empty_file(&source);
        let outcome = rename_with_mode(
            &source,
            &RenameMode::Clean {
                header: Some("EVT ".to_string()),
            },
            false,
            false,
        )
        .unwrap();
        assert_eq!(
            outcome.target.file_name().unwrap().to_str().unwrap(),
            "DSC03455.JPG"
        );
    }

    #[test]
    fn shifts_standard_time() {
        let dir = tempdir().unwrap();
        let source = dir.path().join("20130108-124145_ANB DSC03455.JPG");
        empty_file(&source);
        let outcome = rename_with_mode(
            &source,
            &RenameMode::ShiftTime { seconds: 60 },
            false,
            false,
        )
        .unwrap();
        assert_eq!(
            outcome.target.file_name().unwrap().to_str().unwrap(),
            "20130108-124245_ANB DSC03455.JPG"
        );
    }

    #[test]
    fn manual_date_and_header() {
        let dir = tempdir().unwrap();
        let source = dir.path().join("DSC03455.JPG");
        empty_file(&source);
        let datetime =
            NaiveDateTime::parse_from_str("2017-10-29 20:48:05", "%Y-%m-%d %H:%M:%S").unwrap();
        let outcome = rename_with_mode(
            &source,
            &RenameMode::Manual {
                datetime,
                author: "ANB".to_string(),
                header: Some("EVT ".to_string()),
            },
            false,
            false,
        )
        .unwrap();
        assert_eq!(
            outcome.target.file_name().unwrap().to_str().unwrap(),
            "20171029-204805_ANB EVT DSC03455.JPG"
        );
    }
}
