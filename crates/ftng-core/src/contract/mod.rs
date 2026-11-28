//! Naming and identity contract for ftng.

pub mod author;
pub mod dates;
pub mod media_type;
pub mod name;

pub use author::{AuthorError, normalize_author};
pub use name::ParsedName;
