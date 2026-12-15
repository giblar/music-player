pub mod queue;

use anyhow::{Context, Result};
use gstreamer as gst;
use gstreamer::glib;
use gstreamer::prelude::*;
use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackState {
    Stopped,
    Playing,
    Paused,
}

#[derive(Debug, Clone)]
pub enum AudioEvent {
    EndOfStream,
    GaplessTransition,
    Error(String),
    MissingCodec(String),
}

#[derive(Debug, Clone)]
pub struct FormatSupportStatus {
    pub format: &'static str,
    pub available: bool,
    pub detail: String,
}

pub struct AudioEngine {
    playbin: gst::Element,
    bus: gst::Bus,
    next_gapless_uri: Arc<Mutex<Option<String>>>,
    pending_events: Arc<Mutex<VecDeque<AudioEvent>>>,
    gapless_enabled: Arc<Mutex<bool>>,
    volume: f64,
    state: PlaybackState,
}

impl AudioEngine {
    pub fn new(initial_volume: f64, gapless_enabled: bool) -> Result<Self> {
        gst::init().context("Failed to initialize GStreamer")?;

        let playbin = gst::ElementFactory::make("playbin3")
            .build()
            .or_else(|_| gst::ElementFactory::make("playbin").build())
            .context("Failed to create GStreamer playbin3/playbin element")?;

        let vol = initial_volume.clamp(0.0, 1.0);
        playbin.set_property("volume", vol);

        let bus = playbin
            .bus()
            .context("Failed to retrieve GStreamer message bus")?;

        let next_gapless_uri: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let pending_events: Arc<Mutex<VecDeque<AudioEvent>>> =
            Arc::new(Mutex::new(VecDeque::new()));
        let gapless_flag = Arc::new(Mutex::new(gapless_enabled));

        // Connect about-to-finish signal for gapless playback between tracks
        let next_uri_clone = Arc::clone(&next_gapless_uri);
        let events_clone = Arc::clone(&pending_events);
        let gapless_clone = Arc::clone(&gapless_flag);
        playbin.connect("about-to-finish", false, move |values| {
            let enabled = gapless_clone.lock().map(|g| *g).unwrap_or(false);
            if !enabled {
                return None;
            }
            let next_uri = next_uri_clone
                .lock()
                .ok()
                .and_then(|mut guard| guard.take());
            if let Some(uri) = next_uri {
                if let Ok(elem) = values[0].get::<gst::Element>() {
                    elem.set_property("uri", &uri);
                    if let Ok(mut evs) = events_clone.lock() {
                        evs.push_back(AudioEvent::GaplessTransition);
                    }
                }
            }
            None
        });

        Ok(Self {
            playbin,
            bus,
            next_gapless_uri,
            pending_events,
            gapless_enabled: gapless_flag,
            volume: vol,
            state: PlaybackState::Stopped,
        })
    }

    pub fn set_gapless_enabled(&self, enabled: bool) {
        if let Ok(mut g) = self.gapless_enabled.lock() {
            *g = enabled;
        }
        if !enabled {
            if let Ok(mut u) = self.next_gapless_uri.lock() {
                *u = None;
            }
        }
    }

    /// Sets the next track path to be preloaded for gapless playback.
    pub fn set_next_gapless_file(&self, file_path: Option<&str>) {
        let uri = file_path.and_then(|p| path_to_uri(p).ok());
        if let Ok(mut guard) = self.next_gapless_uri.lock() {
            *guard = uri;
        }
    }

    pub fn play_file(&mut self, file_path: &str) -> Result<()> {
        let path = Path::new(file_path);
        if !path.is_file() {
            anyhow::bail!("Audio file not found: {}", file_path);
        }
        let uri = path_to_uri(file_path)?;

        // Reset pipeline cleanly before switching URI
        let _ = self.playbin.set_state(gst::State::Null);
        self.playbin.set_property("uri", &uri);
        self.playbin.set_property("volume", self.volume);
        self.playbin
            .set_state(gst::State::Playing)
            .context("Failed to start GStreamer playback")?;
        self.state = PlaybackState::Playing;
        Ok(())
    }

    pub fn pause(&mut self) -> Result<()> {
        if self.state == PlaybackState::Playing {
            self.playbin
                .set_state(gst::State::Paused)
                .context("Failed to pause playback")?;
            self.state = PlaybackState::Paused;
        }
        Ok(())
    }

    pub fn resume(&mut self) -> Result<()> {
        if self.state == PlaybackState::Paused {
            self.playbin
                .set_state(gst::State::Playing)
                .context("Failed to resume playback")?;
            self.state = PlaybackState::Playing;
        }
        Ok(())
    }

