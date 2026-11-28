//! Date-source policy shared by rename/fix commands.

use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime};
use etng_core::{FileReport, Tag};

/// A date-time resolved from metadata plus the source label used in diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateSource {
    /// Human-readable source, e.g. `DateTimeOriginal` or `FileModifyDate`.
    pub tag: String,
    /// Parsed local date and time.
    pub value: NaiveDateTime,
}

/// Resolve the creation date using the ftng/phtools priority.
///
/// Order: EXIF DateTimeOriginal, IPTC DateCreated+TimeCreated, XMP DateCreated,
/// EXIF CreateDate, XMP CreateDate, IPTC DigitalCreationDate+Time,
/// Apple Keys:CreationDate, QuickTime CreateDate, FileModifyDate.
pub fn resolve(report: &FileReport) -> Option<DateSource> {
    if let Some(value) = find_named(report, "DateTimeOriginal").and_then(tag_text)
        && let Some(value) = parse_datetime(&value)
    {
        return Some(DateSource {
            tag: "DateTimeOriginal".to_string(),
            value,
        });
    }
    if let Some(value) = combine_ipct_date_time(report, "DateCreated", "TimeCreated") {
        return Some(DateSource {
            tag: "DateCreated".to_string(),
            value,
        });
    }
    if let Some(value) = find_group(report, "XMP", "DateCreated").and_then(tag_text)
        && let Some(value) = parse_datetime(&value)
    {
        return Some(DateSource {
            tag: "DateCreated".to_string(),
            value,
        });
    }
    if let Some(value) = find_named(report, "CreateDate")
        .filter(|tag| tag.group0 == "EXIF" || tag.group1 == "ExifIFD" || tag.group1 == "IFD0")
        .and_then(tag_text)
        && let Some(value) = parse_datetime(&value)
    {
        return Some(DateSource {
            tag: "CreateDate".to_string(),
            value,
        });
    }
    if let Some(value) = find_group(report, "XMP", "CreateDate").and_then(tag_text)
        && let Some(value) = parse_datetime(&value)
    {
        return Some(DateSource {
            tag: "CreateDate".to_string(),
            value,
        });
    }
    if let Some(value) =
        combine_ipct_date_time(report, "DigitalCreationDate", "DigitalCreationTime")
    {
        return Some(DateSource {
            tag: "DigitalCreationDate".to_string(),
            value,
        });
    }
    if let Some(value) = find_group(report, "QuickTime", "CreationDate")
        .filter(|tag| tag.group1 == "Keys")
        .and_then(tag_text)
        && let Some(value) = parse_datetime(&value)
    {
        return Some(DateSource {
            tag: "Keys:CreationDate".to_string(),
            value,
        });
    }
    if let Some(value) = find_group(report, "QuickTime", "CreateDate")
        .filter(|tag| tag.group1 == "QuickTime")
        .and_then(tag_text)
        && let Some(value) = parse_datetime(&value)
    {
        return Some(DateSource {
            tag: "QuickTime:CreateDate".to_string(),
            value,
        });
    }
    find_named(report, "FileModifyDate")
        .and_then(tag_text)
        .and_then(|value| parse_datetime(&value))
        .map(|value| DateSource {
            tag: "FileModifyDate".to_string(),
            value,
        })
}

/// Resolve one explicitly requested tag (phtools `-t TAG`).
pub fn resolve_tag(report: &FileReport, requested: &str) -> Option<DateSource> {
    let (group, name) = match requested.split_once(':') {
        Some((group, name)) => (Some(group), name),
        None => (None, requested),
    };
    let tag_name = name.rsplit(':').next().unwrap_or(name);
    if tag_name == "DateCreated"
        && let Some(value) = combine_ipct_date_time(report, "DateCreated", "TimeCreated")
    {
        return Some(DateSource {
            tag: requested.to_string(),
            value,
        });
    }
    if tag_name == "DigitalCreationDate"
        && let Some(value) =
            combine_ipct_date_time(report, "DigitalCreationDate", "DigitalCreationTime")
    {
        return Some(DateSource {
            tag: requested.to_string(),
            value,
        });
    }
    let tag = if let Some(group) = group {
        report
            .tags
            .iter()
            .find(|tag| tag.name == tag_name && (tag.group0 == group || tag.group1 == group))
    } else {
        find_named(report, tag_name)
    }?;
    let value = parse_datetime(&tag_text(tag)?)?;
    Some(DateSource {
        tag: requested.to_string(),
        value,
    })
}

fn find_named<'a>(report: &'a FileReport, name: &str) -> Option<&'a Tag> {
    report
        .tags
        .iter()
        .find(|tag| tag.group1 == "ExifIFD" && tag.name == name)
        .or_else(|| {
            report
                .tags
                .iter()
                .find(|tag| tag.group0 == "EXIF" && tag.name == name)
        })
        .or_else(|| report.tags.iter().find(|tag| tag.name == name))
}

