use gtk4 as gtk;
use gtk::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::models::Track;
use crate::ui::anim;
use crate::ui::artwork_widget::create_artwork_widget;
use crate::ui::state::{SharedState, UiCallbacks};

#[derive(Debug, Clone, Copy)]
pub enum TrackChangeDirection {
    Next,
    Prev,
    Select,
}

pub struct NowPlayingView {
    pub root: gtk::Box,
    artwork_container: gtk::Box,
    meta_box: gtk::Box,
    title_label: gtk::Label,
    artist_label: gtk::Label,
    album_label: gtk::Label,
    tech_label: gtk::Label,
    lyrics_status_label: gtk::Label,
    lyrics_meta_label: gtk::Label,
    offset_label: gtk::Label,
    lyrics_scroller: gtk::ScrolledWindow,
    lyrics_box: gtk::Box,
    lyric_buttons: Rc<RefCell<Vec<gtk::Button>>>,
    last_active_line: Rc<RefCell<Option<usize>>>,
    loaded_track_path: Rc<RefCell<Option<String>>>,
    scroll_gen: Rc<Cell<u64>>,
}

impl NowPlayingView {
    pub fn new(
        window: &impl IsA<gtk::Window>,
        state: SharedState,
        callbacks: UiCallbacks,
    ) -> Self {
        let root = gtk::Box::new(gtk::Orientation::Horizontal, 24);
        root.set_margin_top(20);
        root.set_margin_bottom(20);
        root.set_margin_start(24);
        root.set_margin_end(24);
        root.set_vexpand(true);
        root.set_hexpand(true);

        // LEFT COLUMN: Album Art + Track Metadata
        let left_col = gtk::Box::new(gtk::Orientation::Vertical, 14);
        left_col.set_size_request(300, -1);
        left_col.set_valign(gtk::Align::Start);
        left_col.add_css_class("muse-card");

        let np_heading = gtk::Label::new(Some("NOW PLAYING"));
        np_heading.set_halign(gtk::Align::Start);
        np_heading.add_css_class("muse-section-title");
        left_col.append(&np_heading);

        let artwork_container = gtk::Box::new(gtk::Orientation::Vertical, 0);
        artwork_container.set_halign(gtk::Align::Center);
        left_col.append(&artwork_container);

        let meta_box = gtk::Box::new(gtk::Orientation::Vertical, 8);

        let title_label = gtk::Label::new(Some("No track selected"));
        title_label.set_halign(gtk::Align::Start);
        title_label.set_wrap(true);
        title_label.add_css_class("muse-page-title");
        meta_box.append(&title_label);

        let artist_label = gtk::Label::new(Some("—"));
        artist_label.set_halign(gtk::Align::Start);
        artist_label.set_wrap(true);
        artist_label.add_css_class("muse-section-title");
        meta_box.append(&artist_label);

        let album_label = gtk::Label::new(Some("—"));
        album_label.set_halign(gtk::Align::Start);
        album_label.set_wrap(true);
        album_label.add_css_class("muse-muted");
        meta_box.append(&album_label);

        let tech_label = gtk::Label::new(Some(""));
        tech_label.set_halign(gtk::Align::Start);
        tech_label.add_css_class("muse-badge");
        tech_label.set_visible(false);
        meta_box.append(&tech_label);

        left_col.append(&meta_box);

        root.append(&left_col);

        // RIGHT COLUMN: Synchronized Lyrics Panel
        let right_col = gtk::Box::new(gtk::Orientation::Vertical, 10);
        right_col.set_hexpand(true);
        right_col.set_vexpand(true);
        right_col.add_css_class("muse-card");

        let lyrics_header = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let lyr_title = gtk::Label::new(Some("LYRICS"));
        lyr_title.set_halign(gtk::Align::Start);
        lyr_title.add_css_class("muse-section-title");
        lyrics_header.append(&lyr_title);

        let lyrics_status_label = gtk::Label::new(Some("Unavailable"));
        lyrics_status_label.add_css_class("muse-muted");
        lyrics_status_label.set_hexpand(true);
        lyrics_status_label.set_halign(gtk::Align::Start);
        lyrics_header.append(&lyrics_status_label);

        // Offset controls
        let minus_btn = gtk::Button::with_label("-250ms");
        minus_btn.add_css_class("muse-btn");
        lyrics_header.append(&minus_btn);

        let offset_label = gtk::Label::new(Some("0ms"));
        offset_label.add_css_class("muse-muted");
        offset_label.set_width_chars(7);
        lyrics_header.append(&offset_label);

        let plus_btn = gtk::Button::with_label("+250ms");
        plus_btn.add_css_class("muse-btn");
        lyrics_header.append(&plus_btn);

        let load_lrc_btn = gtk::Button::with_label("Load .lrc");
        load_lrc_btn.add_css_class("muse-btn-mint");
        lyrics_header.append(&load_lrc_btn);

        right_col.append(&lyrics_header);

        let lyrics_meta_label = gtk::Label::new(None);
        lyrics_meta_label.set_halign(gtk::Align::Start);
        lyrics_meta_label.set_wrap(true);
        lyrics_meta_label.add_css_class("muse-muted");
        lyrics_meta_label.set_visible(false);
        right_col.append(&lyrics_meta_label);

        let lyrics_box = gtk::Box::new(gtk::Orientation::Vertical, 4);
        lyrics_box.set_margin_top(12);
        lyrics_box.set_margin_bottom(32);

        let lyrics_scroller = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .hexpand(true)
            .child(&lyrics_box)
            .build();
        right_col.append(&lyrics_scroller);

        root.append(&right_col);

        let lyric_buttons: Rc<RefCell<Vec<gtk::Button>>> = Rc::new(RefCell::new(Vec::new()));
        let last_active_line: Rc<RefCell<Option<usize>>> = Rc::new(RefCell::new(None));
        let loaded_track_path: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

        // Offset -250ms
        {
            let st = state.clone();
            let lbl = offset_label.clone();
            minus_btn.connect_clicked(move |_| {
                let new_off = {
                    let mut inner = st.borrow_mut();
                    inner.settings.lyrics_offset_ms -= 250;
                    let _ = inner
                        .db
                        .set_setting("lyrics_offset_ms", &inner.settings.lyrics_offset_ms.to_string());
                    inner.settings.lyrics_offset_ms
                };
                lbl.set_label(&format!("{}ms", new_off));
            });
        }

        // Offset +250ms
        {
            let st = state.clone();
            let lbl = offset_label.clone();
            plus_btn.connect_clicked(move |_| {
                let new_off = {
                    let mut inner = st.borrow_mut();
                    inner.settings.lyrics_offset_ms += 250;
                    let _ = inner
                        .db
                        .set_setting("lyrics_offset_ms", &inner.settings.lyrics_offset_ms.to_string());
                    inner.settings.lyrics_offset_ms
                };
                lbl.set_label(&format!("{}ms", new_off));
            });
        }

        // Manual custom .lrc file chooser
        {
            let win_weak = window.downgrade();
            let st = state.clone();
            let cb = callbacks.clone();
            let loaded_path = loaded_track_path.clone();
            load_lrc_btn.connect_clicked(move |_| {
                let current_audio = st.borrow().queue.current().map(|t| t.file_path.clone());
                let Some(audio_path) = current_audio else {
                    (cb.show_toast)("Play a track first to load custom lyrics".to_string());
                    return;
                };
                let Some(win) = win_weak.upgrade() else {
                    return;
                };
                let filter = gtk::FileFilter::new();
                filter.set_name(Some("Lyrics files (*.lrc, *.txt)"));
                filter.add_pattern("*.lrc");
                filter.add_pattern("*.LRC");
                filter.add_pattern("*.txt");

                #[allow(deprecated)]
                let dialog = gtk::FileChooserDialog::new(
                    Some("Select Custom .lrc File"),
                    Some(&win),
                    gtk::FileChooserAction::Open,
                    &[
                        ("Cancel", gtk::ResponseType::Cancel),
                        ("Open", gtk::ResponseType::Accept),
                    ],
                );
                #[allow(deprecated)]
                dialog.add_filter(&filter);

                let st_inner = st.clone();
                let cb_inner = cb.clone();
                let loaded_inner = loaded_path.clone();
                dialog.connect_response(move |dlg, resp| {
                    if resp == gtk::ResponseType::Accept {
                        #[allow(deprecated)]
                        if let Some(file) = dlg.file() {
                            if let Some(path) = file.path() {
                                let load_res = st_inner
                                    .borrow_mut()
                                    .lyrics
                                    .load_custom_lrc(&audio_path, &path)
                                    .map(|_| ());
                                match load_res {
                                    Ok(()) => {
                                        *loaded_inner.borrow_mut() = None;
                                        (cb_inner.show_toast)(format!(
                                            "Loaded lyrics: {}",
                                            path.file_name()
                                                .and_then(|n| n.to_str())
                                                .unwrap_or("custom.lrc")
                                        ));
                                        (cb_inner.refresh_views)();
                                    }
                                    Err(e) => {
                                        (cb_inner.show_toast)(format!("Failed to load .lrc: {}", e))
                                    }
                                }
                            }
                        }
                    }
                    dlg.close();
                });
                dialog.present();
            });
        }

        Self {
            root,
            artwork_container,
            meta_box,
            title_label,
            artist_label,
            album_label,
            tech_label,
            lyrics_status_label,
            lyrics_meta_label,
            offset_label,
            lyrics_scroller,
            lyrics_box,
            lyric_buttons,
            last_active_line,
            loaded_track_path,
            scroll_gen: Rc::new(Cell::new(0)),
        }
    }

