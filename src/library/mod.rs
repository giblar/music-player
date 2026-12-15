use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::UNIX_EPOCH;

use crate::db::Database;
use crate::metadata;

/// Target audio extensions supported for library scanning (PRD 5.3).
pub const SUPPORTED_EXTENSIONS: &[&str] = &[
    "mp3", "flac", "wav", "ogg", "oga", "opus", "aac", "m4a", "aiff", "aif", "alac", "wma", "ape",
];

pub fn is_supported_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| SUPPORTED_EXTENSIONS.contains(&e.to_lowercase().as_str()))
        .unwrap_or(false)
}

#[derive(Debug, Clone)]
pub enum ScanProgress {
    Started { total_files: usize },
    Progress { processed: usize, total: usize, current_file: String },
    Finished { added_or_updated: usize, skipped_unchanged: usize, failed: usize, marked_unavailable: usize },
    Error(String),
}

/// Spawns a background worker thread to recursively scan `folders` without blocking the UI thread.
/// Original files are never moved, renamed, or modified.
pub fn spawn_library_scan(db: Database, folders: Vec<String>) -> Receiver<ScanProgress> {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let mut discovered_files: Vec<PathBuf> = Vec::new();
        for folder in &folders {
            let root = Path::new(folder);
            if root.is_dir() {
                collect_audio_files_recursive(root, &mut discovered_files);
            }
        }

        let total = discovered_files.len();
        let _ = tx.send(ScanProgress::Started { total_files: total });

        let existing_mtimes = match db.get_existing_track_mtimes() {
            Ok(m) => m,
            Err(e) => {
                let _ = tx.send(ScanProgress::Error(format!("Database read error: {}", e)));
                return;
            }
        };

        let mut present_paths: HashSet<String> = HashSet::with_capacity(total);
        let mut added_or_updated = 0usize;
        let mut skipped_unchanged = 0usize;
        let mut failed = 0usize;

        for (idx, path) in discovered_files.into_iter().enumerate() {
            let abs = fs::canonicalize(&path).unwrap_or(path);
            let abs_str = abs.to_string_lossy().to_string();
            present_paths.insert(abs_str.clone());

            let mtime = fs::metadata(&abs)
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);

            if let Some(&prev_mtime) = existing_mtimes.get(&abs_str) {
                if prev_mtime == mtime && mtime != 0 {
                    skipped_unchanged += 1;
                    if idx % 20 == 0 || idx + 1 == total {
                        let _ = tx.send(ScanProgress::Progress {
                            processed: idx + 1,
                            total,
                            current_file: abs_str,
                        });
                    }
                    continue;
                }
            }

            match metadata::extract_track_metadata(&abs) {
                Ok(new_track) => {
                    if let Err(err) = db.upsert_track(&new_track) {
                        eprintln!("[scanner] Failed to save {}: {}", abs_str, err);
                        failed += 1;
                    } else {
                        added_or_updated += 1;
                    }
                }
                Err(err) => {
                    // Gracefully skip corrupt or unreadable files without crashing
                    eprintln!("[scanner] Failed to read metadata for {}: {}", abs_str, err);
                    failed += 1;
                }
            }

            if idx % 5 == 0 || idx + 1 == total {
                let _ = tx.send(ScanProgress::Progress {
                    processed: idx + 1,
                    total,
                    current_file: abs_str,
                });
            }
        }

        let marked_unavailable = db.sync_track_availability(&present_paths).unwrap_or(0);
        let _ = tx.send(ScanProgress::Finished {
            added_or_updated,
            skipped_unchanged,
            failed,
            marked_unavailable,
        });
    });

    rx
}

