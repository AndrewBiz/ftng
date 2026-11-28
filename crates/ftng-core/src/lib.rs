//! Contract and workflow engine for ftng.
//!
//! `ftng` is the workflow layer; `etng-core` is the metadata engine.
//! This crate owns naming, date-source policy, file operations and planning.

use std::path::Path;

pub mod contract;
pub mod ops;

pub use etng_core;

/// Read one media file through the etng metadata engine.
pub fn read_metadata(path: &Path) -> etng_core::FileReport {
    etng_core::read_file(path, &etng_core::ReadOptions::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_engine_is_wired() {
        assert_eq!(etng_core::compat::REPORTED_EXIFTOOL_VERSION, "13.55");
    }
}
