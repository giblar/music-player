use gtk4::gdk;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::mpsc::Receiver;
use std::time::Instant;

use crate::audio::AudioEngine;
use crate::audio::queue::PlaybackQueue;
use crate::db::Database;
use crate::library::ScanProgress;
use crate::lyrics::LyricsManager;
use crate::models::{AppSettings, SortField, SortOrder, Track};

pub struct AppStateInner {
    pub db: Database,
    pub settings: AppSettings,
    pub audio: AudioEngine,
    pub queue: PlaybackQueue,
    pub lyrics: LyricsManager,
    pub artwork_cache: HashMap<String, gdk::Texture>,
    pub active_scan: Option<Receiver<ScanProgress>>,
    pub sort_field: SortField,
    pub sort_order: SortOrder,
    pub search_query: String,
    pub library_grid_mode: bool,
    pub selected_playlist_id: Option<i64>,
    pub is_seeking: bool,
    pub track_started_at: Option<Instant>,
    pub last_recorded_track_id: Option<i64>,
}

pub type SharedState = Rc<RefCell<AppStateInner>>;

#[derive(Clone)]
pub struct UiCallbacks {
    pub play_tracks: Rc<dyn Fn(Vec<Track>, usize)>,
    pub open_playlist: Rc<dyn Fn(i64)>,
    pub open_now_playing: Rc<dyn Fn()>,
    pub refresh_views: Rc<dyn Fn()>,
    pub start_scan: Rc<dyn Fn()>,
    pub show_toast: Rc<dyn Fn(String)>,
    pub apply_theme: Rc<dyn Fn()>,
    pub add_to_playlist: Rc<dyn Fn(Track)>,
}

impl AppStateInner {
    pub fn new(db: Database, settings: AppSettings, audio: AudioEngine) -> Self {
        let mut queue = PlaybackQueue::new();
        queue.set_shuffle(settings.shuffle);
        queue.set_repeat_mode(settings.repeat_mode);

        Self {
            db,
            settings,
            audio,
            queue,
            lyrics: LyricsManager::new(),
            artwork_cache: HashMap::new(),
            active_scan: None,
            sort_field: SortField::Title,
            sort_order: SortOrder::Asc,
            search_query: String::new(),
            library_grid_mode: false,
            selected_playlist_id: None,
            is_seeking: false,
            track_started_at: None,
            last_recorded_track_id: None,
        }
    }

    /// Plays `tracks[start_index]`, updates the queue, preloads gapless next track,
    /// and persists playback history & last track id.
    pub fn play_queue(&mut self, tracks: Vec<Track>, start_index: usize) -> Result<Track, String> {
        self.flush_current_history();
        self.queue.set_queue(tracks, start_index);
        self.play_current_in_queue()
    }

    pub fn play_current_in_queue(&mut self) -> Result<Track, String> {
        let track = self
            .queue
            .current()
            .cloned()
            .ok_or_else(|| "Playback queue is empty".to_string())?;

        if !std::path::Path::new(&track.file_path).is_file() {
            return Err(format!("File unavailable: {}", track.file_path));
        }

        self.audio
            .play_file(&track.file_path)
            .map_err(|e| format!("Cannot play '{}': {}", track.display_title(), e))?;

        self.track_started_at = Some(Instant::now());
        self.last_recorded_track_id = Some(track.id);
        self.settings.last_track_id = Some(track.id);
        let _ = self.db.set_setting("last_track_id", &track.id.to_string());
        let _ = self.db.record_playback(track.id, 0);

        self.sync_gapless_next();
        Ok(track)
    }

    pub fn sync_gapless_next(&self) {
        if self.settings.gapless_playback {
            let next_path = self.queue.peek_next_auto().map(|t| t.file_path.as_str());
            self.audio.set_next_gapless_file(next_path);
        } else {
            self.audio.set_next_gapless_file(None);
        }
    }

    pub fn flush_current_history(&mut self) {
        if let (Some(track_id), Some(started)) = (self.last_recorded_track_id, self.track_started_at)
        {
            let elapsed_ms = started.elapsed().as_millis() as i64;
            if elapsed_ms >= 5_000 {
                let _ = self.db.record_playback(track_id, elapsed_ms);
            }
        }
        self.track_started_at = None;
    }
}
