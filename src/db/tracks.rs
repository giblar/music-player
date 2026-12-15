use anyhow::{Context, Result};
use rusqlite::{OptionalExtension, Row, params};
use std::collections::HashSet;

use crate::db::Database;
use crate::models::{
    AlbumSummary, ArtistSummary, NewTrack, SortField, SortOrder, Track, current_unix_timestamp,
};

fn row_to_track(row: &Row<'_>) -> rusqlite::Result<Track> {
    Ok(Track {
        id: row.get(0)?,
        file_path: row.get(1)?,
        title: row.get(2)?,
        artist: row.get(3)?,
        album: row.get(4)?,
        album_artist: row.get(5)?,
        genre: row.get(6)?,
        duration_ms: row.get(7)?,
        track_number: row.get(8)?,
        release_year: row.get(9)?,
        format: row.get(10)?,
        bitrate: row.get(11)?,
        sample_rate: row.get(12)?,
        artwork_path: row.get(13)?,
        date_added: row.get(14)?,
        last_modified: row.get(15)?,
        is_available: row.get::<_, i64>(16)? != 0,
    })
}

const TRACK_SELECT_COLS: &str = "
    t.id, t.file_path, t.title, t.artist, t.album, t.album_artist, t.genre,
    t.duration, t.track_number, t.release_year, t.format, t.bitrate, t.sample_rate,
    t.artwork_path, t.date_added, t.last_modified, t.is_available
";

impl Database {
    /// Inserts a new track or updates an existing one matched by `file_path`.
    /// Never duplicates already registered files.
    pub fn upsert_track(&self, track: &NewTrack) -> Result<i64> {
        let now = current_unix_timestamp();
        self.with_conn(|conn| {
            conn.execute(
                "
                INSERT INTO tracks (
                    file_path, title, artist, album, album_artist, genre,
                    duration, track_number, release_year, format, bitrate,
                    sample_rate, artwork_path, date_added, last_modified, is_available
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, 1)
                ON CONFLICT(file_path) DO UPDATE SET
                    title = excluded.title,
                    artist = excluded.artist,
                    album = excluded.album,
                    album_artist = excluded.album_artist,
                    genre = excluded.genre,
                    duration = excluded.duration,
                    track_number = excluded.track_number,
                    release_year = excluded.release_year,
                    format = excluded.format,
                    bitrate = excluded.bitrate,
                    sample_rate = excluded.sample_rate,
                    artwork_path = excluded.artwork_path,
                    last_modified = excluded.last_modified,
                    is_available = 1
                ",
                params![
                    track.file_path,
                    track.title,
                    track.artist,
                    track.album,
                    track.album_artist,
                    track.genre,
                    track.duration_ms,
                    track.track_number,
                    track.release_year,
                    track.format,
                    track.bitrate,
                    track.sample_rate,
                    track.artwork_path,
                    now,
                    track.last_modified,
                ],
            )
            .context("Failed to upsert track")?;

            let id: i64 = conn.query_row(
                "SELECT id FROM tracks WHERE file_path = ?1",
                params![track.file_path],
                |row| row.get(0),
            )?;
            Ok(id)
        })
    }

