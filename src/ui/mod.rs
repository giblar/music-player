pub mod albums_view;
pub mod anim;
pub mod artists_view;
pub mod artwork_widget;
pub mod home_view;
pub mod library_view;
pub mod now_playing_view;
pub mod playlists_view;
pub mod settings_view;
pub mod state;
pub mod style;

use gtk4 as gtk;
use gtk::glib;
use libadwaita as adw;
use libadwaita::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use crate::audio::{AudioEngine, AudioEvent, PlaybackState};
use crate::db::Database;
use crate::library::{self, ScanProgress};
use crate::models::{RepeatMode, Track, format_duration_ms};
use crate::paths;
use crate::ui::albums_view::AlbumsView;
use crate::ui::artists_view::ArtistsView;
use crate::ui::artwork_widget::create_artwork_widget;
use crate::ui::home_view::HomeView;
use crate::ui::library_view::LibraryView;
use crate::ui::now_playing_view::{NowPlayingView, TrackChangeDirection};
use crate::ui::playlists_view::PlaylistsView;
use crate::ui::settings_view::SettingsView;
use crate::ui::state::{AppStateInner, SharedState, UiCallbacks};

pub fn build_ui(app: &adw::Application) {
    let db_path = match paths::database_path() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("[muse] Failed to resolve database path: {}", e);
            return;
        }
    };

    let db = match Database::open(&db_path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("[muse] Failed to open SQLite database: {}", e);
            return;
        }
    };

    let settings = db.load_settings().unwrap_or_default();
    let audio = match AudioEngine::new(settings.default_volume, settings.gapless_playback) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("[muse] Failed to initialize GStreamer audio engine: {}", e);
            return;
        }
    };

    let state: SharedState = Rc::new(RefCell::new(AppStateInner::new(db, settings, audio)));

    // Dedicated Neobrutalist CSS provider
    let css_provider = gtk::CssProvider::new();
    {
        let st = state.borrow();
        style::apply_theme_and_css(&css_provider, st.settings.theme, st.settings.ui_intensity);
    }

    // Re-apply CSS if system dark mode changes while ThemePreference::System is active
    {
        let provider_clone = css_provider.clone();
        let st_clone = state.clone();
        adw::StyleManager::default().connect_dark_notify(move |_| {
            let st = st_clone.borrow();
            style::apply_theme_and_css(&provider_clone, st.settings.theme, st.settings.ui_intensity);
        });
    }

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Muse — Local Music Player")
        .default_width(1160)
        .default_height(740)
        .build();
    window.add_css_class("muse-window");

    let toast_overlay = adw::ToastOverlay::new();
    let root_vbox = gtk::Box::new(gtk::Orientation::Vertical, 0);

    // === Header Bar ===
    let header_bar = adw::HeaderBar::new();
    header_bar.add_css_class("muse-headerbar");

    let brand_lbl = gtk::Label::new(Some("MUSE"));
    brand_lbl.add_css_class("muse-brand");
    header_bar.pack_start(&brand_lbl);

    let header_scan_lbl = gtk::Label::new(None);
    header_scan_lbl.add_css_class("muse-muted");
    header_scan_lbl.set_visible(false);
    header_bar.pack_end(&header_scan_lbl);

    root_vbox.append(&header_bar);

    // === Middle area: Sidebar + Content Stack ===
    let middle_hbox = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    middle_hbox.set_vexpand(true);
    middle_hbox.set_hexpand(true);

    let sidebar = gtk::Box::new(gtk::Orientation::Vertical, 6);
    sidebar.set_size_request(210, -1);
    sidebar.add_css_class("muse-sidebar");

    let stack = gtk::Stack::new();
    stack.set_transition_type(gtk::StackTransitionType::Crossfade);
    stack.set_transition_duration(160);
    stack.set_hexpand(true);
    stack.set_vexpand(true);

    let nav_items = [
        ("home", "Home"),
        ("library", "Library"),
        ("albums", "Albums"),
        ("artists", "Artists"),
        ("playlists", "Playlists"),
        ("now_playing", "Now Playing & Lyrics"),
        ("settings", "Settings"),
    ];

    let nav_buttons: Rc<RefCell<Vec<(String, gtk::Button)>>> = Rc::new(RefCell::new(Vec::new()));
    let set_active_page: Rc<dyn Fn(&str)> = {
        let stack_c = stack.clone();
        let btns_c = nav_buttons.clone();
        Rc::new(move |page_name: &str| {
            stack_c.set_visible_child_name(page_name);
            for (name, btn) in btns_c.borrow().iter() {
                if name == page_name {
                    btn.add_css_class("muse-nav-active");
                } else {
                    btn.remove_css_class("muse-nav-active");
                }
            }
        })
    };

    for (page_id, label) in nav_items {
        let btn = gtk::Button::with_label(label);
        btn.add_css_class("muse-nav-btn");
        btn.set_halign(gtk::Align::Fill);
        let pid = page_id.to_string();
        let switch = set_active_page.clone();
        btn.connect_clicked(move |_| switch(&pid));
        sidebar.append(&btn);
        nav_buttons.borrow_mut().push((page_id.to_string(), btn));
    }

    middle_hbox.append(&sidebar);
    middle_hbox.append(&stack);
    root_vbox.append(&middle_hbox);

    // === Bottom Player Bar ===
    let player_bar = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    player_bar.add_css_class("muse-player-bar");

    // Left: current track info button (opens Now Playing)
    let np_btn = gtk::Button::new();
    np_btn.set_has_frame(false);
    np_btn.set_size_request(240, -1);
    let np_btn_box = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let bar_art_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    {
        let mut st = state.borrow_mut();
        let art = create_artwork_widget(None, 46, &mut st.artwork_cache);
        bar_art_box.append(&art);
    }
    np_btn_box.append(&bar_art_box);

    let bar_text_box = gtk::Box::new(gtk::Orientation::Vertical, 2);
    bar_text_box.set_valign(gtk::Align::Center);
    let bar_title = gtk::Label::new(Some("Not Playing"));
    bar_title.set_halign(gtk::Align::Start);
    bar_title.set_ellipsize(gtk::pango::EllipsizeMode::End);
    bar_title.set_max_width_chars(24);
    bar_title.add_css_class("muse-track-title");
    bar_text_box.append(&bar_title);

    let bar_artist = gtk::Label::new(Some("Select a track"));
    bar_artist.set_halign(gtk::Align::Start);
    bar_artist.set_ellipsize(gtk::pango::EllipsizeMode::End);
    bar_artist.set_max_width_chars(24);
    bar_artist.add_css_class("muse-muted");
    bar_text_box.append(&bar_artist);

    let bar_eq = anim::create_equalizer_widget();
    np_btn_box.append(&bar_text_box);
    np_btn_box.append(&bar_eq);
    np_btn.set_child(Some(&np_btn_box));
    player_bar.append(&np_btn);

    // Center: Transport controls + Seek bar
    let center_box = gtk::Box::new(gtk::Orientation::Vertical, 6);
    center_box.set_hexpand(true);

    let controls_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    controls_row.set_halign(gtk::Align::Center);

    let shuffle_btn = gtk::Button::with_label("SHUF");
    shuffle_btn.set_tooltip_text(Some("Shuffle"));
    shuffle_btn.add_css_class("muse-btn");
    if state.borrow().queue.shuffle() {
        shuffle_btn.add_css_class("muse-btn-toggle-active");
    }
    controls_row.append(&shuffle_btn);

    let prev_btn = gtk::Button::with_label("⏮");
    prev_btn.set_tooltip_text(Some("Previous Track"));
    prev_btn.add_css_class("muse-btn");
    controls_row.append(&prev_btn);

    let play_pause_btn = gtk::Button::with_label("▶");
    play_pause_btn.set_tooltip_text(Some("Play / Pause"));
    play_pause_btn.add_css_class("muse-btn-primary");
    play_pause_btn.set_size_request(52, -1);
    controls_row.append(&play_pause_btn);

    let stop_btn = gtk::Button::with_label("■");
    stop_btn.set_tooltip_text(Some("Stop"));
    stop_btn.add_css_class("muse-btn");
    controls_row.append(&stop_btn);

    let next_btn = gtk::Button::with_label("⏭");
    next_btn.set_tooltip_text(Some("Next Track"));
    next_btn.add_css_class("muse-btn");
    controls_row.append(&next_btn);

    let repeat_btn = gtk::Button::with_label(repeat_label(state.borrow().queue.repeat_mode()));
    repeat_btn.set_tooltip_text(Some("Repeat Mode"));
    repeat_btn.add_css_class("muse-btn");
    if state.borrow().queue.repeat_mode() != RepeatMode::Off {
        repeat_btn.add_css_class("muse-btn-toggle-active");
    }
    controls_row.append(&repeat_btn);

    center_box.append(&controls_row);

    let seek_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let pos_label = gtk::Label::new(Some("0:00"));
    pos_label.add_css_class("muse-muted");
    pos_label.set_width_chars(6);
    seek_row.append(&pos_label);

    let seek_scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 1000.0, 1000.0);
    seek_scale.set_hexpand(true);
    seek_scale.set_draw_value(false);
    seek_scale.add_css_class("muse-scale");
    seek_row.append(&seek_scale);

    let dur_label = gtk::Label::new(Some("0:00"));
    dur_label.add_css_class("muse-muted");
    dur_label.set_width_chars(6);
    seek_row.append(&dur_label);

    center_box.append(&seek_row);
    player_bar.append(&center_box);

    // Right: Volume + Lyrics shortcut
    let right_controls = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    right_controls.set_valign(gtk::Align::Center);

    let vol_icon = gtk::Label::new(Some("VOL"));
    vol_icon.add_css_class("muse-muted");
    right_controls.append(&vol_icon);

    let vol_scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 1.0);
    vol_scale.set_size_request(110, -1);
    vol_scale.set_draw_value(false);
    vol_scale.set_value(state.borrow().audio.volume() * 100.0);
    vol_scale.add_css_class("muse-scale");
    right_controls.append(&vol_scale);

    let lyrics_shortcut_btn = gtk::Button::with_label("LRC");
    lyrics_shortcut_btn.set_tooltip_text(Some("Open Now Playing & Lyrics"));
    lyrics_shortcut_btn.add_css_class("muse-btn-mint");
    right_controls.append(&lyrics_shortcut_btn);

    player_bar.append(&right_controls);
    root_vbox.append(&player_bar);

    toast_overlay.set_child(Some(&root_vbox));
    window.set_content(Some(&toast_overlay));

    // === Late-bound view handles & shared callbacks ===
    let refresh_hook: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));
    let bar_update_hook: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));

    let show_toast: Rc<dyn Fn(String)> = {
        let overlay = toast_overlay.clone();
        Rc::new(move |msg: String| {
            let toast = adw::Toast::new(&msg);
            toast.set_timeout(3);
            overlay.add_toast(toast);
        })
    };

    let refresh_views: Rc<dyn Fn()> = {
        let hook = refresh_hook.clone();
        Rc::new(move || {
            if let Some(f) = hook.borrow().as_ref() {
                f();
            }
        })
    };

    let update_player_bar: Rc<dyn Fn()> = {
        let st = state.clone();
        let art_box = bar_art_box.clone();
        let title_l = bar_title.clone();
        let artist_l = bar_artist.clone();
        let pp_btn = play_pause_btn.clone();
        let eq = bar_eq.clone();
        Rc::new(move || {
            let (track_opt, play_state) = {
                let inner = st.borrow();
                (inner.queue.current().cloned(), inner.audio.state())
            };
            while let Some(child) = art_box.first_child() {
                art_box.remove(&child);
            }
            if let Some(track) = track_opt {
                title_l.set_label(track.display_title());
                artist_l.set_label(track.display_artist());
                let mut inner = st.borrow_mut();
                let art = create_artwork_widget(
                    track.artwork_path.as_deref(),
                    46,
                    &mut inner.artwork_cache,
                );
                art_box.append(&art);
            } else {
                title_l.set_label("Not Playing");
                artist_l.set_label("Select a track");
                let mut inner = st.borrow_mut();
                let art = create_artwork_widget(None, 46, &mut inner.artwork_cache);
                art_box.append(&art);
            }
            match play_state {
                PlaybackState::Playing => {
                    pp_btn.set_label("⏸");
                    eq.add_css_class("muse-eq-playing");
                }
                _ => {
                    pp_btn.set_label("▶");
                    eq.remove_css_class("muse-eq-playing");
                }
            }
        })
    };
    *bar_update_hook.borrow_mut() = Some(update_player_bar.clone());

    let play_tracks: Rc<dyn Fn(Vec<Track>, usize)> = {
        let st = state.clone();
        let toast = show_toast.clone();
        let refresh = refresh_views.clone();
        let upd_bar = update_player_bar.clone();
        let bar_txt = bar_text_box.clone();
        let bar_art = bar_art_box.clone();
        Rc::new(move |tracks: Vec<Track>, start_idx: usize| {
            let res = st.borrow_mut().play_queue(tracks, start_idx);
            match res {
                Ok(_) => {
                    upd_bar();
                    refresh();
                    anim::trigger_temp_class(&bar_txt, "muse-skip-next", 230);
                    anim::trigger_temp_class(&bar_art, "muse-art-pop", 250);
                }
                Err(err) => {
                    toast(err);
                    upd_bar();
                }
            }
        })
    };

    let open_playlist: Rc<dyn Fn(i64)> = {
        let st = state.clone();
        let switch = set_active_page.clone();
        let refresh = refresh_views.clone();
        Rc::new(move |pl_id: i64| {
            st.borrow_mut().selected_playlist_id = Some(pl_id);
            switch("playlists");
            refresh();
        })
    };

    let open_now_playing: Rc<dyn Fn()> = {
        let switch = set_active_page.clone();
        let refresh = refresh_views.clone();
        Rc::new(move || {
            switch("now_playing");
            refresh();
        })
    };

    let start_scan: Rc<dyn Fn()> = {
        let st = state.clone();
        let toast = show_toast.clone();
        let hdr_lbl = header_scan_lbl.clone();
        Rc::new(move || {
            let mut inner = st.borrow_mut();
            if inner.active_scan.is_some() {
                toast("Library scan already in progress".to_string());
                return;
            }
            if inner.settings.music_folders.is_empty() {
                toast("Add a music folder in Settings first".to_string());
                return;
            }
            let rx = library::spawn_library_scan(
                inner.db.clone(),
                inner.settings.music_folders.clone(),
            );
            inner.active_scan = Some(rx);
            hdr_lbl.set_label("Scanning library...");
            hdr_lbl.set_visible(true);
        })
    };

    let apply_theme: Rc<dyn Fn()> = {
        let st = state.clone();
        let provider = css_provider.clone();
        Rc::new(move || {
            let inner = st.borrow();
            style::apply_theme_and_css(&provider, inner.settings.theme, inner.settings.ui_intensity);
        })
    };

    let add_to_playlist: Rc<dyn Fn(Track)> = {
        let win_weak = window.downgrade();
        let st = state.clone();
        let toast = show_toast.clone();
        let refresh = refresh_views.clone();
        Rc::new(move |track: Track| {
            let Some(win) = win_weak.upgrade() else {
                return;
            };
            open_add_to_playlist_dialog(&win, &st, track, &toast, &refresh);
        })
    };

    let callbacks = UiCallbacks {
        play_tracks: play_tracks.clone(),
        open_playlist: open_playlist.clone(),
        refresh_views: refresh_views.clone(),
        start_scan: start_scan.clone(),
        show_toast: show_toast.clone(),
        apply_theme: apply_theme.clone(),
        add_to_playlist: add_to_playlist.clone(),
    };

    // === Build Views ===
    let home_view = Rc::new(HomeView::new());
    let library_view = Rc::new(LibraryView::new(state.clone(), callbacks.clone()));
    let albums_view = Rc::new(AlbumsView::new());
    let artists_view = Rc::new(ArtistsView::new());
    let playlists_view = Rc::new(PlaylistsView::new(state.clone(), callbacks.clone()));
    let now_playing_view = Rc::new(NowPlayingView::new(
        &window,
        state.clone(),
        callbacks.clone(),
    ));
    let settings_view = Rc::new(SettingsView::new(
        &window,
        state.clone(),
        callbacks.clone(),
    ));

    stack.add_named(&home_view.root, Some("home"));
    stack.add_named(&library_view.root, Some("library"));
    stack.add_named(&albums_view.root, Some("albums"));
    stack.add_named(&artists_view.root, Some("artists"));
    stack.add_named(&playlists_view.root, Some("playlists"));
    stack.add_named(&now_playing_view.root, Some("now_playing"));
    stack.add_named(&settings_view.root, Some("settings"));

    // Wire refresh_hook now that all views exist
    {
        let st = state.clone();
        let cb = callbacks.clone();
        let hv = home_view.clone();
        let lv = library_view.clone();
        let alv = albums_view.clone();
        let arv = artists_view.clone();
        let plv = playlists_view.clone();
        let npv = now_playing_view.clone();
        let sv = settings_view.clone();
        *refresh_hook.borrow_mut() = Some(Rc::new(move || {
            hv.refresh(&st, &cb);
            lv.refresh(&st, &cb);
            alv.refresh(&st, &cb);
            arv.refresh(&st, &cb);
            plv.refresh(&st, &cb);
            npv.refresh(&st);
            sv.refresh(&st, &cb);
        }));
    }

    // === Wire Player Bar Controls ===
    {
        let open_np = open_now_playing.clone();
        np_btn.connect_clicked(move |_| open_np());
    }
    {
        let open_np = open_now_playing.clone();
        lyrics_shortcut_btn.connect_clicked(move |_| open_np());
    }

    // Play / Pause
    {
        let st = state.clone();
        let toast = show_toast.clone();
        let upd_bar = update_player_bar.clone();
        let refresh = refresh_views.clone();
        play_pause_btn.connect_clicked(move |_| {
            let res: Result<(), String> = {
                let mut inner = st.borrow_mut();
                match inner.audio.state() {
                    PlaybackState::Playing => inner.audio.pause().map_err(|e| e.to_string()),
                    PlaybackState::Paused => inner.audio.resume().map_err(|e| e.to_string()),
                    PlaybackState::Stopped => {
                        if inner.queue.is_empty() {
                            // Load library into queue if nothing queued yet
                            let all = inner
                                .db
                                .list_tracks(inner.sort_field, inner.sort_order, None)
                                .unwrap_or_default();
                            if all.is_empty() {
                                Err("Library is empty".to_string())
                            } else {
                                inner.play_queue(all, 0).map(|_| ())
                            }
                        } else {
                            inner.play_current_in_queue().map(|_| ())
                        }
                    }
                }
            };
            if let Err(e) = res {
                toast(e);
            }
            upd_bar();
            refresh();
        });
    }

    // Stop
    {
        let st = state.clone();
        let upd_bar = update_player_bar.clone();
        stop_btn.connect_clicked(move |_| {
            let mut inner = st.borrow_mut();
            inner.flush_current_history();
            inner.audio.stop();
            drop(inner);
            upd_bar();
        });
    }

    // Previous
    {
        let st = state.clone();
        let toast = show_toast.clone();
        let upd_bar = update_player_bar.clone();
        let refresh = refresh_views.clone();
        let npv = now_playing_view.clone();
        let bar_txt = bar_text_box.clone();
        let bar_art = bar_art_box.clone();
        prev_btn.connect_clicked(move |_| {
            let mut switched = false;
            let res = {
                let mut inner = st.borrow_mut();
                // If more than 3 seconds into track, restart current track first
                if inner.audio.position_ms() > 3_000 {
                    inner.audio.seek_ms(0).map_err(|e| e.to_string())
                } else if inner.queue.prev_manual().is_some() {
                    switched = true;
                    inner.flush_current_history();
                    inner.play_current_in_queue().map(|_| ())
                } else {
                    Ok(())
                }
            };
            if let Err(e) = res {
                toast(e);
            }
            upd_bar();
            refresh();
            if switched {
                anim::trigger_temp_class(&bar_txt, "muse-skip-prev", 230);
                anim::trigger_temp_class(&bar_art, "muse-art-pop", 250);
                npv.animate_track_change(TrackChangeDirection::Prev);
            }
        });
    }

    // Next
    {
        let st = state.clone();
        let toast = show_toast.clone();
        let upd_bar = update_player_bar.clone();
        let refresh = refresh_views.clone();
        let npv = now_playing_view.clone();
        let bar_txt = bar_text_box.clone();
        let bar_art = bar_art_box.clone();
        next_btn.connect_clicked(move |_| {
            let mut switched = false;
            let res = {
                let mut inner = st.borrow_mut();
                if inner.queue.next_manual().is_some() {
                    switched = true;
                    inner.flush_current_history();
                    inner.play_current_in_queue().map(|_| ())
                } else {
                    Ok(())
                }
            };
            if let Err(e) = res {
                toast(e);
            }
            upd_bar();
            refresh();
            if switched {
                anim::trigger_temp_class(&bar_txt, "muse-skip-next", 230);
                anim::trigger_temp_class(&bar_art, "muse-art-pop", 250);
                npv.animate_track_change(TrackChangeDirection::Next);
            }
        });
    }

    // Shuffle toggle
    {
        let st = state.clone();
        let btn = shuffle_btn.clone();
        shuffle_btn.connect_clicked(move |_| {
            let enabled = {
                let mut inner = st.borrow_mut();
                let next = !inner.queue.shuffle();
                inner.queue.set_shuffle(next);
                inner.settings.shuffle = next;
                let _ = inner.db.save_settings(&inner.settings);
                inner.sync_gapless_next();
                next
            };
            if enabled {
                btn.add_css_class("muse-btn-toggle-active");
            } else {
                btn.remove_css_class("muse-btn-toggle-active");
            }
        });
    }

    // Repeat mode toggle
    {
        let st = state.clone();
        let btn = repeat_btn.clone();
        repeat_btn.connect_clicked(move |_| {
            let next_mode = {
                let mut inner = st.borrow_mut();
                let m = inner.queue.repeat_mode().next();
                inner.queue.set_repeat_mode(m);
                inner.settings.repeat_mode = m;
                let _ = inner.db.save_settings(&inner.settings);
                inner.sync_gapless_next();
                m
            };
            btn.set_label(repeat_label(next_mode));
            if next_mode == RepeatMode::Off {
                btn.remove_css_class("muse-btn-toggle-active");
            } else {
                btn.add_css_class("muse-btn-toggle-active");
            }
        });
    }

    // Seek bar user interaction
    {
        let st = state.clone();
        seek_scale.connect_change_value(move |_, _, val| {
            let pos_ms = val.max(0.0) as u64;
            let inner = st.borrow();
            if inner.audio.state() != PlaybackState::Stopped {
                let _ = inner.audio.seek_ms(pos_ms);
            }
            glib::Propagation::Proceed
        });
    }

    // Volume slider
    {
        let st = state.clone();
        vol_scale.connect_value_changed(move |sc| {
            let v = (sc.value() / 100.0).clamp(0.0, 1.0);
            let mut inner = st.borrow_mut();
            inner.audio.set_volume(v);
            inner.settings.default_volume = v;
        });
    }

    // === Periodic Main-Loop Tick (120ms): Audio Events + Seek Bar + Lyrics Sync + Scan Progress ===
    {
        let st = state.clone();
        let pos_l = pos_label.clone();
        let dur_l = dur_label.clone();
        let scale = seek_scale.clone();
        let npv = now_playing_view.clone();
        let sv = settings_view.clone();
        let hdr_scan = header_scan_lbl.clone();
        let toast = show_toast.clone();
        let upd_bar = update_player_bar.clone();
        let refresh = refresh_views.clone();
        let bar_txt = bar_text_box.clone();
        let bar_art = bar_art_box.clone();

        glib::timeout_add_local(Duration::from_millis(120), move || {
            // 1. Poll GStreamer events
            let events = st.borrow_mut().audio.poll_events();
            for ev in events {
                match ev {
                    AudioEvent::EndOfStream => {
                        let res = {
                            let mut inner = st.borrow_mut();
                            inner.flush_current_history();
                            if inner.queue.advance_auto().is_some() {
                                Some(inner.play_current_in_queue())
                            } else {
                                inner.audio.stop();
                                None
                            }
                        };
                        if let Some(Err(e)) = res {
                            toast(e);
                        } else if res.is_some() {
                            anim::trigger_temp_class(&bar_txt, "muse-skip-next", 230);
                            anim::trigger_temp_class(&bar_art, "muse-art-pop", 250);
                            npv.animate_track_change(TrackChangeDirection::Next);
                        }
                        upd_bar();
                        refresh();
                    }
                    AudioEvent::GaplessTransition => {
                        {
                            let mut inner = st.borrow_mut();
                            inner.flush_current_history();
                            if let Some(track) = inner.queue.advance_auto().cloned() {
                                inner.track_started_at = Some(std::time::Instant::now());
                                inner.last_recorded_track_id = Some(track.id);
                                inner.settings.last_track_id = Some(track.id);
                                let _ = inner.db.record_playback(track.id, 0);
                            }
                            inner.sync_gapless_next();
                        }
                        anim::trigger_temp_class(&bar_txt, "muse-skip-next", 230);
                        anim::trigger_temp_class(&bar_art, "muse-art-pop", 250);
                        npv.animate_track_change(TrackChangeDirection::Next);
                        upd_bar();
                        refresh();
                    }
                    AudioEvent::Error(msg) => {
                        toast(format!("Playback error: {}", msg));
                        upd_bar();
                    }
                    AudioEvent::MissingCodec(msg) => {
                        toast(msg);
                    }
                }
            }

            // 2. Update playback position & lyrics sync
            let (play_state, pos_ms, dur_ms) = {
                let inner = st.borrow();
                let s = inner.audio.state();
                let p = inner.audio.position_ms();
                let d = {
                    let gst_d = inner.audio.duration_ms();
                    if gst_d > 0 {
                        gst_d
                    } else {
                        inner
                            .queue
                            .current()
                            .map(|t| t.duration_ms.max(0) as u64)
                            .unwrap_or(0)
                    }
                };
                (s, p, d)
            };

            if play_state != PlaybackState::Stopped {
                pos_l.set_label(&format_duration_ms(pos_ms));
                dur_l.set_label(&format_duration_ms(dur_ms));
                if dur_ms > 0 {
                    scale.set_range(0.0, dur_ms as f64);
                    scale.set_value((pos_ms as f64).min(dur_ms as f64));
                }
                npv.sync_position(&st, pos_ms);
            } else {
                pos_l.set_label("0:00");
                dur_l.set_label(&format_duration_ms(dur_ms));
            }

            // 3. Poll background library scan channel
            let mut scan_updates = Vec::new();
            let mut scan_finished = false;
            {
                let mut inner = st.borrow_mut();
                if let Some(rx) = inner.active_scan.as_ref() {
                    while let Ok(msg) = rx.try_recv() {
                        if matches!(msg, ScanProgress::Finished { .. } | ScanProgress::Error(_)) {
                            scan_finished = true;
                        }
                        scan_updates.push(msg);
                    }
                }
                if scan_finished {
                    inner.active_scan = None;
                }
            }

            for upd in scan_updates {
                match upd {
                    ScanProgress::Started { total_files } => {
                        let txt = format!("Scanning {} files...", total_files);
                        hdr_scan.set_label(&txt);
                        hdr_scan.set_visible(true);
                        sv.set_scan_status(&txt);
                    }
                    ScanProgress::Progress {
                        processed, total, ..
                    } => {
                        let txt = format!("Scanning {}/{}...", processed, total);
                        hdr_scan.set_label(&txt);
                        sv.set_scan_status(&txt);
                    }
                    ScanProgress::Finished {
                        added_or_updated,
                        skipped_unchanged,
                        failed,
                        marked_unavailable,
                    } => {
                        hdr_scan.set_visible(false);
                        let summary = format!(
                            "Scan done: {} updated, {} unchanged, {} failed, {} unavailable",
                            added_or_updated, skipped_unchanged, failed, marked_unavailable
                        );
                        sv.set_scan_status(&summary);
                        toast(summary);
                        refresh();
                    }
                    ScanProgress::Error(e) => {
                        hdr_scan.set_visible(false);
                        sv.set_scan_status(&format!("Error: {}", e));
                        toast(format!("Scan failed: {}", e));
                    }
                }
            }

            glib::ControlFlow::Continue
        });
    }

    // Save state cleanly on window close
    {
        let st = state.clone();
        window.connect_close_request(move |_| {
            let mut inner = st.borrow_mut();
            inner.flush_current_history();
            let _ = inner.db.save_settings(&inner.settings);
            inner.audio.stop();
            glib::Propagation::Proceed
        });
    }

    // Initial page & data load
    set_active_page("home");
    refresh_views();
    update_player_bar();

    window.present();

    // First-launch behavior (PRD Section 9): ask user to pick a music folder if none configured
    if state.borrow().settings.music_folders.is_empty() {
        prompt_first_launch_folder(&window, state.clone(), callbacks.clone());
    }
}

