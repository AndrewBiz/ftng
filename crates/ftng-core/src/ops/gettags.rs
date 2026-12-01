//! `gettags` command: render the phtools-style tag report.

use std::fmt;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use etng_core::{FileReport, Tag, Value};

/// Selected phtools tag groups and their ExifTool tag names.
const GROUPS: &[(&str, &[&str])] = &[
    ("City", &["City", "LocationShownCity"]),
    ("CodedCharacterSet", &["CodedCharacterSet"]),
    ("Collections", &["CollectionName", "CollectionURI"]),
    ("Copyright", &["Copyright", "CopyrightNotice", "Rights"]),
    ("CountryCode", &["LocationShownCountryCode"]),
    (
        "Country",
        &[
            "Country-PrimaryLocationName",
            "Country",
            "LocationShownCountryName",
        ],
    ),
    (
        "CreateDate",
        &[
            "CreateDate",
            "CreationDate",
            "SubSecTimeDigitized",
            "DigitalCreationDate",
            "DigitalCreationTime",
        ],
    ),
    ("Creator", &["Artist", "By-line", "Creator"]),
    (
        "DateTimeOriginal",
        &[
            "DateTimeOriginal",
            "SubSecTimeOriginal",
            "DateCreated",
            "TimeCreated",
        ],
    ),
    (
        "GpsCreated",
        &[
            "GPSPosition",
            "GPSLatitude",
            "GPSLatitudeRef",
            "GPSLongitude",
            "GPSLongitudeRef",
            "GPSAltitude",
            "GPSAltitudeRef",
        ],
    ),
    ("ImageUniqueId", &["ImageUniqueID"]),
    ("Keywords", &["Keywords", "Subject"]),
    (
        "Location",
        &["Sub-location", "Location", "LocationShownSublocation"],
    ),
    ("ModifyDate", &["ModifyDate"]),
    (
        "State",
        &["Province-State", "State", "LocationShownProvinceState"],
    ),
    ("WorldRegion", &["LocationShownWorldRegion"]),
];

/// Errors produced by `gettags`.
#[derive(Debug)]
pub enum GetTagsError {
    /// Source is not a regular file.
    NotAFile(PathBuf),
    /// Metadata reading failed.
    Read(PathBuf, String),
}

impl fmt::Display for GetTagsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAFile(path) => write!(f, "{}: not a file", path.display()),
            Self::Read(path, err) => write!(f, "{}: metadata read failed: {err}", path.display()),
        }
    }
}

impl std::error::Error for GetTagsError {}

/// Render the tag report for one file.
pub fn render(path: &Path, full_dump: bool) -> Result<String, GetTagsError> {
    if !path.is_file() {
        return Err(GetTagsError::NotAFile(path.to_path_buf()));
    }
    let report = crate::read_metadata(path);
    if let Some(err) = report.error {
        return Err(GetTagsError::Read(path.to_path_buf(), err));
    }
    Ok(render_report(path, &report, full_dump))
}

fn render_report(path: &Path, report: &FileReport, full_dump: bool) -> String {
    let mut out = String::new();
    writeln!(out, "******** FILE {} ********", path.display()).unwrap();
    if full_dump {
        render_full(&mut out, report);
    } else {
        let file_modify = if report.system.file_modify_date.is_empty() {
            "NIL"
        } else {
            &report.system.file_modify_date
        };
        writeln!(out, "{:<29} {}", "FileModifyDate", file_modify).unwrap();
        for (group, names) in GROUPS {
            writeln!(out, "{group}").unwrap();
            for name in *names {
                if let Some(tag) = report.tags.iter().find(|tag| tag.name == *name) {
                    render_tag(&mut out, name, tag, report);
                } else {
                    writeln!(out, "  {:<27} NIL", name).unwrap();
                }
            }
        }
    }
    out
}

