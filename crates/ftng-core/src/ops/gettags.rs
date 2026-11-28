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
                    render_tag(&mut out, name, tag);
                } else if let Some(value) = derived_gps(name, report) {
                    writeln!(out, "  {:<27} {:<10} {value}", name, "(String)").unwrap();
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

fn render_tag(out: &mut String, name: &str, tag: &Tag) {
    let value = tag_value(tag);
    if value.is_empty() {
        writeln!(
            out,
            "  {:<27} {:<10} EMPTY",
            name,
            format!("({})", class_name(name, &tag.value))
        )
        .unwrap();
    } else {
        writeln!(
            out,
            "  {:<27} {:<10} {}",
            name,
            format!("({})", class_name(tag.name, &tag.value)),
            value
        )
        .unwrap();
    }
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

/// Fill phtools' GPS group from the QuickTime composite when individual GPS
/// tags are not exposed by the native parser.
fn derived_gps(name: &str, report: &FileReport) -> Option<String> {
    if !matches!(
        name,
        "GPSPosition"
            | "GPSLatitude"
            | "GPSLatitudeRef"
            | "GPSLongitude"
            | "GPSLongitudeRef"
            | "GPSAltitude"
            | "GPSAltitudeRef"
    ) {
        return None;
    }
    let find = |tag_name: &str| {
        report
            .tags
            .iter()
            .find(|tag| tag.name == tag_name)
            .map(tag_value)
    };
    let coordinates = find("GPSCoordinates");
    let parts: Vec<&str> = coordinates
        .as_deref()
        .map(|value| value.splitn(3, ',').map(str::trim).collect())
        .unwrap_or_default();
    let lat = find("GPSLatitude").or_else(|| parts.first().map(|value| (*value).to_string()));
    let lon = find("GPSLongitude").or_else(|| parts.get(1).map(|value| (*value).to_string()));
    let altitude = find("GPSAltitude").or_else(|| parts.get(2).map(|value| (*value).to_string()));
    match name {
        "GPSPosition" => match (lat, lon) {
            (Some(lat), Some(lon)) => Some(format!("{lat}, {lon}")),
            _ => coordinates,
        },
        "GPSLatitude" => lat,
        "GPSLongitude" => lon,
        "GPSAltitude" => altitude,
        "GPSLatitudeRef" => lat.and_then(|value| coordinate_ref(&value, "North", "South")),
        "GPSLongitudeRef" => lon.and_then(|value| coordinate_ref(&value, "East", "West")),
        "GPSAltitudeRef" => altitude.and_then(|value| {
            if value.contains("Below Sea Level") {
                Some("Below Sea Level".to_string())
            } else if value.contains("Above Sea Level") {
                Some("Above Sea Level".to_string())
            } else {
                None
            }
        }),
        _ => None,
    }
}

fn coordinate_ref(value: &str, positive: &str, negative: &str) -> Option<String> {
    let last = value.split_whitespace().last()?;
    let (positive_initial, negative_initial) = match positive {
        "North" => ("N", "S"),
        "East" => ("E", "W"),
        _ => return None,
    };
    if last.eq_ignore_ascii_case(positive) || last.eq_ignore_ascii_case(positive_initial) {
        Some(positive.to_string())
    } else if last.eq_ignore_ascii_case(negative) || last.eq_ignore_ascii_case(negative_initial) {
        Some(negative.to_string())
    } else {
        None
    }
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
    fn gps_coordinates_fill_default_gps_group() {
        let mut report = FileReport::default();
        report.push(Tag::new(
            "QuickTime",
            "Keys",
            "GPSCoordinates",
            Value::Str(
                "55 deg 57' 53.64\" N, 37 deg 23' 54.24\" E, 189.216 m Above Sea Level".to_string(),
            ),
        ));
        let text = render_report(Path::new("clip.mov"), &report, false);
        assert!(text.contains("GPSPosition"));
        assert!(text.contains("55 deg 57' 53.64\" N"));
        assert!(text.contains("189.216 m Above Sea Level"));
        assert!(text.contains("GPSAltitudeRef"));
        assert!(!text.contains("GPSPosition                 NIL"));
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