fn repeat_label(mode: RepeatMode) -> &'static str {
    match mode {
        RepeatMode::Off => "RPT",
        RepeatMode::All => "RPT ALL",
        RepeatMode::One => "RPT 1",
    }
}

fn prompt_first_launch_folder(
    window: &adw::ApplicationWindow,
    state: SharedState,
    callbacks: UiCallbacks,
) {
    let dialog = gtk::Window::builder()
        .title("Welcome to Muse")
        .transient_for(window)
        .modal(true)
        .default_width(460)
        .resizable(false)
        .build();
    dialog.add_css_class("muse-window");

    let box_v = gtk::Box::new(gtk::Orientation::Vertical, 14);
    box_v.set_margin_top(20);
    box_v.set_margin_bottom(20);
    box_v.set_margin_start(20);
    box_v.set_margin_end(20);

    let title = gtk::Label::new(Some("SELECT YOUR MUSIC FOLDER"));
    title.set_halign(gtk::Align::Start);
    title.add_css_class("muse-page-title");
    box_v.append(&title);

    let desc = gtk::Label::new(Some(
        "Muse plays your local music files offline without modifying or moving them. Choose a folder to scan your music library now.",
    ));
    desc.set_halign(gtk::Align::Start);
    desc.set_wrap(true);
    box_v.append(&desc);

    let btn_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    btn_row.set_halign(gtk::Align::End);

    let skip_btn = gtk::Button::with_label("Later");
    skip_btn.add_css_class("muse-btn");
    {
        let dlg = dialog.clone();
        skip_btn.connect_clicked(move |_| dlg.close());
    }
    btn_row.append(&skip_btn);

    let pick_btn = gtk::Button::with_label("Choose Music Folder");
    pick_btn.add_css_class("muse-btn-primary");
    {
        let dlg = dialog.clone();
        let win_weak = window.downgrade();
        pick_btn.connect_clicked(move |_| {
            dlg.close();
            let Some(win) = win_weak.upgrade() else {
                return;
            };
            #[allow(deprecated)]
            let fd = gtk::FileChooserDialog::new(
                Some("Select Music Folder"),
                Some(&win),
                gtk::FileChooserAction::SelectFolder,
                &[
                    ("Cancel", gtk::ResponseType::Cancel),
                    ("Select", gtk::ResponseType::Accept),
                ],
            );
            let st_inner = state.clone();
            let cb_inner = callbacks.clone();
            fd.connect_response(move |d, resp| {
                if resp == gtk::ResponseType::Accept {
                    #[allow(deprecated)]
                    if let Some(file) = d.file() {
                        if let Some(path) = file.path() {
                            let p_str = path.to_string_lossy().to_string();
                            {
                                let mut inner = st_inner.borrow_mut();
                                if !inner.settings.music_folders.contains(&p_str) {
                                    inner.settings.music_folders.push(p_str.clone());
                                    let _ = inner.db.save_settings(&inner.settings);
                                }
                            }
                            (cb_inner.refresh_views)();
                            (cb_inner.start_scan)();
                        }
                    }
                }
                d.close();
            });
            fd.present();
        });
    }
    btn_row.append(&pick_btn);
    box_v.append(&btn_row);

    dialog.set_child(Some(&box_v));
    dialog.present();
}

