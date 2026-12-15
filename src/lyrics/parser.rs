#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LrcMetadata {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub by: Option<String>,
    /// Offset in milliseconds from [offset:...] tag.
    pub offset_ms: i64,
}

impl LrcMetadata {
    pub fn has_displayable_info(&self) -> bool {
        self.title.is_some()
            || self.artist.is_some()
            || self.album.is_some()
            || self.by.is_some()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LyricWord {
    pub timestamp_ms: u64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LyricLine {
    /// Timestamp in milliseconds (None for unsynchronized plain-text lines).
    pub timestamp_ms: Option<u64>,
    /// Full display text of the line (with enhanced word tags stripped).
    pub text: String,
    /// Optional word-level timestamps for Enhanced LRC.
    pub words: Vec<LyricWord>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LyricsSource {
    ExternalLrc,
    EmbeddedSynced,
    EmbeddedPlain,
    ExternalTxt,
    CustomLrc,
}

impl LyricsSource {
    pub fn label(&self) -> &'static str {
        match self {
            LyricsSource::ExternalLrc => "External .lrc",
            LyricsSource::EmbeddedSynced => "Embedded (Synced)",
            LyricsSource::EmbeddedPlain => "Embedded (Plain)",
            LyricsSource::ExternalTxt => "External .txt",
            LyricsSource::CustomLrc => "Custom .lrc",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ParsedLyrics {
    pub metadata: LrcMetadata,
    pub lines: Vec<LyricLine>,
    pub is_synchronized: bool,
    pub source: LyricsSource,
}

impl ParsedLyrics {
    /// Returns the index of the currently active lyric line for `position_ms`
    /// adjusted by the LRC `[offset:]` tag and user-configured `user_offset_ms`.
    /// Uses binary search so large LRC files (thousands of lines) have O(log N) lookup.
    pub fn active_line_index(&self, position_ms: u64, user_offset_ms: i64) -> Option<usize> {
        if !self.is_synchronized || self.lines.is_empty() {
            return None;
        }
        // Positive offset in LRC shifts lyrics earlier (adds to playback position).
        let effective_pos = (position_ms as i64)
            .saturating_add(self.metadata.offset_ms)
            .saturating_add(user_offset_ms);
        if effective_pos < 0 {
            return None;
        }
        let target = effective_pos as u64;
        let idx = self
            .lines
            .partition_point(|line| line.timestamp_ms.unwrap_or(u64::MAX) <= target);
        if idx == 0 { None } else { Some(idx - 1) }
    }
}

/// Decodes raw bytes as UTF-8 or UTF-16 (LE/BE with BOM or null-byte heuristic).
pub fn decode_text_auto(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }

    // UTF-8 BOM
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(&bytes[3..]).into_owned();
    }

    // UTF-16 LE BOM
    if bytes.starts_with(&[0xFF, 0xFE]) {
        return decode_utf16(&bytes[2..], true);
    }

    // UTF-16 BE BOM
    if bytes.starts_with(&[0xFE, 0xFF]) {
        return decode_utf16(&bytes[2..], false);
    }

    // Heuristic UTF-16 detection without BOM (look at null bytes in even vs odd positions)
    if bytes.len() >= 4 && bytes.len() % 2 == 0 {
        let sample = &bytes[..bytes.len().min(256)];
        let even_zeros = sample.iter().step_by(2).filter(|&&b| b == 0).count();
        let odd_zeros = sample.iter().skip(1).step_by(2).filter(|&&b| b == 0).count();
        let pairs = sample.len() / 2;
        if odd_zeros > pairs / 3 && even_zeros == 0 {
            return decode_utf16(bytes, true);
        }
        if even_zeros > pairs / 3 && odd_zeros == 0 {
            return decode_utf16(bytes, false);
        }
    }

    String::from_utf8_lossy(bytes).into_owned()
}

fn decode_utf16(bytes: &[u8], little_endian: bool) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|chunk| {
            if little_endian {
                u16::from_le_bytes([chunk[0], chunk[1]])
            } else {
                u16::from_be_bytes([chunk[0], chunk[1]])
            }
        })
        .collect();
    String::from_utf16_lossy(&units)
}

/// Parses an LRC string (standard or enhanced LRC) into `ParsedLyrics`.
/// Gracefully ignores malformed lines without panicking.
pub fn parse_lrc(content: &str, source: LyricsSource) -> ParsedLyrics {
    let mut metadata = LrcMetadata::default();
    let mut lines: Vec<LyricLine> = Vec::new();

    for (line_num, raw_line) in content.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        let mut rest = line;
        let mut timestamps: Vec<u64> = Vec::new();
        let mut consumed_meta = false;

        while rest.starts_with('[') {
            let Some(close_idx) = rest.find(']') else {
                eprintln!("[lyrics] Malformed bracket on line {}", line_num + 1);
                break;
            };
            let tag_content = &rest[1..close_idx];
            rest = &rest[close_idx + 1..];

            if let Some(ts) = parse_timestamp(tag_content) {
                timestamps.push(ts);
            } else if parse_metadata_tag(tag_content, &mut metadata) {
                consumed_meta = true;
            } else {
                // Unknown or malformed tag; skip gracefully
                eprintln!(
                    "[lyrics] Ignoring unrecognized tag [{}] on line {}",
                    tag_content,
                    line_num + 1
                );
            }
        }

        if !timestamps.is_empty() {
            let (clean_text, words) = parse_enhanced_words(rest.trim());
            for ts in timestamps {
                lines.push(LyricLine {
                    timestamp_ms: Some(ts),
                    text: clean_text.clone(),
                    words: words.clone(),
                });
            }
        } else if !consumed_meta && !line.starts_with('[') {
            // Unstamped line in an LRC file — ignore unless the whole file turns out to be plain text
        }
    }

    lines.sort_by_key(|l| l.timestamp_ms.unwrap_or(u64::MAX));
    let is_synchronized = !lines.is_empty();

    ParsedLyrics {
        metadata,
        lines,
        is_synchronized,
        source,
    }
}

/// Parses plain-text unsynchronized lyrics.
pub fn parse_plain_text(content: &str, source: LyricsSource) -> ParsedLyrics {
    let lines = content
        .lines()
        .map(|l| LyricLine {
            timestamp_ms: None,
            text: l.trim_end().to_string(),
            words: Vec::new(),
        })
        .collect();

    ParsedLyrics {
        metadata: LrcMetadata::default(),
        lines,
        is_synchronized: false,
        source,
    }
}

/// Parses `[mm:ss.xx]`, `[mm:ss.xxx]`, `[mm:ss:xx]`, or `[mm:ss]` into milliseconds.
fn parse_timestamp(tag: &str) -> Option<u64> {
    let trimmed = tag.trim();
    let colon_pos = trimmed.find(':')?;
    let mins_str = &trimmed[..colon_pos];
    let rest = &trimmed[colon_pos + 1..];

    let mins: u64 = mins_str.parse().ok()?;

    let (secs_str, frac_ms) = if let Some(dot) = rest.find('.').or_else(|| rest.find(':')) {
        let s = &rest[..dot];
        let f = &rest[dot + 1..];
        let frac = match f.len() {
            0 => 0,
            1 => f.parse::<u64>().ok()? * 100,
            2 => f.parse::<u64>().ok()? * 10,
            _ => f[..3].parse::<u64>().ok()?,
        };
        (s, frac)
    } else {
        (rest, 0)
    };

    let secs: u64 = secs_str.parse().ok()?;
    Some(mins * 60_000 + secs * 1_000 + frac_ms)
}

fn parse_metadata_tag(tag: &str, meta: &mut LrcMetadata) -> bool {
    let Some((key, val)) = tag.split_once(':') else {
        return false;
    };
    let val = val.trim();
    match key.trim().to_lowercase().as_str() {
        "ti" => {
            if !val.is_empty() {
                meta.title = Some(val.to_string());
            }
            true
        }
        "ar" => {
            if !val.is_empty() {
                meta.artist = Some(val.to_string());
            }
            true
        }
        "al" => {
            if !val.is_empty() {
                meta.album = Some(val.to_string());
            }
            true
        }
        "by" => {
            if !val.is_empty() {
                meta.by = Some(val.to_string());
            }
            true
        }
        "offset" => {
            if let Ok(ms) = val.parse::<i64>() {
                meta.offset_ms = ms;
            }
            true
        }
        "re" | "ve" | "length" | "au" | "la" => true,
        _ => false,
    }
}

/// Parses enhanced LRC word-level timestamps like `Hello <00:12.40>world <00:12.90>today`.
/// Returns `(clean_display_text, words)`.
fn parse_enhanced_words(text: &str) -> (String, Vec<LyricWord>) {
    if !text.contains('<') {
        return (text.to_string(), Vec::new());
    }

    let mut clean = String::with_capacity(text.len());
    let mut words = Vec::new();
    let mut rest = text;
    let mut pending_ts: Option<u64> = None;

    while let Some(open) = rest.find('<') {
        let before = &rest[..open];
        if !before.is_empty() {
            clean.push_str(before);
            if let Some(ts) = pending_ts.take() {
                words.push(LyricWord {
                    timestamp_ms: ts,
                    text: before.to_string(),
                });
            }
        }
        let after_open = &rest[open + 1..];
        if let Some(close) = after_open.find('>') {
            let tag = &after_open[..close];
            if let Some(ts) = parse_timestamp(tag) {
                pending_ts = Some(ts);
            } else {
                // Not a timestamp, preserve literal
                clean.push('<');
                clean.push_str(tag);
                clean.push('>');
            }
            rest = &after_open[close + 1..];
        } else {
            clean.push_str(&rest[open..]);
            rest = "";
            break;
        }
    }

    if !rest.is_empty() {
        clean.push_str(rest);
        if let Some(ts) = pending_ts.take() {
            words.push(LyricWord {
                timestamp_ms: ts,
                text: rest.to_string(),
            });
        }
    }

    (clean.trim().to_string(), words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lrc_parsing_and_sync() {
        let sample = "\
[ti:Test Song]
[ar:Test Artist]
[al:Test Album]
[by:Muse]
[offset:500]
[00:01.00]First line
[00:05.50][00:15.50]Repeated chorus
[00:10.00]Enhanced <00:10.50>word <00:11.00>timing
[malformed_line_without_closing
[bad:tag] ignored
";
        let parsed = parse_lrc(sample, LyricsSource::ExternalLrc);
        assert!(parsed.is_synchronized);
        assert_eq!(parsed.metadata.title.as_deref(), Some("Test Song"));
        assert_eq!(parsed.metadata.artist.as_deref(), Some("Test Artist"));
        assert_eq!(parsed.metadata.album.as_deref(), Some("Test Album"));
        assert_eq!(parsed.metadata.by.as_deref(), Some("Muse"));
        assert_eq!(parsed.metadata.offset_ms, 500);
        assert_eq!(parsed.lines.len(), 4);
        assert_eq!(parsed.lines[0].timestamp_ms, Some(1000));
        assert_eq!(parsed.lines[1].timestamp_ms, Some(5500));
        assert_eq!(parsed.lines[2].timestamp_ms, Some(10000));
        assert_eq!(parsed.lines[2].text, "Enhanced word timing");
        assert_eq!(parsed.lines[2].words.len(), 2);
        assert_eq!(parsed.lines[3].timestamp_ms, Some(15500));

        // With offset 500ms, at position 500ms effective pos is 1000ms -> line 0
        assert_eq!(parsed.active_line_index(500, 0), Some(0));
        assert_eq!(parsed.active_line_index(5100, 0), Some(1));
        // User offset -500 cancels [offset:500]
        assert_eq!(parsed.active_line_index(500, -500), None);
    }

    #[test]
    fn test_utf16_decoding() {
        let text = "[00:02.00]Halo Dunia";
        let mut le_bytes = vec![0xFF, 0xFE];
        for u in text.encode_utf16() {
            le_bytes.extend_from_slice(&u.to_le_bytes());
        }
        assert_eq!(decode_text_auto(&le_bytes), text);

        let mut be_bytes = vec![0xFE, 0xFF];
        for u in text.encode_utf16() {
            be_bytes.extend_from_slice(&u.to_be_bytes());
        }
        assert_eq!(decode_text_auto(&be_bytes), text);
    }
}
