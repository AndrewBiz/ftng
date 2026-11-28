//! Author nickname validation.

use std::fmt;

/// Errors produced by name formatting and author validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorError {
    /// Author is not 3–6 ASCII letters.
    InvalidAuthor(String),
    /// The name has no date component.
    MissingDate,
    /// The name has no time component.
    MissingTime,
    /// The name has no author component.
    MissingAuthor,
}

impl fmt::Display for AuthorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidAuthor(value) => write!(f, "author {value:?} must be 3–6 ASCII letters"),
            Self::MissingDate => f.write_str("name has no date"),
            Self::MissingTime => f.write_str("name has no time"),
            Self::MissingAuthor => f.write_str("name has no author"),
        }
    }
}

impl std::error::Error for AuthorError {}

/// Validate and normalize an author nickname to uppercase ASCII.
pub fn normalize_author(value: &str) -> Result<String, AuthorError> {
    let value = value.trim();
    if !(3..=6).contains(&value.len()) || !value.chars().all(|ch| ch.is_ascii_alphabetic()) {
        return Err(AuthorError::InvalidAuthor(value.to_string()));
    }
    Ok(value.to_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_valid_author() {
        assert_eq!(normalize_author("anb").unwrap(), "ANB");
        assert_eq!(normalize_author("AbCdEf").unwrap(), "ABCDEF");
    }

    #[test]
    fn rejects_invalid_author() {
        assert!(normalize_author("AB").is_err());
        assert!(normalize_author("ABCDEFG").is_err());
        assert!(normalize_author("A1B").is_err());
        assert!(normalize_author("A B").is_err());
        assert!(normalize_author("АБВ").is_err());
    }
}