    pub fn stop(&mut self) {
        let _ = self.playbin.set_state(gst::State::Null);
        if let Ok(mut u) = self.next_gapless_uri.lock() {
            *u = None;
        }
        self.state = PlaybackState::Stopped;
    }

    pub fn seek_ms(&self, position_ms: u64) -> Result<()> {
        let pos = gst::ClockTime::from_mseconds(position_ms);
        self.playbin
            .seek_simple(gst::SeekFlags::FLUSH | gst::SeekFlags::KEY_UNIT, pos)
            .context("Failed to seek audio stream")?;
        Ok(())
    }

    pub fn set_volume(&mut self, volume: f64) {
        let clamped = volume.clamp(0.0, 1.0);
        self.volume = clamped;
        self.playbin.set_property("volume", clamped);
    }

    pub fn volume(&self) -> f64 {
        self.volume
    }

    pub fn state(&self) -> PlaybackState {
        self.state
    }

    pub fn position_ms(&self) -> u64 {
        self.playbin
            .query_position::<gst::ClockTime>()
            .map(|t| t.mseconds())
            .unwrap_or(0)
    }

    pub fn duration_ms(&self) -> u64 {
        self.playbin
            .query_duration::<gst::ClockTime>()
            .map(|t| t.mseconds())
            .unwrap_or(0)
    }

    /// Drains all pending bus messages and gapless transition events without blocking.
    pub fn poll_events(&mut self) -> Vec<AudioEvent> {
        let mut out = Vec::new();

        if let Ok(mut evs) = self.pending_events.lock() {
            while let Some(ev) = evs.pop_front() {
                out.push(ev);
            }
        }

        while let Some(msg) = self.bus.pop() {
            match msg.view() {
                gst::MessageView::Eos(_) => {
                    self.state = PlaybackState::Stopped;
                    out.push(AudioEvent::EndOfStream);
                }
                gst::MessageView::Error(err) => {
                    self.stop();
                    let err_msg = format!(
                        "{}{}",
                        err.error(),
                        err.debug()
                            .map(|d| format!(" ({})", d.lines().next().unwrap_or("")))
                            .unwrap_or_default()
                    );
                    out.push(AudioEvent::Error(err_msg));
                }
                gst::MessageView::Element(elem_msg) => {
                    if let Some(s) = elem_msg.structure() {
                        if s.name() == "missing-plugin" {
                            let detail = s
                                .get::<String>("name")
                                .unwrap_or_else(|_| "required audio decoder".to_string());
                            out.push(AudioEvent::MissingCodec(format!(
                                "Missing GStreamer codec/plugin: {}",
                                detail
                            )));
                        }
                    }
                }
                _ => {}
            }
        }

        out
    }

    /// Inspects installed GStreamer decoders so the UI reports honest format support (PRD 5.3).
    pub fn probe_supported_formats() -> Vec<FormatSupportStatus> {
        let _ = gst::init();
        let checks: &[(&str, &[&str])] = &[
            ("MP3", &["mpg123audiodec", "avdec_mp3", "mad"]),
            ("FLAC", &["flacdec", "avdec_flac"]),
            ("WAV", &["wavparse"]),
            ("OGG Vorbis", &["vorbisdec", "avdec_vorbis"]),
            ("OPUS", &["opusdec", "avdec_opus"]),
            ("AAC / M4A", &["avdec_aac", "faad", "fdkaacdec"]),
            ("AIFF", &["aiffparse"]),
            ("ALAC", &["avdec_alac"]),
            ("WMA", &["avdec_wmav2", "avdec_wmav1"]),
            ("APE", &["avdec_ape"]),
        ];

        checks
            .iter()
            .map(|&(format, factories)| {
                let found: Vec<&str> = factories
                    .iter()
                    .copied()
                    .filter(|name| gst::ElementFactory::find(name).is_some())
                    .collect();
                if found.is_empty() {
                    FormatSupportStatus {
                        format,
                        available: false,
                        detail: "Decoder not installed".to_string(),
                    }
                } else {
                    FormatSupportStatus {
                        format,
                        available: true,
                        detail: found.join(", "),
                    }
                }
            })
            .collect()
    }
}

impl Drop for AudioEngine {
    fn drop(&mut self) {
        let _ = self.playbin.set_state(gst::State::Null);
    }
}

fn path_to_uri(file_path: &str) -> Result<String> {
    let uri = glib::filename_to_uri(file_path, None)
        .with_context(|| format!("Failed to convert path to URI: {}", file_path))?;
    Ok(uri.to_string())
}
