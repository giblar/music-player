pub mod artwork;

use anyhow::{Context, Result};
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::probe::Probe;
use lofty::tag::{Accessor, ItemKey};
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

use crate::models::NewTrack;

/// Extracts audio metadata and embedded artwork from `path` using `lofty`.
/// Never modifies the original file and degrades gracefully on missing tags.
pub fn extract_track_metadata(path: &Path) -> Result<NewTrack> {
    let abs_path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let file_path_str = abs_path.to_string_lossy().to_string();

    let last_modified = fs::metadata(&abs_path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);

    let fallback_title = abs_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown Title")
        .to_string();

    let format = abs_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_uppercase())
        .unwrap_or_else(|| "UNKNOWN".to_string());

    let tagged_file = Probe::open(&abs_path)
        .with_context(|| format!("Failed to open audio file: {}", abs_path.display()))?
        .guess_file_type()
        .with_context(|| format!("Failed to probe audio file type: {}", abs_path.display()))?
        .read()
        .with_context(|| format!("Failed to parse audio metadata: {}", abs_path.display()))?;

    let props = tagged_file.properties();
    let duration_ms = props.duration().as_millis() as i64;
    let bitrate = props
        .audio_bitrate()
        .or_else(|| props.overall_bitrate())
        .map(|b| b as i32);
    let sample_rate = props.sample_rate().map(|sr| sr as i32);

    let tag = tagged_file
        .primary_tag()
        .or_else(|| tagged_file.first_tag());

    let mut title = fallback_title;
    let mut artist = String::new();
    let mut album = String::new();
    let mut album_artist = None;
    let mut genre = None;
    let mut track_number = None;
    let mut release_year = None;
    let mut artwork_path = None;

    if let Some(tag) = tag {
        if let Some(t) = tag.title() {
            let s = t.trim();
            if !s.is_empty() {
                title = s.to_string();
            }
        }
        if let Some(a) = tag.artist() {
            artist = a.trim().to_string();
        }
        if let Some(al) = tag.album() {
            album = al.trim().to_string();
        }
        if let Some(aa) = tag.get_string(ItemKey::AlbumArtist) {
            let s = aa.trim();
            if !s.is_empty() {
                album_artist = Some(s.to_string());
            }
        }
        if let Some(g) = tag.genre() {
            let s = g.trim();
            if !s.is_empty() {
                genre = Some(s.to_string());
            }
        }
        track_number = tag.track().map(|n| n as i32);
        release_year = tag.date().map(|d| d.year as i32);

        if let Some(pic) = tag.pictures().first() {
            let mime = pic.mime_type().map(|m| m.as_str());
            if let Ok(cached) = artwork::cache_artwork_bytes(pic.data(), mime) {
                artwork_path = Some(cached.to_string_lossy().to_string());
            }
        }
    }

    if artwork_path.is_none() {
        artwork_path = artwork::find_sidecar_artwork(&abs_path);
    }

    Ok(NewTrack {
        file_path: file_path_str,
        title,
        artist,
        album,
        album_artist,
        genre,
        duration_ms,
        track_number,
        release_year,
        format,
        bitrate,
        sample_rate,
        artwork_path,
        last_modified,
    })
}

/// Extracts embedded lyrics (ID3 USLT/SYLT, Vorbis LYRICS, MP4 lyrics, etc.) from audio metadata.
pub fn extract_embedded_lyrics(path: &Path) -> Option<String> {
    let tagged_file = Probe::open(path).ok()?.guess_file_type().ok()?.read().ok()?;
    for tag in tagged_file.tags() {
        if let Some(lyrics) = tag.get_string(ItemKey::Lyrics) {
            let trimmed = lyrics.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}