fn find_group<'a>(report: &'a FileReport, group0: &str, name: &str) -> Option<&'a Tag> {
    report
        .tags
        .iter()
        .find(|tag| tag.group0 == group0 && tag.name == name)
}

fn tag_text(tag: &Tag) -> Option<String> {
    tag.print.clone().or_else(|| Some(tag.value.display()))
}

fn combine_ipct_date_time(report: &FileReport, date: &str, time: &str) -> Option<NaiveDateTime> {
    let date = find_group(report, "IPTC", date).and_then(tag_text)?;
    let time = find_group(report, "IPTC", time).and_then(tag_text)?;
    let date = NaiveDate::parse_from_str(date.trim(), "%Y:%m:%d").ok()?;
    let time = time.trim().get(0..8)?;
    let time = NaiveTime::parse_from_str(time, "%H:%M:%S").ok()?;
    Some(NaiveDateTime::new(date, time))
}

fn parse_datetime(text: &str) -> Option<NaiveDateTime> {
    let text = text.trim();
    for format in [
        "%Y:%m:%d %H:%M:%S%.f%:z",
        "%Y:%m:%d %H:%M:%S%:z",
        "%Y:%m:%d %H:%M:%S%.f%z",
        "%Y:%m:%d %H:%M:%S%z",
        "%Y:%m:%d %H:%M:%S%.f",
        "%Y:%m:%d %H:%M:%S",
        "%Y-%m-%d %H:%M:%S%.f%:z",
        "%Y-%m-%d %H:%M:%S%:z",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dT%H:%M:%S%.f%:z",
        "%Y-%m-%dT%H:%M:%S%:z",
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S",
    ] {
        if let Ok(value) = DateTime::parse_from_str(text, format) {
            return Some(value.naive_local());
        }
        if let Ok(value) = NaiveDateTime::parse_from_str(text, format) {
            return Some(value);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use etng_core::Value;

    fn tag(group0: &'static str, group1: &'static str, name: &'static str, value: &str) -> Tag {
        Tag::new(group0, group1, name, Value::Str(value.to_string()))
    }

    #[test]
    fn prefers_exif_dto() {
        let mut report = FileReport::default();
        report.push(tag(
            "EXIF",
            "ExifIFD",
            "DateTimeOriginal",
            "2013:01:08 12:41:45",
        ));
        report.push(tag("IPTC", "IPTC", "DateCreated", "2002:02:02"));
        assert_eq!(resolve(&report).unwrap().tag, "DateTimeOriginal");
    }

    #[test]
    fn uses_ipct_date_and_time() {
        let mut report = FileReport::default();
        report.push(tag("IPTC", "IPTC", "DateCreated", "2002:02:02"));
        report.push(tag("IPTC", "IPTC", "TimeCreated", "02:02:02+02:00"));
        let source = resolve(&report).unwrap();
        assert_eq!(source.tag, "DateCreated");
        assert_eq!(source.value.to_string(), "2002-02-02 02:02:02");
    }

    #[test]
    fn apple_keys_beat_quicktime() {
        let mut report = FileReport::default();
        report.push(tag(
            "QuickTime",
            "Keys",
            "CreationDate",
            "2021:02:22 17:28:32+03:00",
        ));
        report.push(tag(
            "QuickTime",
            "QuickTime",
            "CreateDate",
            "2021:02:22 14:28:34",
        ));
        let source = resolve(&report).unwrap();
        assert_eq!(source.tag, "Keys:CreationDate");
        assert_eq!(source.value.to_string(), "2021-02-22 17:28:32");
    }

    #[test]
    fn forced_tag_overrides_priority() {
        let mut report = FileReport::default();
        report.push(tag(
            "EXIF",
            "ExifIFD",
            "DateTimeOriginal",
            "2013:01:08 12:41:45",
        ));
        report.push(tag("EXIF", "IFD0", "ModifyDate", "2014:11:14 22:51:14"));
        let source = resolve_tag(&report, "ModifyDate").unwrap();
        assert_eq!(source.tag, "ModifyDate");
        assert_eq!(source.value.to_string(), "2014-11-14 22:51:14");
        assert!(resolve_tag(&report, "XXXDateTime").is_none());
    }

    #[test]
    fn forced_iptc_date_combines_time() {
        let mut report = FileReport::default();
        report.push(tag("IPTC", "IPTC", "DateCreated", "2002:02:02"));
        report.push(tag("IPTC", "IPTC", "TimeCreated", "02:02:02+02:00"));
        let source = resolve_tag(&report, "IPTC:DateCreated").unwrap();
        assert_eq!(source.tag, "IPTC:DateCreated");
        assert_eq!(source.value.to_string(), "2002-02-02 02:02:02");
    }

    #[test]
    fn falls_back_to_file_modify_date() {
        let mut report = FileReport::default();
        report.push(tag(
            "File",
            "System",
            "FileModifyDate",
            "2024:05:06 07:08:09+03:00",
        ));
        let source = resolve(&report).unwrap();
        assert_eq!(source.tag, "FileModifyDate");
        assert_eq!(source.value.to_string(), "2024-05-06 07:08:09");
    }
}