    /// Triggers a crisp Neobrutalist directional slide + artwork stamp-in animation on track change.
    pub fn animate_track_change(&self, direction: TrackChangeDirection) {
        anim::trigger_temp_class(&self.artwork_container, "muse-art-pop", 260);
        let dir_class = match direction {
            TrackChangeDirection::Next | TrackChangeDirection::Select => "muse-skip-next",
            TrackChangeDirection::Prev => "muse-skip-prev",
        };
        anim::trigger_temp_class(&self.meta_box, dir_class, 240);
    }

    /// Updates displayed track metadata and rebuilds the lyrics list only when the track changes.
    pub fn refresh(&self, state: &SharedState) {
        let (track_opt, offset_ms, show_meta) = {
            let st = state.borrow();
            (
                st.queue.current().cloned(),
                st.settings.lyrics_offset_ms,
                st.settings.show_lrc_metadata,
            )
        };
        self.offset_label.set_label(&format!("{}ms", offset_ms));

        let Some(track) = track_opt else {
            self.title_label.set_label("No track playing");
            self.artist_label.set_label("Select a song from your library");
            self.album_label.set_label("");
            self.tech_label.set_visible(false);
            clear_box(&self.artwork_container);
            let mut st = state.borrow_mut();
            let art = create_artwork_widget(None, 240, &mut st.artwork_cache);
            self.artwork_container.append(&art);
            if self.loaded_track_path.borrow().is_some() {
                *self.loaded_track_path.borrow_mut() = None;
                self.clear_lyrics("Lyrics unavailable");
            }
            return;
        };

        let same_track = self
            .loaded_track_path
            .borrow()
            .as_deref()
            == Some(track.file_path.as_str());

        if !same_track {
            self.render_track_info(&track, state);
            self.load_lyrics_for_track(&track, state, show_meta);
            *self.loaded_track_path.borrow_mut() = Some(track.file_path.clone());
        }
    }

