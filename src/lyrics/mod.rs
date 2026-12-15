pub mod parser;

use anyhow::{Context, Result};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::lyrics::parser::{
    LyricsSource, ParsedLyrics, decode_text_auto, parse_lrc, parse_plain_text,
};
use crate::metadata;

/// Loads and caches parsed lyrics in memory to avoid re-parsing on every seek.
#[derive(Default)]
pub struct LyricsManager {
    cache: HashMap<String, Option<ParsedLyrics>>,
}

impl LyricsManager {
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
        }
    }

    /// Resolves lyrics for `audio_path` following the PRD 5.4 search order:
    /// 1. Same-directory `.lrc` with same base name
    /// 2. Embedded metadata lyrics (ID3 USLT/SYLT, Vorbis LYRICS, etc.)
    /// 3. Same-directory `.txt` with same base name
    /// 4. Unavailable (`None`)
    pub fn get_for_track(&mut self, audio_path: &str) -> Option<&ParsedLyrics> {
        if !self.cache.contains_key(audio_path) {
            let resolved = resolve_lyrics_from_disk(Path::new(audio_path));
            self.cache.insert(audio_path.to_string(), resolved);
        }
        self.cache.get(audio_path).and_then(|opt| opt.as_ref())
    }

    /// Allows the user to manually load a custom `.lrc` (or `.txt`) file for a track.
    pub fn load_custom_lrc(&mut self, audio_path: &str, lrc_path: &Path) -> Result<&ParsedLyrics> {
        let bytes = fs::read(lrc_path)
            .with_context(|| format!("Failed to read lyrics file: {}", lrc_path.display()))?;
        let text = decode_text_auto(&bytes);
        let parsed = {
            let attempt = parse_lrc(&text, LyricsSource::CustomLrc);
            if attempt.is_synchronized {
                attempt
            } else {
                parse_plain_text(&text, LyricsSource::CustomLrc)
            }
        };
        self.cache.insert(audio_path.to_string(), Some(parsed));
        Ok(self
            .cache
            .get(audio_path)
            .and_then(|o| o.as_ref())
            .expect("just inserted"))
    }

    pub fn invalidate(&mut self, audio_path: &str) {
        self.cache.remove(audio_path);
    }
}

fn resolve_lyrics_from_disk(audio_path: &Path) -> Option<ParsedLyrics> {
    // 1. Same-directory .lrc
    let lrc_path = audio_path.with_extension("lrc");
    if lrc_path.is_file() {
        if let Ok(bytes) = fs::read(&lrc_path) {
            let content = decode_text_auto(&bytes);
            let parsed = parse_lrc(&content, LyricsSource::ExternalLrc);
            if parsed.is_synchronized {
                return Some(parsed);
            }
            // If .lrc had no valid timestamps, fall back to plain text display
            let plain = parse_plain_text(&content, LyricsSource::ExternalLrc);
            if !plain.lines.is_empty() {
                return Some(plain);
            }
        }
    }

    // 2. Embedded metadata lyrics
    if let Some(embedded) = metadata::extract_embedded_lyrics(audio_path) {
        let parsed = parse_lrc(&embedded, LyricsSource::EmbeddedSynced);
        if parsed.is_synchronized {
            return Some(parsed);
        }
        let plain = parse_plain_text(&embedded, LyricsSource::EmbeddedPlain);
        if !plain.lines.is_empty() {
            return Some(plain);
        }
    }

    // 3. Same-directory .txt fallback
    let txt_path = audio_path.with_extension("txt");
    if txt_path.is_file() {
        if let Ok(bytes) = fs::read(&txt_path) {
            let content = decode_text_auto(&bytes);
            let plain = parse_plain_text(&content, LyricsSource::ExternalTxt);
            if !plain.lines.is_empty() {
                return Some(plain);
            }
        }
    }

    None
}
