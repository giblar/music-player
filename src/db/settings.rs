use anyhow::{Context, Result};
use rusqlite::{OptionalExtension, params};

use crate::db::Database;
use crate::models::{
    AppSettings, RepeatMode, ThemePreference, UiIntensity, current_unix_timestamp,
};

impl Database {
    pub fn record_playback(&self, track_id: i64, duration_played_ms: i64) -> Result<()> {
        let now = current_unix_timestamp();
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO playback_history (track_id, played_at, duration_played) VALUES (?1, ?2, ?3)",
                params![track_id, now, duration_played_ms],
            )
            .context("Failed to record playback history")?;
            Ok(())
        })
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
            .context("Failed to read setting")
        })
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )
            .context("Failed to write setting")?;
            Ok(())
        })
    }

    pub fn load_settings(&self) -> Result<AppSettings> {
        let mut s = AppSettings::default();

        if let Some(folders_raw) = self.get_setting("music_folders")? {
            s.music_folders = folders_raw
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(ToString::to_string)
                .collect();
        }
        if let Some(theme) = self.get_setting("theme")? {
            s.theme = ThemePreference::from_str(&theme);
        }
        if let Some(vol) = self.get_setting("default_volume")? {
            if let Ok(v) = vol.parse::<f64>() {
                s.default_volume = v.clamp(0.0, 1.0);
            }
        }
        if let Some(offset) = self.get_setting("lyrics_offset_ms")? {
            if let Ok(o) = offset.parse::<i64>() {
                s.lyrics_offset_ms = o;
            }
        }
        if let Some(show_meta) = self.get_setting("show_lrc_metadata")? {
            s.show_lrc_metadata = show_meta == "true";
        }
        if let Some(intensity) = self.get_setting("ui_intensity")? {
            s.ui_intensity = UiIntensity::from_str(&intensity);
        }
        if let Some(gapless) = self.get_setting("gapless_playback")? {
            s.gapless_playback = gapless != "false";
        }
        if let Some(shuffle) = self.get_setting("shuffle")? {
            s.shuffle = shuffle == "true";
        }
        if let Some(repeat) = self.get_setting("repeat_mode")? {
            s.repeat_mode = RepeatMode::from_str(&repeat);
        }
        if let Some(last_id) = self.get_setting("last_track_id")? {
            s.last_track_id = last_id.parse::<i64>().ok();
        }

        Ok(s)
    }

    pub fn save_settings(&self, s: &AppSettings) -> Result<()> {
        let folders_joined = s.music_folders.join("\n");
        self.set_setting("music_folders", &folders_joined)?;
        self.set_setting("theme", s.theme.as_str())?;
        self.set_setting("default_volume", &format!("{:.3}", s.default_volume.clamp(0.0, 1.0)))?;
        self.set_setting("lyrics_offset_ms", &s.lyrics_offset_ms.to_string())?;
        self.set_setting("show_lrc_metadata", if s.show_lrc_metadata { "true" } else { "false" })?;
        self.set_setting("ui_intensity", s.ui_intensity.as_str())?;
        self.set_setting("gapless_playback", if s.gapless_playback { "true" } else { "false" })?;
        self.set_setting("shuffle", if s.shuffle { "true" } else { "false" })?;
        self.set_setting("repeat_mode", s.repeat_mode.as_str())?;
        if let Some(id) = s.last_track_id {
            self.set_setting("last_track_id", &id.to_string())?;
        }
        Ok(())
    }
}