    /// Returns `(file_path, last_modified)` for all tracks in DB to allow incremental scanning.
    pub fn get_existing_track_mtimes(&self) -> Result<std::collections::HashMap<String, i64>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare("SELECT file_path, last_modified FROM tracks")?;
            let rows = stmt.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })?;
            let mut map = std::collections::HashMap::new();
            for row in rows {
                let (path, mtime) = row?;
                map.insert(path, mtime);
            }
            Ok(map)
        })
    }

    /// Marks tracks whose `file_path` is not in `present_paths` as unavailable (`is_available = 0`),
    /// and ensures those in `present_paths` are marked available (`is_available = 1`).
    pub fn sync_track_availability(&self, present_paths: &HashSet<String>) -> Result<usize> {
        self.with_conn(|conn| {
            let tx = conn.transaction()?;
            let mut marked_unavailable = 0usize;
            {
                let mut stmt = tx.prepare("SELECT id, file_path, is_available FROM tracks")?;
                let rows: Vec<(i64, String, bool)> = stmt
                    .query_map([], |row| {
                        Ok((
                            row.get::<_, i64>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, i64>(2)? != 0,
                        ))
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()?;

                for (id, path, was_available) in rows {
                    let is_now_available = present_paths.contains(&path);
                    if was_available && !is_now_available {
                        tx.execute("UPDATE tracks SET is_available = 0 WHERE id = ?1", params![id])?;
                        marked_unavailable += 1;
                    } else if !was_available && is_now_available {
                        tx.execute("UPDATE tracks SET is_available = 1 WHERE id = ?1", params![id])?;
                    }
                }
            }
            tx.commit()?;
            Ok(marked_unavailable)
        })
    }

    pub fn get_track_by_id(&self, track_id: i64) -> Result<Option<Track>> {
        self.with_conn(|conn| {
            let sql = format!("SELECT {TRACK_SELECT_COLS} FROM tracks t WHERE t.id = ?1");
            conn.query_row(&sql, params![track_id], row_to_track)
                .optional()
                .context("Failed to fetch track by id")
        })
    }

    pub fn list_tracks(
        &self,
        sort_field: SortField,
        sort_order: SortOrder,
        search_query: Option<&str>,
    ) -> Result<Vec<Track>> {
        let dir = match sort_order {
            SortOrder::Asc => "ASC",
            SortOrder::Desc => "DESC",
        };
        let order_col = sort_field.sql_column();

        self.with_conn(|conn| {
            let query = search_query.map(str::trim).filter(|q| !q.is_empty());
            if let Some(q) = query {
                let pattern = format!("%{}%", q.to_lowercase());
                let sql = format!(
                    "SELECT {TRACK_SELECT_COLS} FROM tracks t
                     WHERE LOWER(t.title) LIKE ?1
                        OR LOWER(t.artist) LIKE ?1
                        OR LOWER(t.album) LIKE ?1
                        OR LOWER(COALESCE(t.genre, '')) LIKE ?1
                     ORDER BY {order_col} {dir}"
                );
                let mut stmt = conn.prepare(&sql)?;
                let tracks = stmt
                    .query_map(params![pattern], row_to_track)?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                Ok(tracks)
            } else {
                let sql = format!(
                    "SELECT {TRACK_SELECT_COLS} FROM tracks t ORDER BY {order_col} {dir}"
                );
                let mut stmt = conn.prepare(&sql)?;
                let tracks = stmt
                    .query_map([], row_to_track)?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                Ok(tracks)
            }
        })
    }

    pub fn list_albums(&self) -> Result<Vec<AlbumSummary>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "
                SELECT
                    CASE WHEN TRIM(album) = '' THEN 'Unknown Album' ELSE album END AS album_name,
                    COALESCE(NULLIF(TRIM(album_artist), ''), NULLIF(TRIM(artist), ''), 'Unknown Artist') AS display_artist,
                    MAX(release_year) AS year,
                    COUNT(*) AS track_count,
                    MAX(artwork_path) AS artwork_path
                FROM tracks
                WHERE is_available = 1
                GROUP BY LOWER(album_name)
                ORDER BY LOWER(album_name) ASC
                ",
            )?;
            let rows = stmt
                .query_map([], |row| {
                    Ok(AlbumSummary {
                        album: row.get(0)?,
                        artist: row.get(1)?,
                        release_year: row.get(2)?,
                        track_count: row.get(3)?,
                        artwork_path: row.get(4)?,
                    })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(rows)
        })
    }

    pub fn list_tracks_by_album(&self, album: &str) -> Result<Vec<Track>> {
        self.with_conn(|conn| {
            let sql = format!(
                "SELECT {TRACK_SELECT_COLS} FROM tracks t
                 WHERE LOWER(CASE WHEN TRIM(t.album) = '' THEN 'Unknown Album' ELSE t.album END) = LOWER(?1)
                 ORDER BY COALESCE(t.track_number, 9999) ASC, LOWER(t.title) ASC"
            );
            let mut stmt = conn.prepare(&sql)?;
            let tracks = stmt
                .query_map(params![album], row_to_track)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(tracks)
        })
    }

    pub fn list_artists(&self) -> Result<Vec<ArtistSummary>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "
                SELECT
                    CASE WHEN TRIM(artist) = '' THEN 'Unknown Artist' ELSE artist END AS artist_name,
                    COUNT(*) AS track_count,
                    COUNT(DISTINCT LOWER(album)) AS album_count
                FROM tracks
                WHERE is_available = 1
                GROUP BY LOWER(artist_name)
                ORDER BY LOWER(artist_name) ASC
                ",
            )?;
            let rows = stmt
                .query_map([], |row| {
                    Ok(ArtistSummary {
                        artist: row.get(0)?,
                        track_count: row.get(1)?,
                        album_count: row.get(2)?,
                    })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(rows)
        })
    }

    pub fn list_tracks_by_artist(&self, artist: &str) -> Result<Vec<Track>> {
        self.with_conn(|conn| {
            let sql = format!(
                "SELECT {TRACK_SELECT_COLS} FROM tracks t
                 WHERE LOWER(CASE WHEN TRIM(t.artist) = '' THEN 'Unknown Artist' ELSE t.artist END) = LOWER(?1)
                 ORDER BY LOWER(t.album) ASC, COALESCE(t.track_number, 9999) ASC, LOWER(t.title) ASC"
            );
            let mut stmt = conn.prepare(&sql)?;
            let tracks = stmt
                .query_map(params![artist], row_to_track)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(tracks)
        })
    }

    pub fn recently_added_tracks(&self, limit: i64) -> Result<Vec<Track>> {
        self.with_conn(|conn| {
            let sql = format!(
                "SELECT {TRACK_SELECT_COLS} FROM tracks t
                 WHERE t.is_available = 1
                 ORDER BY t.date_added DESC, t.id DESC
                 LIMIT ?1"
            );
            let mut stmt = conn.prepare(&sql)?;
            let tracks = stmt
                .query_map(params![limit], row_to_track)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(tracks)
        })
    }

    pub fn recently_played_tracks(&self, limit: i64) -> Result<Vec<Track>> {
        self.with_conn(|conn| {
            let sql = format!(
                "SELECT {TRACK_SELECT_COLS}
                 FROM tracks t
                 INNER JOIN (
                     SELECT track_id, MAX(played_at) AS last_played
                     FROM playback_history
                     GROUP BY track_id
                 ) h ON h.track_id = t.id
                 WHERE t.is_available = 1
                 ORDER BY h.last_played DESC
                 LIMIT ?1"
            );
            let mut stmt = conn.prepare(&sql)?;
            let tracks = stmt
                .query_map(params![limit], row_to_track)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(tracks)
        })
    }

    pub fn most_played_tracks(&self, limit: i64) -> Result<Vec<Track>> {
        self.with_conn(|conn| {
            let sql = format!(
                "SELECT {TRACK_SELECT_COLS}
                 FROM tracks t
                 INNER JOIN (
                     SELECT track_id, COUNT(*) AS play_count, MAX(played_at) AS last_played
                     FROM playback_history
                     GROUP BY track_id
                 ) h ON h.track_id = t.id
                 WHERE t.is_available = 1
                 ORDER BY h.play_count DESC, h.last_played DESC
                 LIMIT ?1"
            );
            let mut stmt = conn.prepare(&sql)?;
            let tracks = stmt
                .query_map(params![limit], row_to_track)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(tracks)
        })
    }

    pub fn track_count(&self) -> Result<i64> {
        self.with_conn(|conn| {
            let count: i64 =
                conn.query_row("SELECT COUNT(*) FROM tracks WHERE is_available = 1", [], |r| {
                    r.get(0)
                })?;
            Ok(count)
        })
    }
}
