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
