use crate::models::{RepeatMode, Track};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct PlaybackQueue {
    tracks: Vec<Track>,
    original_tracks: Vec<Track>,
    current_index: Option<usize>,
    shuffle: bool,
    repeat_mode: RepeatMode,
}

impl Default for PlaybackQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl PlaybackQueue {
    pub fn new() -> Self {
        Self {
            tracks: Vec::new(),
            original_tracks: Vec::new(),
            current_index: None,
            shuffle: false,
            repeat_mode: RepeatMode::Off,
        }
    }

    pub fn set_queue(&mut self, tracks: Vec<Track>, start_index: usize) {
        self.original_tracks = tracks.clone();
        if tracks.is_empty() {
            self.tracks.clear();
            self.current_index = None;
            return;
        }
        let clamped_idx = start_index.min(tracks.len() - 1);
        if self.shuffle {
            let selected = tracks[clamped_idx].clone();
            let mut rest: Vec<Track> = tracks
                .into_iter()
                .enumerate()
                .filter(|&(i, _)| i != clamped_idx)
                .map(|(_, t)| t)
                .collect();
            fisher_yates_shuffle(&mut rest);
            let mut shuffled = Vec::with_capacity(rest.len() + 1);
            shuffled.push(selected);
            shuffled.extend(rest);
            self.tracks = shuffled;
            self.current_index = Some(0);
        } else {
            self.tracks = tracks;
            self.current_index = Some(clamped_idx);
        }
    }

    pub fn current(&self) -> Option<&Track> {
        self.current_index.and_then(|i| self.tracks.get(i))
    }

    pub fn current_index(&self) -> Option<usize> {
        self.current_index
    }

    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }

    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }

    pub fn shuffle(&self) -> bool {
        self.shuffle
    }

    pub fn repeat_mode(&self) -> RepeatMode {
        self.repeat_mode
    }

    pub fn set_repeat_mode(&mut self, mode: RepeatMode) {
        self.repeat_mode = mode;
    }

    pub fn set_shuffle(&mut self, enabled: bool) {
        if self.shuffle == enabled {
            return;
        }
        self.shuffle = enabled;
        let current_id = self.current().map(|t| t.id);

        if enabled {
            if self.original_tracks.is_empty() {
                return;
            }
            let mut remaining = self.original_tracks.clone();
            let current_track = current_id.and_then(|id| {
                remaining
                    .iter()
                    .position(|t| t.id == id)
                    .map(|pos| remaining.remove(pos))
            });
            fisher_yates_shuffle(&mut remaining);
            let mut new_order = Vec::with_capacity(self.original_tracks.len());
            if let Some(curr) = current_track {
                new_order.push(curr);
                new_order.extend(remaining);
                self.current_index = Some(0);
            } else {
                new_order.extend(remaining);
                self.current_index = if new_order.is_empty() { None } else { Some(0) };
            }
            self.tracks = new_order;
        } else {
            self.tracks = self.original_tracks.clone();
            self.current_index = current_id
                .and_then(|id| self.tracks.iter().position(|t| t.id == id))
                .or_else(|| if self.tracks.is_empty() { None } else { Some(0) });
        }
    }

    /// Returns the next track that would play on automatic progression (for gapless preloading).
    pub fn peek_next_auto(&self) -> Option<&Track> {
        let idx = self.current_index?;
        match self.repeat_mode {
            RepeatMode::One => self.tracks.get(idx),
            RepeatMode::All => {
                if self.tracks.is_empty() {
                    None
                } else {
                    self.tracks.get((idx + 1) % self.tracks.len())
                }
            }
            RepeatMode::Off => self.tracks.get(idx + 1),
        }
    }

    /// Advances index for automatic end-of-track progression.
    pub fn advance_auto(&mut self) -> Option<&Track> {
        let idx = self.current_index?;
        match self.repeat_mode {
            RepeatMode::One => self.tracks.get(idx),
            RepeatMode::All => {
                if self.tracks.is_empty() {
                    return None;
                }
                let next = (idx + 1) % self.tracks.len();
                self.current_index = Some(next);
                self.tracks.get(next)
            }
            RepeatMode::Off => {
                if idx + 1 < self.tracks.len() {
                    self.current_index = Some(idx + 1);
                    self.tracks.get(idx + 1)
                } else {
                    None
                }
            }
        }
    }

    /// Advances index for manual "Next Track" click (ignores Repeat One).
    pub fn next_manual(&mut self) -> Option<&Track> {
        let idx = self.current_index?;
        if self.tracks.is_empty() {
            return None;
        }
        if idx + 1 < self.tracks.len() {
            self.current_index = Some(idx + 1);
            self.tracks.get(idx + 1)
        } else if self.repeat_mode == RepeatMode::All {
            self.current_index = Some(0);
            self.tracks.get(0)
        } else {
            None
        }
    }

    /// Moves to previous track.
    pub fn prev_manual(&mut self) -> Option<&Track> {
        let idx = self.current_index?;
        if self.tracks.is_empty() {
            return None;
        }
        if idx > 0 {
            self.current_index = Some(idx - 1);
            self.tracks.get(idx - 1)
        } else if self.repeat_mode == RepeatMode::All {
            let last = self.tracks.len() - 1;
            self.current_index = Some(last);
            self.tracks.get(last)
        } else {
            self.tracks.get(0)
        }
    }

    pub fn jump_to(&mut self, index: usize) -> Option<&Track> {
        if index < self.tracks.len() {
            self.current_index = Some(index);
            self.tracks.get(index)
        } else {
            None
        }
    }

    pub fn append(&mut self, track: Track) {
        self.original_tracks.push(track.clone());
        self.tracks.push(track);
        if self.current_index.is_none() {
            self.current_index = Some(0);
        }
    }
}

