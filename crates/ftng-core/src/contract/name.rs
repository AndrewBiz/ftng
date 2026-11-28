//! Standard ftng/phtools file-name parsing and formatting.
//!
//! Canonical form: `YYYYmmdd-HHMMSS_AAA ORIGINAL.EXT`.
//! Legacy phtools forms with shorter dates/times and optional `[ID]`/`{FLAGS}`
//! are accepted when parsing; formatting always emits the canonical form.

use std::sync::LazyLock;

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use regex::Regex;

use super::author::{AuthorError, normalize_author};

static FULL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?P<date>\d{8})-(?P<time>\d{4}|\d{6})[-_ ](?P<author>[A-Za-z]{3,6})(?P<rest>.*)$")
        .expect("valid full name regex")
});
static DATE_TIME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?P<date>\d{8})-(?P<time>\d{4}|\d{6})[-_ ](?P<rest>.*)$")
        .expect("valid date-time regex")
});
static DATE_AUTHOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?P<date>\d{8})[-_ ](?P<author>[A-Za-z]{3,6})(?P<rest>.*)$")
        .expect("valid date-author regex")
});
static DATE_ONLY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?P<date>\d{8})[-_ ](?P<rest>.*)$").expect("valid date regex"));
static YEAR_ONLY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?P<year>\d{4})[-_ ](?P<rest>.*)$").expect("valid year regex"));

/// A parsed standard or legacy media name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedName {
    /// Full date from an 8-digit component.
    pub date: Option<NaiveDate>,
    /// Time from a `HHMM` or `HHMMSS` component.
    pub time: Option<NaiveTime>,
    /// Year from a 4-digit legacy component.
    pub year: Option<i32>,
    /// Author nickname, normalized to uppercase ASCII.
    pub author: Option<String>,
    /// Optional phtools `[ID]` payload.
    pub id: Option<String>,
    /// Optional phtools `{FLAGS}` payload.
    pub flags: Option<String>,
    /// Original camera basename, without the standard prefix.
    pub original: String,
}

impl ParsedName {
    /// Parse a basename (without extension).
    ///
    /// Returns `None` for names that do not carry a recognizable date prefix;
    /// callers should then treat the whole basename as the original name.
    pub fn parse(basename: &str) -> Option<Self> {
        if let Some(caps) = FULL.captures(basename) {
            let rest = &caps["rest"];
            if rest.is_empty() || starts_metadata_or_separator(rest) {
                let date = parse_date(&caps["date"])?;
                let time = parse_time(&caps["time"])?;
                let (id, flags, original) = split_tail(rest);
                return Some(Self {
                    date: Some(date),
                    time: Some(time),
                    year: None,
                    author: Some(normalize_author(&caps["author"]).ok()?),
                    id,
                    flags,
                    original,
                });
            }
        }
        if let Some(caps) = DATE_TIME.captures(basename) {
            let date = parse_date(&caps["date"])?;
            let time = parse_time(&caps["time"])?;
            let (id, flags, original) = split_tail(&caps["rest"]);
            return Some(Self {
                date: Some(date),
                time: Some(time),
                year: None,
                author: None,
                id,
                flags,
                original,
            });
        }
        if let Some(caps) = DATE_AUTHOR.captures(basename) {
            let rest = &caps["rest"];
            // A legacy author must be followed by a separator, [ID] or {FLAGS};
            // otherwise `YYYYmmdd_name` is a date-only legacy name.
            if starts_metadata_or_separator(rest) {
                let date = parse_date(&caps["date"])?;
                let (id, flags, original) = split_tail(rest);
                return Some(Self {
                    date: Some(date),
                    time: None,
                    year: None,
                    author: Some(normalize_author(&caps["author"]).ok()?),
                    id,
                    flags,
                    original,
                });
            }
        }
        if let Some(caps) = DATE_ONLY.captures(basename) {
            let date = parse_date(&caps["date"])?;
            let (id, flags, original) = split_tail(&caps["rest"]);
            return Some(Self {
                date: Some(date),
                time: None,
                year: None,
                author: None,
                id,
                flags,
                original,
            });
        }
        if let Some(caps) = YEAR_ONLY.captures(basename) {
            let year = caps["year"].parse::<i32>().ok()?;
            let (id, flags, original) = split_tail(&caps["rest"]);
            return Some(Self {
                date: None,
                time: None,
                year: Some(year),
                author: None,
                id,
                flags,
                original,
            });
        }
        None
    }

    /// Whether this name has all components of the canonical format.
    pub fn is_standard(&self) -> bool {
        self.date.is_some() && self.time.is_some() && self.author.is_some()
    }

    /// Combined date and time, when both are present.
    pub fn datetime(&self) -> Option<NaiveDateTime> {
        Some(NaiveDateTime::new(self.date?, self.time?))
    }