    fn render_track_info(&self, track: &Track, state: &SharedState) {
        self.title_label.set_label(track.display_title());
        self.artist_label.set_label(track.display_artist());
        let album_str = match track.release_year {
            Some(y) => format!("{} ({})", track.display_album(), y),
            None => track.display_album().to_string(),
        };
        self.album_label.set_label(&album_str);

        let mut parts = vec![track.format.clone()];
        if let Some(br) = track.bitrate {
            parts.push(format!("{} kbps", br));
        }
        if let Some(sr) = track.sample_rate {
            parts.push(format!("{:.1} kHz", sr as f64 / 1000.0));
        }
        self.tech_label.set_label(&parts.join(" • "));
        self.tech_label.set_visible(true);

        clear_box(&self.artwork_container);
        let art = {
            let mut st = state.borrow_mut();
            create_artwork_widget(track.artwork_path.as_deref(), 240, &mut st.artwork_cache)
        };
        self.artwork_container.append(&art);
    }

    fn clear_lyrics(&self, status: &str) {
        clear_box(&self.lyrics_box);
        self.lyric_buttons.borrow_mut().clear();
        *self.last_active_line.borrow_mut() = None;
        self.lyrics_status_label.set_label(status);
        self.lyrics_meta_label.set_visible(false);
    }

