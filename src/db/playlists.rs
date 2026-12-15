use anyhow::{Context, Result};
use rusqlite::params;

use crate::db::Database;
use crate::models::{Playlist, Track, current_unix_timestamp};

impl Database {
    pub fn create_playlist(&self, name: &str) -> Result<i64> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            anyhow::bail!("Playlist name cannot be empty");
        }
        let now = current_unix_timestamp();
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO playlists (name, created_at, updated_at) VALUES (?1, ?2, ?3)",
                params![trimmed, now, now],
            )
            .context("Failed to create playlist")?;
            Ok(conn.last_insert_rowid())
        })
    }

    pub fn rename_playlist(&self, playlist_id: i64, new_name: &str) -> Result<()> {
        let trimmed = new_name.trim();
        if trimmed.is_empty() {
            anyhow::bail!("Playlist name cannot be empty");
        }
        let now = current_unix_timestamp();
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE playlists SET name = ?1, updated_at = ?2 WHERE id = ?3",
                params![trimmed, now, playlist_id],
            )
            .context("Failed to rename playlist")?;
            Ok(())
        })
    }

    pub fn delete_playlist(&self, playlist_id: i64) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute("DELETE FROM playlists WHERE id = ?1", params![playlist_id])
                .context("Failed to delete playlist")?;
            Ok(())
        })
    }

    pub fn list_playlists(&self) -> Result<Vec<Playlist>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "
                SELECT p.id, p.name, p.created_at, p.updated_at, COUNT(pt.id) AS track_count
                FROM playlists p
                LEFT JOIN playlist_tracks pt ON pt.playlist_id = p.id
                GROUP BY p.id
                ORDER BY p.updated_at DESC, LOWER(p.name) ASC
                ",
            )?;
            let rows = stmt
                .query_map([], |row| {
                    Ok(Playlist {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        created_at: row.get(2)?,
                        updated_at: row.get(3)?,
                        track_count: row.get(4)?,
                    })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(rows)
        })
    }

    pub fn add_track_to_playlist(&self, playlist_id: i64, track_id: i64) -> Result<()> {
        let now = current_unix_timestamp();
        self.with_conn(|conn| {
            let next_pos: i64 = conn.query_row(
                "SELECT COALESCE(MAX(position) + 1, 0) FROM playlist_tracks WHERE playlist_id = ?1",
                params![playlist_id],
                |row| row.get(0),
            )?;
            conn.execute(
                "INSERT INTO playlist_tracks (playlist_id, track_id, position) VALUES (?1, ?2, ?3)",
                params![playlist_id, track_id, next_pos],
            )?;
            conn.execute(
                "UPDATE playlists SET updated_at = ?1 WHERE id = ?2",
                params![now, playlist_id],
            )?;
            Ok(())
        })
    }

    pub fn remove_track_from_playlist(&self, playlist_id: i64, position: usize) -> Result<()> {
        let now = current_unix_timestamp();
        self.with_conn(|conn| {
            let tx = conn.transaction()?;
            tx.execute(
                "DELETE FROM playlist_tracks WHERE playlist_id = ?1 AND position = ?2",
                params![playlist_id, position as i64],
            )?;
            // Re-compact positions
            let ids: Vec<i64> = {
                let mut stmt = tx.prepare(
                    "SELECT id FROM playlist_tracks WHERE playlist_id = ?1 ORDER BY position ASC, id ASC",
                )?;
                stmt.query_map(params![playlist_id], |r| r.get(0))?
                    .collect::<rusqlite::Result<Vec<_>>>()?
            };
            for (idx, row_id) in ids.into_iter().enumerate() {
                tx.execute(
                    "UPDATE playlist_tracks SET position = ?1 WHERE id = ?2",
                    params![idx as i64, row_id],
                )?;
            }
            tx.execute(
                "UPDATE playlists SET updated_at = ?1 WHERE id = ?2",
                params![now, playlist_id],
            )?;
            tx.commit()?;
            Ok(())
        })
    }

    pub fn reorder_playlist_track(
        &self,
        playlist_id: i64,
        from_pos: usize,
        to_pos: usize,
    ) -> Result<()> {
        if from_pos == to_pos {
            return Ok(());
        }
        let now = current_unix_timestamp();
        self.with_conn(|conn| {
            let tx = conn.transaction()?;
            let mut ids: Vec<i64> = {
                let mut stmt = tx.prepare(
                    "SELECT id FROM playlist_tracks WHERE playlist_id = ?1 ORDER BY position ASC, id ASC",
                )?;
                stmt.query_map(params![playlist_id], |r| r.get(0))?
                    .collect::<rusqlite::Result<Vec<_>>>()?
            };
            if from_pos >= ids.len() || to_pos >= ids.len() {
                return Ok(());
            }
            let item = ids.remove(from_pos);
            ids.insert(to_pos, item);
            for (idx, row_id) in ids.into_iter().enumerate() {
                tx.execute(
                    "UPDATE playlist_tracks SET position = ?1 WHERE id = ?2",
                    params![idx as i64, row_id],
                )?;
            }
            tx.execute(
                "UPDATE playlists SET updated_at = ?1 WHERE id = ?2",
                params![now, playlist_id],
            )?;
            tx.commit()?;
            Ok(())
        })
    }

    pub fn get_playlist_tracks(&self, playlist_id: i64) -> Result<Vec<Track>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "
                SELECT
                    t.id, t.file_path, t.title, t.artist, t.album, t.album_artist, t.genre,
                    t.duration, t.track_number, t.release_year, t.format, t.bitrate, t.sample_rate,
                    t.artwork_path, t.date_added, t.last_modified, t.is_available
                FROM playlist_tracks pt
                INNER JOIN tracks t ON t.id = pt.track_id
                WHERE pt.playlist_id = ?1
                ORDER BY pt.position ASC, pt.id ASC
                ",
            )?;
            let tracks = stmt
                .query_map(params![playlist_id], |row| {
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
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(tracks)
        })
    }
}