fn collect_audio_files_recursive(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            // Skip hidden directories like .git or .Trash
            let is_hidden = path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with('.'))
                .unwrap_or(false);
            if !is_hidden {
                collect_audio_files_recursive(&path, out);
            }
        } else if path.is_file() && is_supported_audio_file(&path) {
            out.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::AudioEngine;
    use crate::lyrics::LyricsManager;
    use crate::models::{SortField, SortOrder};
    use std::io::Write;

    /// Generates a minimal valid 1-second 44.1kHz 16-bit mono PCM WAV file.
    fn write_test_wav(path: &Path) {
        let sample_rate: u32 = 44100;
        let num_channels: u16 = 1;
        let bits_per_sample: u16 = 16;
        let num_samples: u32 = sample_rate; // 1 second
        let data_size = num_samples * (num_channels as u32) * (bits_per_sample as u32 / 8);
        let byte_rate = sample_rate * (num_channels as u32) * (bits_per_sample as u32 / 8);
        let block_align = num_channels * (bits_per_sample / 8);

        let mut f = fs::File::create(path).unwrap();
        f.write_all(b"RIFF").unwrap();
        f.write_all(&(36 + data_size).to_le_bytes()).unwrap();
        f.write_all(b"WAVE").unwrap();
        f.write_all(b"fmt ").unwrap();
        f.write_all(&16u32.to_le_bytes()).unwrap();
        f.write_all(&1u16.to_le_bytes()).unwrap(); // PCM
        f.write_all(&num_channels.to_le_bytes()).unwrap();
        f.write_all(&sample_rate.to_le_bytes()).unwrap();
        f.write_all(&byte_rate.to_le_bytes()).unwrap();
        f.write_all(&block_align.to_le_bytes()).unwrap();
        f.write_all(&bits_per_sample.to_le_bytes()).unwrap();
        f.write_all(b"data").unwrap();
        f.write_all(&data_size.to_le_bytes()).unwrap();
        // Silence samples
        let zeros = vec![0u8; data_size as usize];
        f.write_all(&zeros).unwrap();
    }

    #[test]
    fn test_end_to_end_scan_lyrics_and_gstreamer_probe() {
        let tmp_dir = std::env::temp_dir().join(format!(
            "muse_e2e_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&tmp_dir);
        fs::create_dir_all(&tmp_dir).unwrap();

        let wav_path = tmp_dir.join("hello_muse.wav");
        let lrc_path = tmp_dir.join("hello_muse.lrc");
        let corrupt_path = tmp_dir.join("corrupt.mp3");
        write_test_wav(&wav_path);
        fs::write(&lrc_path, "[00:00.20]Hello Muse\n[00:00.80]Second Line\n").unwrap();
        fs::write(&corrupt_path, b"not a real mp3 file").unwrap();

        let db = Database::open_in_memory().unwrap();
        let rx = spawn_library_scan(db.clone(), vec![tmp_dir.to_string_lossy().to_string()]);

        let mut finished = None;
        for msg in rx {
            if let ScanProgress::Finished {
                added_or_updated,
                failed,
                marked_unavailable,
                ..
            } = msg
            {
                finished = Some((added_or_updated, failed, marked_unavailable));
            }
        }
        let (added, failed, unavailable) = finished.expect("scan must finish");
        assert_eq!(added, 1, "valid WAV should be added");
        assert_eq!(failed, 1, "corrupt MP3 should be skipped without crashing");
        assert_eq!(unavailable, 0);

        let tracks = db.list_tracks(SortField::Title, SortOrder::Asc, Some("hello_muse")).unwrap();
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].format, "WAV");
        assert_eq!(tracks[0].sample_rate, Some(44100));
        assert!(tracks[0].duration_ms >= 900);
        assert!(tracks[0].is_available);

        // Verify lyrics discovery + sync for scanned track
        let mut lm = LyricsManager::new();
        let lyrics = lm.get_for_track(&tracks[0].file_path).expect("should find .lrc");
        assert!(lyrics.is_synchronized);
        assert_eq!(lyrics.active_line_index(250, 0), Some(0));
        assert_eq!(lyrics.active_line_index(850, 0), Some(1));

        // Remove WAV and rescan -> must be marked unavailable
        fs::remove_file(&wav_path).unwrap();
        let rx2 = spawn_library_scan(db.clone(), vec![tmp_dir.to_string_lossy().to_string()]);
        for _ in rx2 {}
        let tracks_after = db.list_tracks(SortField::Title, SortOrder::Asc, None).unwrap();
        assert_eq!(tracks_after.len(), 1);
        assert!(!tracks_after[0].is_available);

        // Probe GStreamer decoders and engine initialization
        let formats = AudioEngine::probe_supported_formats();
        assert!(!formats.is_empty());
        let engine = AudioEngine::new(0.5, true).expect("GStreamer AudioEngine should initialize");
        assert_eq!(engine.volume(), 0.5);

        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