fn open_add_to_playlist_dialog(
    window: &adw::ApplicationWindow,
    state: &SharedState,
    track: Track,
    show_toast: &Rc<dyn Fn(String)>,
    refresh_views: &Rc<dyn Fn()>,
) {
    let dialog = gtk::Window::builder()
        .title("Add to Playlist")
        .transient_for(window)
        .modal(true)
        .default_width(380)
        .build();
    dialog.add_css_class("muse-window");

    let vbox = gtk::Box::new(gtk::Orientation::Vertical, 12);
    vbox.set_margin_top(18);
    vbox.set_margin_bottom(18);
    vbox.set_margin_start(18);
    vbox.set_margin_end(18);

    let heading = gtk::Label::new(Some(&format!("Add '{}' to:", track.display_title())));
    heading.set_halign(gtk::Align::Start);
    heading.set_ellipsize(gtk::pango::EllipsizeMode::End);
    heading.add_css_class("muse-section-title");
    vbox.append(&heading);

    let playlists = state.borrow().db.list_playlists().unwrap_or_default();
    for pl in playlists {
        let btn = gtk::Button::with_label(&format!("{} ({} tracks)", pl.name, pl.track_count));
        btn.add_css_class("muse-btn");
        let st = state.clone();
        let toast = show_toast.clone();
        let refresh = refresh_views.clone();
        let dlg = dialog.clone();
        let pl_name = pl.name.clone();
        let tid = track.id;
        btn.connect_clicked(move |_| {
            match st.borrow().db.add_track_to_playlist(pl.id, tid) {
                Ok(()) => {
                    toast(format!("Added to '{}'", pl_name));
                    refresh();
                }
                Err(e) => toast(format!("Error: {}", e)),
            }
            dlg.close();
        });
        vbox.append(&btn);
    }

    // Quick create + add row
    let create_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let entry = gtk::Entry::new();
    entry.set_placeholder_text(Some("Or create new playlist..."));
    entry.set_hexpand(true);
    entry.add_css_class("muse-entry");
    create_row.append(&entry);

    let create_btn = gtk::Button::with_label("Create & Add");
    create_btn.add_css_class("muse-btn-primary");
    {
        let st = state.clone();
        let toast = show_toast.clone();
        let refresh = refresh_views.clone();
        let dlg = dialog.clone();
        let tid = track.id;
        create_btn.connect_clicked(move |_| {
            let name = entry.text().to_string();
            let res = {
                let inner = st.borrow();
                inner
                    .db
                    .create_playlist(&name)
                    .and_then(|pl_id| inner.db.add_track_to_playlist(pl_id, tid))
            };
            match res {
                Ok(()) => {
                    toast(format!("Created '{}' and added track", name.trim()));
                    refresh();
                    dlg.close();
                }
                Err(e) => toast(format!("Error: {}", e)),
            }
        });
    }
    create_row.append(&create_btn);
    vbox.append(&create_row);

    dialog.set_child(Some(&vbox));
    dialog.present();
}