    fn load_lyrics_for_track(&self, track: &Track, state: &SharedState, show_meta: bool) {
        self.clear_lyrics("Searching...");

        let parsed_opt = {
            let mut st = state.borrow_mut();
            st.lyrics.get_for_track(&track.file_path).cloned()
        };

        let Some(parsed) = parsed_opt else {
            self.lyrics_status_label.set_label("Lyrics unavailable");
            let msg = gtk::Label::new(Some(
                "No lyrics found for this track.\nPlace a matching .lrc or .txt file in the same folder, or click 'Load .lrc' above.",
            ));
            msg.set_wrap(true);
            msg.set_halign(gtk::Align::Start);
            msg.set_margin_top(20);
            msg.add_css_class("muse-muted");
            self.lyrics_box.append(&msg);
            return;
        };

        let sync_badge = if parsed.is_synchronized {
            format!("{} • Synced ({} lines)", parsed.source.label(), parsed.lines.len())
        } else {
            format!("{} • Unsynced", parsed.source.label())
        };
        self.lyrics_status_label.set_label(&sync_badge);

        if show_meta && parsed.metadata.has_displayable_info() {
            let mut meta_parts = Vec::new();
            if let Some(t) = &parsed.metadata.title {
                meta_parts.push(format!("Title: {}", t));
            }
            if let Some(a) = &parsed.metadata.artist {
                meta_parts.push(format!("Artist: {}", a));
            }
            if let Some(al) = &parsed.metadata.album {
                meta_parts.push(format!("Album: {}", al));
            }
            if let Some(by) = &parsed.metadata.by {
                meta_parts.push(format!("LRC by: {}", by));
            }
            self.lyrics_meta_label.set_label(&meta_parts.join("  |  "));
            self.lyrics_meta_label.set_visible(true);
        } else {
            self.lyrics_meta_label.set_visible(false);
        }

        let mut buttons = Vec::with_capacity(parsed.lines.len());
        for line in &parsed.lines {
            let display_text = if line.text.trim().is_empty() {
                "♪"
            } else {
                line.text.as_str()
            };
            let btn = gtk::Button::new();
            btn.add_css_class("muse-lyric-line");
            let lbl = gtk::Label::new(Some(display_text));
            lbl.set_halign(gtk::Align::Start);
            lbl.set_wrap(true);
            lbl.set_xalign(0.0);
            btn.set_child(Some(&lbl));

            if let Some(ts_ms) = line.timestamp_ms {
                let st = state.clone();
                btn.connect_clicked(move |_| {
                    let _ = st.borrow().audio.seek_ms(ts_ms);
                });
            }

            self.lyrics_box.append(&btn);
            buttons.push(btn);
        }

        *self.lyric_buttons.borrow_mut() = buttons;
    }

    /// Called periodically (~120ms) to highlight and auto-scroll to the active lyric line.
    pub fn sync_position(&self, state: &SharedState, position_ms: u64) {
        let active_idx = {
            let mut st = state.borrow_mut();
            let offset = st.settings.lyrics_offset_ms;
            let path = st.queue.current().map(|t| t.file_path.clone());
            path.and_then(|p| {
                st.lyrics
                    .get_for_track(&p)
                    .and_then(|l| l.active_line_index(position_ms, offset))
            })
        };

        let prev = *self.last_active_line.borrow();
        if prev == active_idx {
            return;
        }

        let buttons = self.lyric_buttons.borrow();
        if let Some(old_i) = prev {
            if let Some(old_btn) = buttons.get(old_i) {
                old_btn.remove_css_class("muse-lyric-active");
                old_btn.add_css_class("muse-lyric-line");
            }
        }
        if let Some(new_i) = active_idx {
            if let Some(new_btn) = buttons.get(new_i) {
                new_btn.remove_css_class("muse-lyric-line");
                new_btn.add_css_class("muse-lyric-active");

                // Auto-scroll smoothly at ~60fps so the active lyric glides into view
                let vadj = self.lyrics_scroller.vadjustment();
                if let Some(bounds) = new_btn.compute_bounds(&self.lyrics_box) {
                    let page = vadj.page_size();
                    let target = (bounds.y() as f64 - page * 0.35).max(0.0);
                    anim::animate_adjustment_to(&vadj, target, 240, &self.scroll_gen);
                }
            }
        }
        *self.last_active_line.borrow_mut() = active_idx;
    }
}

fn clear_box(b: &gtk::Box) {
    while let Some(child) = b.first_child() {
        b.remove(&child);
    }
}