fn fisher_yates_shuffle<T>(slice: &mut [T]) {
    if slice.len() <= 1 {
        return;
    }
    let mut state = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9e3779b97f4a7c15);
    if state == 0 {
        state = 0xdeadbeefcafebabe;
    }

    for i in (1..slice.len()).rev() {
        // xorshift64*
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        let rand = state.wrapping_mul(0x2545F4914F6CDD1D);
        let j = (rand as usize) % (i + 1);
        slice.swap(i, j);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dummy_track(id: i64) -> Track {
        Track {
            id,
            file_path: format!("/music/{}.flac", id),
            title: format!("Track {}", id),
            artist: "Artist".into(),
            album: "Album".into(),
            album_artist: None,
            genre: None,
            duration_ms: 180_000,
            track_number: Some(id as i32),
            release_year: None,
            format: "FLAC".into(),
            bitrate: None,
            sample_rate: None,
            artwork_path: None,
            date_added: 0,
            last_modified: 0,
            is_available: true,
        }
    }

    #[test]
    fn test_queue_navigation_and_modes() {
        let mut q = PlaybackQueue::new();
        q.set_queue(vec![dummy_track(1), dummy_track(2), dummy_track(3)], 0);
        assert_eq!(q.current().unwrap().id, 1);
        assert_eq!(q.advance_auto().unwrap().id, 2);
        assert_eq!(q.advance_auto().unwrap().id, 3);
        assert!(q.advance_auto().is_none());

        q.set_repeat_mode(RepeatMode::All);
        assert_eq!(q.advance_auto().unwrap().id, 1);

        q.set_repeat_mode(RepeatMode::One);
        assert_eq!(q.advance_auto().unwrap().id, 1);
        assert_eq!(q.next_manual().unwrap().id, 2);

        q.set_shuffle(true);
        assert_eq!(q.current().unwrap().id, 2);
        q.set_shuffle(false);
        assert_eq!(q.current().unwrap().id, 2);
        assert_eq!(q.tracks()[0].id, 1);
    }
}
