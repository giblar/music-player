use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Track {
    pub id: i64,
    pub file_path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub album_artist: Option<String>,
    pub genre: Option<String>,
    /// Duration in milliseconds.
    pub duration_ms: i64,
    pub track_number: Option<i32>,
    pub release_year: Option<i32>,
    pub format: String,
    pub bitrate: Option<i32>,
    pub sample_rate: Option<i32>,
    pub artwork_path: Option<String>,
    /// Unix timestamp in seconds.
    pub date_added: i64,
    /// File modification time (Unix timestamp in seconds).
    pub last_modified: i64,
    /// Whether the file still exists on disk as of the last scan.
    pub is_available: bool,
}

impl Track {
    pub fn display_title(&self) -> &str {
        if self.title.trim().is_empty() {
            std::path::Path::new(&self.file_path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Unknown Title")
        } else {
            &self.title
        }
    }

    pub fn display_artist(&self) -> &str {
        if self.artist.trim().is_empty() {
            "Unknown Artist"
        } else {
            &self.artist
        }
    }

    pub fn display_album(&self) -> &str {
        if self.album.trim().is_empty() {
            "Unknown Album"
        } else {
            &self.album
        }
    }

    pub fn formatted_duration(&self) -> String {
        format_duration_ms(self.duration_ms.max(0) as u64)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewTrack {
    pub file_path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub album_artist: Option<String>,
    pub genre: Option<String>,
    pub duration_ms: i64,
    pub track_number: Option<i32>,
    pub release_year: Option<i32>,
    pub format: String,
    pub bitrate: Option<i32>,
    pub sample_rate: Option<i32>,
    pub artwork_path: Option<String>,
    pub last_modified: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub track_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaybackHistoryEntry {
    pub id: i64,
    pub track_id: i64,
    pub played_at: i64,
    pub duration_played_ms: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RepeatMode {
    Off,
    All,
    One,
}

impl RepeatMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            RepeatMode::Off => "off",
            RepeatMode::All => "all",
            RepeatMode::One => "one",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "all" => RepeatMode::All,
            "one" => RepeatMode::One,
            _ => RepeatMode::Off,
        }
    }

    pub fn next(&self) -> Self {
        match self {
            RepeatMode::Off => RepeatMode::All,
            RepeatMode::All => RepeatMode::One,
            RepeatMode::One => RepeatMode::Off,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortField {
    Title,
    Artist,
    Album,
    Duration,
    DateAdded,
}

impl SortField {
    pub fn label(&self) -> &'static str {
        match self {
            SortField::Title => "Title",
            SortField::Artist => "Artist",
            SortField::Album => "Album",
            SortField::Duration => "Duration",
            SortField::DateAdded => "Date Added",
        }
    }

    pub fn sql_column(&self) -> &'static str {
        match self {
            SortField::Title => "LOWER(title)",
            SortField::Artist => "LOWER(artist), LOWER(album), COALESCE(track_number, 0)",
            SortField::Album => "LOWER(album), COALESCE(track_number, 0), LOWER(title)",
            SortField::Duration => "duration",
            SortField::DateAdded => "date_added",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortOrder {
    Asc,
    Desc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemePreference {
    System,
    Light,
    Dark,
}

impl ThemePreference {
    pub fn as_str(&self) -> &'static str {
        match self {
            ThemePreference::System => "system",
            ThemePreference::Light => "light",
            ThemePreference::Dark => "dark",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "light" => ThemePreference::Light,
            "dark" => ThemePreference::Dark,
            _ => ThemePreference::System,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiIntensity {
    Subtle,
    Standard,
    Bold,
}

impl UiIntensity {
    pub fn as_str(&self) -> &'static str {
        match self {
            UiIntensity::Subtle => "subtle",
            UiIntensity::Standard => "standard",
            UiIntensity::Bold => "bold",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "subtle" => UiIntensity::Subtle,
            "bold" => UiIntensity::Bold,
            _ => UiIntensity::Standard,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub music_folders: Vec<String>,
    pub theme: ThemePreference,
    pub default_volume: f64,
    pub lyrics_offset_ms: i64,
    pub show_lrc_metadata: bool,
    pub ui_intensity: UiIntensity,
    pub gapless_playback: bool,
    pub shuffle: bool,
    pub repeat_mode: RepeatMode,
    pub last_track_id: Option<i64>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            music_folders: Vec::new(),
            theme: ThemePreference::System,
            default_volume: 0.8,
            lyrics_offset_ms: 0,
            show_lrc_metadata: false,
            ui_intensity: UiIntensity::Standard,
            gapless_playback: true,
            shuffle: false,
            repeat_mode: RepeatMode::Off,
            last_track_id: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AlbumSummary {
    pub album: String,
    pub artist: String,
    pub release_year: Option<i32>,
    pub track_count: i64,
    pub artwork_path: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ArtistSummary {
    pub artist: String,
    pub track_count: i64,
    pub album_count: i64,
}

pub fn format_duration_ms(ms: u64) -> String {
    let total_secs = ms / 1000;
    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;
    let secs = total_secs % 60;
    if hours > 0 {
        format!("{}:{:02}:{:02}", hours, mins, secs)
    } else {
        format!("{}:{:02}", mins, secs)
    }
}

pub fn current_unix_timestamp() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