    /// Format the canonical name and preserve optional `[ID]`/`{FLAGS}`.
    pub fn format_standard(&self) -> Result<String, AuthorError> {
        let date = self.date.ok_or(AuthorError::MissingDate)?;
        let time = self.time.ok_or(AuthorError::MissingTime)?;
        let author = self.author.as_deref().ok_or(AuthorError::MissingAuthor)?;
        let author = normalize_author(author)?;
        let mut out = format!("{}-{}", date.format("%Y%m%d"), time.format("%H%M%S"));
        out.push('_');
        out.push_str(&author);
        if let Some(id) = &self.id {
            out.push('[');
            out.push_str(id);
            out.push(']');
        }
        if let Some(flags) = &self.flags {
            out.push('{');
            out.push_str(flags);
            out.push('}');
        }
        out.push(' ');
        out.push_str(&self.original);
        Ok(out)
    }
}

fn starts_metadata_or_separator(rest: &str) -> bool {
    rest.starts_with([' ', '-', '_', '[', '{'])
}

fn split_tail(rest: &str) -> (Option<String>, Option<String>, String) {
    let mut rest = rest;
    let mut id = None;
    let mut flags = None;
    if let Some(after) = rest.strip_prefix('[')
        && let Some(end) = after.find(']')
    {
        id = Some(after[..end].to_string());
        rest = &after[end + 1..];
    }
    if let Some(after) = rest.strip_prefix('{')
        && let Some(end) = after.find('}')
    {
        flags = Some(after[..end].to_string());
        rest = &after[end + 1..];
    }
    let original = rest
        .strip_prefix([' ', '-', '_'])
        .unwrap_or(rest)
        .to_string();
    (id, flags, original)
}

fn parse_date(raw: &str) -> Option<NaiveDate> {
    let year = raw.get(0..4)?.parse::<i32>().ok()?;
    let month = raw.get(4..6)?.parse::<u32>().ok()?;
    let day = raw.get(6..8)?.parse::<u32>().ok()?;
    NaiveDate::from_ymd_opt(year, month, day)
}

fn parse_time(raw: &str) -> Option<NaiveTime> {
    let hour = raw.get(0..2)?.parse::<u32>().ok()?;
    let minute = raw.get(2..4)?.parse::<u32>().ok()?;
    let second = raw
        .get(4..6)
        .map_or(Some(0), |value| value.parse::<u32>().ok())?;
    NaiveTime::from_hms_opt(hour, minute, second)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_canonical_name() {
        let name = ParsedName::parse("20130108-124145_ANB DSC03455").unwrap();
        assert_eq!(name.date.unwrap().to_string(), "2013-01-08");
        assert_eq!(name.time.unwrap().to_string(), "12:41:45");
        assert_eq!(name.author.as_deref(), Some("ANB"));
        assert_eq!(name.original, "DSC03455");
        assert!(name.is_standard());
    }

    #[test]
    fn preserves_id_flags_and_six_letter_author() {
        let name = ParsedName::parse("20240101-010203_ANB[42]{LIVE} party.jpg").unwrap();
        assert_eq!(name.author.as_deref(), Some("ANB"));
        assert_eq!(name.id.as_deref(), Some("42"));
        assert_eq!(name.flags.as_deref(), Some("LIVE"));
        assert_eq!(name.original, "party.jpg");
        assert_eq!(
            name.format_standard().unwrap(),
            "20240101-010203_ANB[42]{LIVE} party.jpg"
        );
    }

    #[test]
    fn parses_short_time_without_author() {
        let name = ParsedName::parse("20130108-1241 old.jpg").unwrap();
        assert_eq!(name.time.unwrap().to_string(), "12:41:00");
        assert!(name.author.is_none());
        assert_eq!(name.original, "old.jpg");
        assert!(!name.is_standard());
    }

    #[test]
    fn parses_date_author_legacy() {
        let name = ParsedName::parse("20130108_ANB photo").unwrap();
        assert_eq!(name.author.as_deref(), Some("ANB"));
        assert_eq!(name.original, "photo");
    }

    #[test]
    fn parses_date_only_legacy() {
        let name = ParsedName::parse("20130108 photo.jpg").unwrap();
        assert!(name.author.is_none());
        assert_eq!(name.original, "photo.jpg");
    }

    #[test]
    fn parses_year_only_legacy() {
        let name = ParsedName::parse("2013 holiday.jpg").unwrap();
        assert_eq!(name.year, Some(2013));
        assert_eq!(name.original, "holiday.jpg");
    }

    #[test]
    fn invalid_dates_are_not_standard_names() {
        assert!(ParsedName::parse("20131308-124145_ANB photo.jpg").is_none());
        assert!(ParsedName::parse("plain-photo.jpg").is_none());
    }

    #[test]
    fn formats_uppercase_author() {
        let name = ParsedName {
            date: Some(NaiveDate::from_ymd_opt(2024, 1, 2).unwrap()),
            time: Some(NaiveTime::from_hms_opt(3, 4, 5).unwrap()),
            year: None,
            author: Some("abc".to_string()),
            id: None,
            flags: None,
            original: "IMG_0001.JPG".to_string(),
        };
        assert_eq!(
            name.format_standard().unwrap(),
            "20240102-030405_ABC IMG_0001.JPG"
        );
    }
}