fn render_full(out: &mut String, report: &FileReport) {
    let mut seen = std::collections::HashSet::new();
    let system = [
        (
            "ExifToolVersion",
            etng_core::compat::REPORTED_EXIFTOOL_VERSION.to_string(),
        ),
        ("FileName", report.system.file_name.clone()),
        ("Directory", report.system.directory.clone()),
        ("FileSize", report.system.file_size.to_string()),
        ("FileModifyDate", report.system.file_modify_date.clone()),
        ("FileAccessDate", report.system.file_access_date.clone()),
        (
            "FileInodeChangeDate",
            report.system.file_inode_change_date.clone(),
        ),
        ("FilePermissions", report.system.file_permissions.clone()),
        ("FileType", report.system.file_type.clone()),
        (
            "FileTypeExtension",
            report.system.file_type_extension.clone(),
        ),
        ("MIMEType", report.system.mime_type.clone()),
    ];
    for (name, value) in system {
        seen.insert(name);
        let class = if name == "FileSize" {
            "Integer"
        } else if is_date_tag(name) {
            "DateTime"
        } else {
            "String"
        };
        writeln!(out, "{:<29} {:<10} {}", name, format!("({class})"), value).unwrap();
    }
    for tag in &report.tags {
        if !seen.insert(tag.name) {
            continue;
        }
        let value = tag_value(tag);
        writeln!(
            out,
            "{:<29} {:<10} {}",
            tag.name,
            format!("({})", class_name(tag.name, &tag.value)),
            value
        )
        .unwrap();
    }
}

fn render_tag(out: &mut String, name: &str, tag: &Tag, report: &FileReport) {
    let (value, class) = phtools_value(name, report)
        .map(|value| {
            let class = if name == "DateCreated" {
                "DateTime"
            } else {
                "String"
            };
            (value, class)
        })
        .unwrap_or_else(|| (tag_value(tag), class_name(tag.name, &tag.value)));
    if value.is_empty() {
        writeln!(out, "  {:<27} {:<10} EMPTY", name, format!("({class})")).unwrap();
    } else {
        writeln!(out, "  {:<27} {:<10} {}", name, format!("({class})"), value).unwrap();
    }
}

/// phtools/MiniExiftool-style GPS and composite date rendering.
fn phtools_value(name: &str, report: &FileReport) -> Option<String> {
    let find = |tag_name: &str| {
        report
            .tags
            .iter()
            .find(|tag| tag.name == tag_name)
            .map(tag_value)
    };
    match name {
        "GPSPosition" => {
            let lat = gps_coordinate("GPSLatitude", "GPSLatitudeRef", 'N', 'S', report)?;
            let lon = gps_coordinate("GPSLongitude", "GPSLongitudeRef", 'E', 'W', report)?;
            Some(format!("{lat}, {lon}"))
        }
        "GPSLatitude" => gps_coordinate("GPSLatitude", "GPSLatitudeRef", 'N', 'S', report),
        "GPSLongitude" => gps_coordinate("GPSLongitude", "GPSLongitudeRef", 'E', 'W', report),
        "GPSAltitude" => {
            let tag = report.tags.iter().find(|tag| tag.name == "GPSAltitude")?;
            let number = match tag.value {
                Value::Float(value) => value,
                Value::Rational { num, den } if den != 0 => num as f64 / den as f64,
                Value::Int(value) => value as f64,
                _ => tag_value(tag).split_whitespace().next()?.parse().ok()?,
            };
            let direction = find("GPSAltitudeRef")
                .map(|value| {
                    if value.contains("Below") {
                        "Below Sea Level".to_string()
                    } else if value.contains("Above") {
                        "Above Sea Level".to_string()
                    } else {
                        value
                    }
                })
                .or_else(|| {
                    let raw = tag_value(tag);
                    if raw.contains("Below Sea Level") {
                        Some("Below Sea Level".to_string())
                    } else if raw.contains("Above Sea Level") {
                        Some("Above Sea Level".to_string())
                    } else {
                        None
                    }
                });
            let suffix = direction
                .map(|value| format!(" {value}"))
                .unwrap_or_default();
            let truncated = (number.abs() * 10.0).trunc() / 10.0;
            let value = if truncated.fract() == 0.0 {
                format!("{truncated:.0} m")
            } else {
                format!("{truncated:.1} m")
            };
            Some(format!("{value}{suffix}"))
        }
        "GPSAltitudeRef" => find("GPSAltitudeRef"),
        "TimeCreated" => find("TimeCreated"),
        "DateCreated" => {
            let date = find("DateCreated")?;
            if date.contains(' ') || date.contains('T') {
                return Some(date);
            }
            let Some(time) = find("TimeCreated") else {
                return Some(date);
            };
            Some(format!("{date} {}", time.trim_end_matches('Z')))
        }
        _ => None,
    }
}

