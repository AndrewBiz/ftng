//! `ls` command: list ftng-supported media files.

use std::fmt;
use std::path::{Component, Path, PathBuf};

use glob::{MatchOptions, glob_with};
use regex::Regex;

use crate::contract::ParsedName;
use crate::contract::media_type;

/// Input for `ls`.
#[derive(Debug, Clone, Default)]
pub struct LsRequest {
    /// Directories and/or glob masks. Empty means `.` and `*.*`.
    pub paths: Vec<PathBuf>,
    /// Recurse into subdirectories.
    pub recursive: bool,
    /// Optional phtools-style range such as `05..07`.
    pub range: Option<String>,
}

/// Errors produced while listing files.
#[derive(Debug)]
pub struct LsError(String);

impl LsError {
    fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for LsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for LsError {}

/// List files in deterministic case-insensitive order.
pub fn list(request: &LsRequest) -> Result<Vec<PathBuf>, LsError> {
    let range = match request.range.as_deref() {
        Some(raw) => Some(RangeFilter::parse(raw)?),
        None => None,
    };
    let (directories, masks) = split_arguments(&request.paths);
    let options = MatchOptions {
        case_sensitive: false,
        require_literal_separator: false,
        require_literal_leading_dot: false,
    };

    let mut found = Vec::new();
    for directory in directories {
        for mask in &masks {
            let pattern = build_pattern(&directory, mask, request.recursive);
            let entries = glob_with(&pattern, options)
                .map_err(|err| LsError::new(format!("invalid glob {pattern:?}: {err}")))?;
            for entry in entries {
                let path =
                    entry.map_err(|err| LsError::new(format!("cannot read {pattern:?}: {err}")))?;
                if !path.is_file() || is_hidden(&path, &directory) {
                    continue;
                }
                if media_type::classify(&path).is_none() {
                    continue;
                }
                if let Some(range) = &range
                    && !range.matches(&path)
                {
                    continue;
                }
                found.push(path);
            }
        }
    }

    found.sort_by(|left, right| {
        let left = left.to_string_lossy().to_lowercase();
        let right = right.to_string_lossy().to_lowercase();
        left.cmp(&right)
    });
    found.dedup();
    Ok(found)
}

fn split_arguments(paths: &[PathBuf]) -> (Vec<PathBuf>, Vec<String>) {
    let mut directories = Vec::new();
    let mut masks = Vec::new();
    for path in paths {
        if path.is_dir() {
            directories.push(path.clone());
        } else {
            masks.push(path.to_string_lossy().to_string());
        }
    }
    if directories.is_empty() {
        directories.push(PathBuf::from("."));
    }
    if masks.is_empty() {
        masks.push("*.*".to_string());
    }
    (directories, masks)
}

fn build_pattern(directory: &Path, mask: &str, recursive: bool) -> String {
    let mut pattern = directory.to_string_lossy().to_string();
    if !pattern.ends_with('/') {
        pattern.push('/');
    }
    if recursive {
        pattern.push_str("**/");
    }
    pattern.push_str(mask);
    pattern
}

fn is_hidden(path: &Path, root: &Path) -> bool {
    let relative = path.strip_prefix(root).unwrap_or(path);
    relative.components().any(|component| {
        matches!(component, Component::Normal(name) if name.to_string_lossy().starts_with('.'))
    })
}

struct RangeFilter {
    start: String,
    end: String,
    length: usize,
    impossible: bool,
}

impl RangeFilter {
    fn parse(raw: &str) -> Result<Self, LsError> {
        let re = Regex::new(r"^([A-Za-z0-9]+)\.\.([A-Za-z0-9]+)$")
            .map_err(|err| LsError::new(format!("range regex: {err}")))?;
        let Some(caps) = re.captures(raw) else {
            return Err(LsError::new(format!(
                "invalid range {raw:?}; expected START..END"
            )));
        };
        let start = caps[1].to_string();
        let end = caps[2].to_string();
        let impossible = match (start.parse::<i64>(), end.parse::<i64>()) {
            (Ok(start), Ok(end)) => start > end,
            _ => start > end,
        };
        let length = start.len().max(end.len());
        Ok(Self {
            start,
            end,
            length,
            impossible,
        })
    }

    fn matches(&self, path: &Path) -> bool {
        if self.impossible || self.start > self.end {
            return false;
        }
        let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
            return false;
        };
        let clean = ParsedName::parse(stem)
            .map(|name| name.original)
            .unwrap_or_else(|| stem.to_string());
        if clean.len() < self.length {
            return false;
        }
        let ending = &clean[clean.len() - self.length..];
        ending >= self.start.as_str() && ending <= self.end.as_str()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn touch(dir: &Path, name: &str) {
        fs::write(dir.join(name), b"").unwrap();
    }

    #[test]
    fn lists_supported_files_and_skips_hidden_and_unsupported() {
        let dir = tempdir().unwrap();
        touch(dir.path(), "a.jpg");
        touch(dir.path(), "b.CR2");
        touch(dir.path(), ".hidden.jpg");
        touch(dir.path(), "note.txt");
        let request = LsRequest {
            paths: vec![dir.path().to_path_buf()],
            recursive: false,
            range: None,
        };
        let names: Vec<_> = list(&request)
            .unwrap()
            .into_iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, ["a.jpg", "b.CR2"]);
    }

    #[test]
    fn recursive_and_range_filter() {
        let dir = tempdir().unwrap();
        fs::create_dir(dir.path().join("sub")).unwrap();
        touch(dir.path(), "IMG_0001.jpg");
        touch(&dir.path().join("sub"), "IMG_0002.jpg");
        touch(dir.path(), "IMG_0007.jpg");
        let request = LsRequest {
            paths: vec![dir.path().to_path_buf()],
            recursive: true,
            range: Some("01..02".to_string()),
        };
        let names: Vec<_> = list(&request)
            .unwrap()
            .into_iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, ["IMG_0001.jpg", "IMG_0002.jpg"]);
    }

    #[test]
    fn descending_range_is_empty_but_valid() {
        let dir = tempdir().unwrap();
        touch(dir.path(), "DSC3199.jpg");
        let filter = RangeFilter::parse("199..20").unwrap();
        assert!(!filter.matches(Path::new("DSC3199.jpg")));
        let request = LsRequest {
            paths: vec![dir.path().to_path_buf()],
            recursive: false,
            range: Some("199..20".to_string()),
        };
        assert!(list(&request).unwrap().is_empty());
    }

    #[test]
    fn invalid_range_is_an_error() {
        let request = LsRequest {
            paths: Vec::new(),
            recursive: false,
            range: Some("bad".to_string()),
        };
        assert!(list(&request).is_err());
    }
}
