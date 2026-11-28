//! `fixdto` command: write DateTimeOriginal from the standard file name.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::contract::name::ParsedName;

/// Result of fixing one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixdtoOutcome {
    /// Input path.
    pub source: PathBuf,
    /// Date written, formatted as `YYYY:MM:DD HH:MM:SS`.
    pub date: String,
    /// Whether CreateDate was present and also updated.
    pub wrote_create_date: bool,
    /// Whether the write was skipped because of `--no-run`.
    pub no_run: bool,
}

/// Errors produced by `fixdto`.
#[derive(Debug)]
pub enum FixdtoError {
    /// Source is not a regular file.
    NotAFile(PathBuf),
    /// The file name does not contain a full standard date-time.
    NotStandard(PathBuf),
    /// Metadata reading failed.
    Read(PathBuf, String),
    /// Metadata writing failed.
    Write(PathBuf, String),
}

impl fmt::Display for FixdtoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAFile(path) => write!(f, "{}: not a file", path.display()),
            Self::NotStandard(path) => {
                write!(f, "{}: wrong date-time-in-the-name", path.display())
            }
            Self::Read(path, err) => write!(f, "{}: metadata read failed: {err}", path.display()),
            Self::Write(path, err) => write!(f, "{}: metadata write failed: {err}", path.display()),
        }
    }
}

impl std::error::Error for FixdtoError {}

/// Read the standard date from the basename and write `DateTimeOriginal`.
///
/// `CreateDate` is updated only when it already exists; a missing CreateDate
/// is not inserted.
pub fn fixdto_one(path: &Path, no_run: bool) -> Result<FixdtoOutcome, FixdtoError> {
    if !path.is_file() {
        return Err(FixdtoError::NotAFile(path.to_path_buf()));
    }
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .ok_or_else(|| FixdtoError::NotStandard(path.to_path_buf()))?;
    let parsed =
        ParsedName::parse(stem).ok_or_else(|| FixdtoError::NotStandard(path.to_path_buf()))?;
    let datetime = parsed
        .datetime()
        .ok_or_else(|| FixdtoError::NotStandard(path.to_path_buf()))?;
    let date = datetime.format("%Y:%m:%d %H:%M:%S").to_string();

    let report = crate::read_metadata(path);
    if let Some(err) = report.error {
        return Err(FixdtoError::Read(path.to_path_buf(), err));
    }
    let wrote_create_date = has_exif_create_date(&report);

    if !no_run {
        let mut updates = vec![("DateTimeOriginal".to_string(), date.clone())];
        if wrote_create_date {
            updates.push(("CreateDate".to_string(), date.clone()));
        }
        etng_core::write::write(path, &updates)
            .map_err(|err| FixdtoError::Write(path.to_path_buf(), err))?;
    }

    Ok(FixdtoOutcome {
        source: path.to_path_buf(),
        date,
        wrote_create_date,
        no_run,
    })
}

fn has_exif_create_date(report: &etng_core::FileReport) -> bool {
    report.tags.iter().any(|tag| {
        tag.name == "CreateDate"
            && (tag.group1 == "ExifIFD" || tag.group0 == "EXIF" || tag.group1 == "IFD0")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use etng_core::{FileReport, Tag, Value};
    use std::fs;

    #[test]
    fn requires_full_standard_datetime() {
        assert!(
            ParsedName::parse("20130103-103254_ANB DSC03313")
                .and_then(|name| name.datetime())
                .is_some()
        );
        assert!(ParsedName::parse("DSC03313").is_none());
    }

    fn tiny_tiff(dto: &str, create: Option<&str>) -> Vec<u8> {
        let count = if create.is_some() { 2 } else { 1 };
        let exif_ifd = 26usize;
        let values = exif_ifd + 2 + count * 12 + 4;
        let mut data = vec![0u8; values + count * 20];
        data[0..4].copy_from_slice(b"II*\0");
        data[4..8].copy_from_slice(&8u32.to_le_bytes());
        data[8..10].copy_from_slice(&1u16.to_le_bytes());
        data[10..12].copy_from_slice(&0x8769u16.to_le_bytes());
        data[12..14].copy_from_slice(&4u16.to_le_bytes());
        data[14..18].copy_from_slice(&1u32.to_le_bytes());
        data[18..22].copy_from_slice(&(exif_ifd as u32).to_le_bytes());
        data[22..26].copy_from_slice(&0u32.to_le_bytes());

        data[exif_ifd..exif_ifd + 2].copy_from_slice(&(count as u16).to_le_bytes());
        let mut at = exif_ifd + 2;
        for (index, (tag, value)) in [(0x9003u16, dto), (0x9004u16, create.unwrap_or(dto))]
            .iter()
            .take(count)
            .enumerate()
        {
            data[at..at + 2].copy_from_slice(&tag.to_le_bytes());
            data[at + 2..at + 4].copy_from_slice(&2u16.to_le_bytes());
            data[at + 4..at + 8].copy_from_slice(&20u32.to_le_bytes());
            data[at + 8..at + 12].copy_from_slice(&((values + index * 20) as u32).to_le_bytes());
            let start = values + index * 20;
            data[start..start + 19].copy_from_slice(value.as_bytes());
            at += 12;
        }
        data[at..at + 4].copy_from_slice(&0u32.to_le_bytes());
        for index in 0..count {
            let start = values + index * 20;
            data[start + 19] = 0;
        }
        data
    }

    #[test]
    fn writes_dto_and_existing_create_date() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("20200102-030405_ANB sample.tif");
        fs::write(
            &path,
            tiny_tiff("2020:01:01 00:00:00", Some("2020:01:01 00:00:00")),
        )
        .unwrap();
        let outcome = fixdto_one(&path, false).unwrap();
        assert_eq!(outcome.date, "2020:01:02 03:04:05");
        assert!(outcome.wrote_create_date);
        let report = crate::read_metadata(&path);
        for name in ["DateTimeOriginal", "CreateDate"] {
            let tag = report.tags.iter().find(|tag| tag.name == name).unwrap();
            assert_eq!(tag.value.display(), "2020:01:02 03:04:05");
        }
    }

    #[test]
    fn does_not_insert_missing_create_date() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("20200102-030405_ANB sample.tif");
        fs::write(&path, tiny_tiff("2020:01:01 00:00:00", None)).unwrap();
        let outcome = fixdto_one(&path, false).unwrap();
        assert!(!outcome.wrote_create_date);
        let report = crate::read_metadata(&path);
        assert!(!report.tags.iter().any(|tag| tag.name == "CreateDate"));
        let tag = report
            .tags
            .iter()
            .find(|tag| tag.name == "DateTimeOriginal")
            .unwrap();
        assert_eq!(tag.value.display(), "2020:01:02 03:04:05");
    }

    #[test]
    fn detects_create_date_only_in_exif() {
        let mut report = FileReport::default();
        report.push(Tag::new(
            "XMP",
            "XMP-xmp",
            "CreateDate",
            Value::Str("2020:01:01 00:00:00".to_string()),
        ));
        assert!(!has_exif_create_date(&report));
        report.push(Tag::new(
            "EXIF",
            "ExifIFD",
            "CreateDate",
            Value::Str("2020:01:01 00:00:00".to_string()),
        ));
        assert!(has_exif_create_date(&report));
    }
}