fn gps_coordinate(
    tag_name: &str,
    ref_name: &str,
    positive: char,
    negative: char,
    report: &FileReport,
) -> Option<String> {
    let find = |name: &str| {
        report
            .tags
            .iter()
            .find(|tag| tag.name == name)
            .map(tag_value)
    };
    let raw = find(tag_name)?;
    let normalized = raw.replace("deg", " ").replace(['\'', '"'], " ");
    let mut values = normalized
        .split_whitespace()
        .filter_map(|part| part.parse::<f64>().ok());
    let degrees = values.next()?;
    let minutes = values.next()?;
    let seconds = values.next()?;
    let reference = find(ref_name)
        .and_then(|value| value.chars().next())
        .filter(|value| value.is_ascii_alphabetic())
        .unwrap_or_else(|| {
            raw.chars()
                .last()
                .filter(|value| value.is_ascii_alphabetic())
                .unwrap_or(positive)
        });
    let reference = if reference.eq_ignore_ascii_case(&positive) {
        positive
    } else if reference.eq_ignore_ascii_case(&negative) {
        negative
    } else {
        positive
    };
    Some(format!(
        "{degrees:.0} {minutes:.0} {seconds:.4} {reference}"
    ))
}

fn tag_value(tag: &Tag) -> String {
    if let Some(value) = tag.print.as_deref().filter(|value| !value.is_empty())
        && !value.starts_with("(Binary data ")
    {
        return value.to_string();
    }
    if let Value::Bytes(bytes) = &tag.value
        && let Ok(value) = std::str::from_utf8(bytes)
        && !value.chars().any(|ch| ch.is_control() && ch != '\t')
    {
        return value.to_string();
    }
    tag.value.display()
}

fn class_name(name: &str, value: &Value) -> &'static str {
    if is_date_tag(name) && matches!(value, Value::Str(_)) {
        return "DateTime";
    }
    match value {
        Value::Str(_) | Value::Bytes(_) => "String",
        Value::Int(_) => "Integer",
        Value::Float(_) => "Float",
        Value::Rational { .. } => "Rational",
        Value::Array(_) => "Array",
    }
}

