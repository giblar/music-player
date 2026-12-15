pub mod playlists;
pub mod settings;
pub mod tracks;

use anyhow::{Context, Result};
use rusqlite::Connection;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Thread-safe handle to the SQLite database.
#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    /// Opens (or creates) the SQLite database at `path` and initializes the schema.
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)
            .with_context(|| format!("Failed to open SQLite database at {}", path.display()))?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.init_schema()?;
        Ok(db)
    }

    /// Opens an in-memory SQLite database (useful for unit tests).
    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory().context("Failed to open in-memory SQLite DB")?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.init_schema()?;
        Ok(db)
    }

    pub(crate) fn with_conn<F, T>(&self, f: F) -> Result<T>
    where
        F: FnOnce(&mut Connection) -> Result<T>,
    {
        let mut guard = self
            .conn
            .lock()
            .map_err(|e| anyhow::anyhow!("Database mutex poisoned: {}", e))?;
        f(&mut guard)
    }

    fn init_schema(&self) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute_batch(
                "
                PRAGMA foreign_keys = ON;
                PRAGMA journal_mode = WAL;
                PRAGMA synchronous = NORMAL;

                CREATE TABLE IF NOT EXISTS tracks (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    file_path TEXT NOT NULL UNIQUE,
                    title TEXT NOT NULL,
                    artist TEXT NOT NULL,
                    album TEXT NOT NULL,
                    album_artist TEXT,
                    genre TEXT,
                    duration INTEGER NOT NULL DEFAULT 0,
                    track_number INTEGER,
                    release_year INTEGER,
                    format TEXT NOT NULL,
                    bitrate INTEGER,
                    sample_rate INTEGER,
                    artwork_path TEXT,
                    date_added INTEGER NOT NULL,
                    last_modified INTEGER NOT NULL,
                    is_available INTEGER NOT NULL DEFAULT 1
                );

                CREATE TABLE IF NOT EXISTS playlists (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    name TEXT NOT NULL,
                    created_at INTEGER NOT NULL,
                    updated_at INTEGER NOT NULL
                );

                CREATE TABLE IF NOT EXISTS playlist_tracks (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    playlist_id INTEGER NOT NULL,
                    track_id INTEGER NOT NULL,
                    position INTEGER NOT NULL,
                    FOREIGN KEY (playlist_id) REFERENCES playlists(id) ON DELETE CASCADE,
                    FOREIGN KEY (track_id) REFERENCES tracks(id) ON DELETE CASCADE
                );

                CREATE TABLE IF NOT EXISTS playback_history (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    track_id INTEGER NOT NULL,
                    played_at INTEGER NOT NULL,
                    duration_played INTEGER NOT NULL DEFAULT 0,
                    FOREIGN KEY (track_id) REFERENCES tracks(id) ON DELETE CASCADE
                );

                CREATE TABLE IF NOT EXISTS settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );

                CREATE INDEX IF NOT EXISTS idx_tracks_title ON tracks(title);
                CREATE INDEX IF NOT EXISTS idx_tracks_artist ON tracks(artist);
                CREATE INDEX IF NOT EXISTS idx_tracks_album ON tracks(album);
                CREATE INDEX IF NOT EXISTS idx_tracks_genre ON tracks(genre);
                CREATE INDEX IF NOT EXISTS idx_tracks_date_added ON tracks(date_added DESC);
                CREATE INDEX IF NOT EXISTS idx_tracks_available ON tracks(is_available);
                CREATE INDEX IF NOT EXISTS idx_playlist_tracks_playlist_pos ON playlist_tracks(playlist_id, position);
                CREATE INDEX IF NOT EXISTS idx_playback_history_track ON playback_history(track_id);
                CREATE INDEX IF NOT EXISTS idx_playback_history_played_at ON playback_history(played_at DESC);
                ",
            )
            .context("Failed to initialize database schema")?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{NewTrack, SortField, SortOrder};

    fn sample_track(path: &str, title: &str, artist: &str, album: &str) -> NewTrack {
        NewTrack {
            file_path: path.to_string(),
            title: title.to_string(),
            artist: artist.to_string(),
            album: album.to_string(),
            album_artist: None,
            genre: Some("Rock".to_string()),
            duration_ms: 180_000,
            track_number: Some(1),
            release_year: Some(2024),
            format: "FLAC".to_string(),
            bitrate: Some(900),
            sample_rate: Some(44100),
            artwork_path: None,
            last_modified: 1_700_000_000,
        }
    }

    #[test]
    fn test_tracks_playlists_and_settings() -> Result<()> {
        let db = Database::open_in_memory()?;

        let id1 = db.upsert_track(&sample_track("/music/a.flac", "Alpha", "Band A", "Album 1"))?;
        let id2 = db.upsert_track(&sample_track("/music/b.flac", "Beta", "Band B", "Album 2"))?;
        // Upserting same file_path must not duplicate
        let id1_again = db.upsert_track(&sample_track("/music/a.flac", "Alpha Updated", "Band A", "Album 1"))?;
        assert_eq!(id1, id1_again);

        let all = db.list_tracks(SortField::Title, SortOrder::Asc, None)?;
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].title, "Alpha Updated");

        let search = db.list_tracks(SortField::Title, SortOrder::Asc, Some("beta"))?;
        assert_eq!(search.len(), 1);
        assert_eq!(search[0].id, id2);

        // Playlist operations
        let pl_id = db.create_playlist("Favorites")?;
        db.add_track_to_playlist(pl_id, id1)?;
        db.add_track_to_playlist(pl_id, id2)?;
        let pl_tracks = db.get_playlist_tracks(pl_id)?;
        assert_eq!(pl_tracks.len(), 2);
        assert_eq!(pl_tracks[0].id, id1);

        db.reorder_playlist_track(pl_id, 0, 1)?;
        let reordered = db.get_playlist_tracks(pl_id)?;
        assert_eq!(reordered[0].id, id2);
        assert_eq!(reordered[1].id, id1);

        // History
        db.record_playback(id2, 120_000)?;
        let recent = db.recently_played_tracks(10)?;
        assert_eq!(recent.len(), 1);
        assert_eq!(recent[0].id, id2);

        // Settings
        let mut s = db.load_settings()?;
        s.music_folders = vec!["/music".to_string()];
        s.lyrics_offset_ms = -250;
        db.save_settings(&s)?;
        let loaded = db.load_settings()?;
        assert_eq!(loaded.music_folders, vec!["/music".to_string()]);
        assert_eq!(loaded.lyrics_offset_ms, -250);

        Ok(())
    }
}
