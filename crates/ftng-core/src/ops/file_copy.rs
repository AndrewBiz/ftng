//! Copy helpers shared by backup and cross-device move.

use std::fs;
use std::io;

/// Copy a file and preserve its mtime/atime.
pub(crate) fn copy_preserving_times(
    source: &std::path::Path,
    destination: &std::path::Path,
) -> io::Result<()> {
    let source_meta = fs::metadata(source)?;
    fs::copy(source, destination)?;
    if let (Ok(modified), Ok(accessed)) = (source_meta.modified(), source_meta.accessed()) {
        let file = fs::OpenOptions::new().write(true).open(destination)?;
        file.set_times(
            fs::FileTimes::new()
                .set_modified(modified)
                .set_accessed(accessed),
        )?;
    }
    Ok(())
}