fn is_date_tag(name: &str) -> bool {
    matches!(
        name,
        "FileModifyDate"
            | "FileAccessDate"
            | "FileInodeChangeDate"
            | "DateTimeOriginal"
            | "CreateDate"
            | "CreationDate"
            | "ModifyDate"
            | "DateCreated"
            | "TimeCreated"
            | "DigitalCreationDate"
            | "DigitalCreationTime"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use etng_core::{FileReport, Tag, Value};

    fn report() -> FileReport {
        let mut report = FileReport::default();
        report.system.file_modify_date = "2024:05:06 07:08:09+03:00".to_string();
        report.push(Tag::new(
            "EXIF",
            "ExifIFD",
            "DateTimeOriginal",
            Value::Str("2024:05:06 07:08:09".to_string()),
        ));
        report.push(Tag::new(
            "IPTC",
            "IPTC",
            "Keywords",
            Value::Str("test".to_string()),
        ));
        report
    }

    #[test]
    fn default_report_has_phtools_sections_and_nil() {
        let text = render_report(Path::new("photo.jpg"), &report(), false);
        assert!(text.starts_with("******** FILE photo.jpg ********"));
        assert!(text.contains("FileModifyDate"));
        assert!(text.contains("DateTimeOriginal"));
        assert!(text.contains("2024:05:06 07:08:09"));
        assert!(text.contains("  City                        NIL"));
        assert!(text.contains("Keywords"));
    }

    #[test]
    fn creation_date_is_rendered_in_default_report() {
        let mut report = report();
        report.push(Tag::new(
            "Keys",
            "Keys",
            "CreationDate",
            Value::Str("2016:12:06 20:41:46+03:00".to_string()),
        ));
        let text = render_report(Path::new("clip.mov"), &report, false);
        assert!(text.contains("  CreationDate"), "{text}");
        assert!(text.contains("2016:12:06 20:41:46+03:00"), "{text}");
        assert!(text.contains("(DateTime)"), "{text}");
    }

    #[test]
    fn missing_creation_date_is_nil() {
        let text = render_report(Path::new("photo.jpg"), &report(), false);
        assert!(
            text.contains("  CreationDate                NIL"),
            "missing CreationDate NIL:\n{text}"
        );
    }

    #[test]
    fn full_dump_has_system_fields_and_exif_version() {
        let text = render_report(Path::new("photo.jpg"), &report(), true);
        for name in [
            "ExifToolVersion",
            "FileSize",
            "FileModifyDate",
            "FileType",
            "MIMEType",
        ] {
            assert!(text.contains(name), "missing {name}");
        }
        assert!(text.contains("DateTimeOriginal"));
    }

    #[test]
    fn mov_gps_tags_are_rendered() {
        let mut report = FileReport::default();
        for (name, value) in [
            ("GPSPosition", "55 deg 57' 53.64\" N, 37 deg 23' 54.24\" E"),
            ("GPSLatitude", "55 deg 57' 53.64\" N"),
            ("GPSLongitude", "37 deg 23' 54.24\" E"),
            ("GPSAltitude", "189.216 m Above Sea Level"),
            ("GPSAltitudeRef", "Above Sea Level"),
        ] {
            report.push(Tag::new("GPS", "GPS", name, Value::Str(value.to_string())));
        }
        let text = render_report(Path::new("clip.mov"), &report, false);
        assert!(text.contains("GPSPosition"));
        assert!(text.contains("55 57 53.6400 N"));
        assert!(text.contains("37 23 54.2400 E"));
        assert!(text.contains("189.2 m Above Sea Level"));
        assert!(text.contains("(String)   189.2 m Above Sea Level"));
        assert!(text.contains("GPSAltitudeRef"));
        assert!(!text.contains("GPSPosition                 NIL"));
    }

    #[test]
    fn gps_altitude_truncates_like_phtools() {
        let mut report = FileReport::default();
        report.push(Tag::new("GPS", "GPS", "GPSAltitude", Value::Float(12.178)));
        report.push(Tag::new(
            "GPS",
            "GPS",
            "GPSAltitudeRef",
            Value::Str("Above Sea Level".to_string()),
        ));
        let text = render_report(Path::new("photo.jpg"), &report, false);
        assert!(text.contains("12.1 m Above Sea Level"));
        assert!(!text.contains("12.2 m Above Sea Level"));
    }

    #[test]
    fn date_created_combines_time() {
        let mut report = FileReport::default();
        report.push(Tag::new(
            "IPTC",
            "IPTC",
            "DateCreated",
            Value::Str("2017:11:25".to_string()),
        ));
        report.push(Tag::new(
            "IPTC",
            "IPTC",
            "TimeCreated",
            Value::Str("17:02:15+00:00".to_string()),
        ));
        let text = render_report(Path::new("photo.jpg"), &report, false);
        assert!(text.contains("DateCreated"));
        assert!(text.contains("(DateTime) 2017:11:25 17:02:15+00:00"));
    }

    #[test]
    fn binary_utf8_tag_value_is_decoded() {
        let report = FileReport {
            tags: vec![Tag::new(
                "IPTC",
                "IPTC",
                "Keywords",
                Value::Bytes("Путешествие".as_bytes().to_vec()),
            )],
            ..FileReport::default()
        };
        let text = render_report(Path::new("photo.jpg"), &report, false);
        assert!(text.contains("Путешествие"));
        assert!(!text.contains("Binary data"));
    }

    #[test]
    fn array_values_use_array_class() {
        let mut report = FileReport::default();
        report.push(Tag::new(
            "IPTC",
            "IPTC",
            "Keywords",
            Value::Array(vec![
                Value::Str("night".to_string()),
                Value::Str("city".to_string()),
            ]),
        ));
        let text = render_report(Path::new("photo.jpg"), &report, false);
        assert!(text.contains("Keywords                    (Array)"));
        assert!(text.contains("night, city"));
    }

    #[test]
    fn empty_value_is_reported_as_empty() {
        let mut report = FileReport::default();
        report.push(Tag::new(
            "XMP",
            "XMP-dc",
            "Keywords",
            Value::Str(String::new()),
        ));
        let text = render_report(Path::new("photo.jpg"), &report, false);
        assert!(
            text.lines()
                .any(|line| line.contains("Keywords") && line.contains("EMPTY"))
        );
    }
}
