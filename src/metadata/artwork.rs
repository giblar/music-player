use anyhow::{Context, Result};
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use crate::paths;

/// Saves raw image bytes to the disk artwork cache using a content hash filename
/// to deduplicate identical covers across tracks in the same album.
pub fn cache_artwork_bytes(bytes: &[u8], mime_type: Option<&str>) -> Result<PathBuf> {
    let dir = paths::artwork_cache_dir()?;
    let ext = match mime_type.map(|m| m.to_lowercase()).as_deref() {
        Some("image/png") => "png",
        Some("image/webp") => "webp",
        Some("image/gif") => "gif",
        Some("image/bmp") => "bmp",
        _ => "jpg",
    };

    let hash = fnv1a_64(bytes);
    let filename = format!("{:016x}.{}", hash, ext);
    let target = dir.join(filename);

    if !target.exists() {
        fs::write(&target, bytes)
            .with_context(|| format!("Failed to write cached artwork to {}", target.display()))?;
    }

    Ok(target)
}

/// Checks for common sidecar cover images (cover.jpg, folder.jpg, front.png, etc.)
/// in the same directory as the audio file as a fallback when no embedded art exists.
pub fn find_sidecar_artwork(audio_path: &Path) -> Option<String> {
    let dir = audio_path.parent()?;
    const CANDIDATES: &[&str] = &[
        "cover.jpg",
        "cover.jpeg",
        "cover.png",
        "folder.jpg",
        "folder.jpeg",
        "folder.png",
        "front.jpg",
        "front.png",
        "album.jpg",
        "album.png",
        "Cover.jpg",
        "Cover.png",
        "Folder.jpg",
    ];
    for name in CANDIDATES {
        let p = dir.join(name);
        if p.is_file() {
            return Some(p.to_string_lossy().to_string());
        }
    }
    None
}

fn fnv1a_64(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in data {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    // Mix in length via DefaultHasher for extra collision resistance
    let mut h = DefaultHasher::new();
    hash.hash(&mut h);
    data.len().hash(&mut h);
    h.finish()
}
