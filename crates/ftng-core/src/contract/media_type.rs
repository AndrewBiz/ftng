//! Media-type classification used by the ftng commands.

use std::path::Path;

/// High-level media kind used for `move --arrange` and `ls`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    /// Normal still image.
    Image,
    /// Camera raw image.
    Raw,
    /// Video container.
    Video,
    /// Audio file.
    Audio,
}

/// Normal images accepted by the phtools contract.
pub const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "tif", "tiff", "png", "heic"];
/// Raw images accepted by phtools except CR2; ftng deliberately adds CR2.
pub const RAW_EXTENSIONS: &[&str] = &["orf", "arw", "dng", "cr3", "cr2"];
/// Video containers accepted by phtools.
pub const VIDEO_EXTENSIONS: &[&str] = &[
    "avi", "mp4", "mpg", "mts", "dv", "mov", "mkv", "m2t", "m2ts", "3gp",
];
/// Audio containers accepted by phtools.
pub const AUDIO_EXTENSIONS: &[&str] = &["wav"];

/// Extension without the dot, lowercased.
pub fn extension(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
}

/// Classify a path by its extension. Unsupported extensions return `None`.
pub fn classify(path: &Path) -> Option<MediaKind> {
    let ext = extension(path)?;
    if IMAGE_EXTENSIONS.contains(&ext.as_str()) {
        Some(MediaKind::Image)
    } else if RAW_EXTENSIONS.contains(&ext.as_str()) {
        Some(MediaKind::Raw)
    } else if VIDEO_EXTENSIONS.contains(&ext.as_str()) {
        Some(MediaKind::Video)
    } else if AUDIO_EXTENSIONS.contains(&ext.as_str()) {
        Some(MediaKind::Audio)
    } else {
        None
    }
}

/// All supported extensions in contract order.
pub fn supported_extensions() -> impl Iterator<Item = &'static str> {
    IMAGE_EXTENSIONS
        .iter()
        .chain(RAW_EXTENSIONS)
        .chain(VIDEO_EXTENSIONS)
        .chain(AUDIO_EXTENSIONS)
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn classifies_cr2_as_raw_extension() {
        assert_eq!(
            classify(&PathBuf::from("IMG_0001.CR2")),
            Some(MediaKind::Raw)
        );
        assert_eq!(classify(&PathBuf::from("clip.MTS")), Some(MediaKind::Video));
        assert_eq!(classify(&PathBuf::from("notes.txt")), None);
    }
}
