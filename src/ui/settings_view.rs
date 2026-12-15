use gtk4 as gtk;
use gtk::gio;
use gtk::prelude::*;

use crate::audio::AudioEngine;
use crate::models::{ThemePreference, UiIntensity};
use crate::ui::state::{SharedState, UiCallbacks};

pub struct SettingsView {
    pub root: gtk::ScrolledWindow,
    folders_box: gtk::Box,
    scan_status_label: gtk::Label,
}

impl SettingsView {
    pub fn new(
        window: &impl IsA<gtk::Window>,
        state: SharedState,
        callbacks: UiCallbacks,
    ) -> Self {
        let content = gtk::Box::new(gtk::Orientation::Vertical, 18);
        content.set_margin_top(20);
        content.set_margin_bottom(28);
        content.set_margin_start(24);
        content.set_margin_end(24);

        let title = gtk::Label::new(Some("SETTINGS"));
        title.set_halign(gtk::Align::Start);
        title.add_css_class("muse-page-title");
        content.append(&title);

        // === 1. Music Library Folders ===
        let lib_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
        lib_card.add_css_class("muse-card");

        let lib_heading = gtk::Label::new(Some("MUSIC LIBRARY FOLDERS"));
        lib_heading.set_halign(gtk::Align::Start);
        lib_heading.add_css_class("muse-section-title");
        lib_card.append(&lib_heading);

        let folders_box = gtk::Box::new(gtk::Orientation::Vertical, 6);
        lib_card.append(&folders_box);

        let folder_actions = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        let add_folder_btn = gtk::Button::with_label("+ Add Music Folder");
        add_folder_btn.add_css_class("muse-btn-primary");
        {
            let win_weak = window.downgrade();
            let st = state.clone();
            let cb = callbacks.clone();
            add_folder_btn.connect_clicked(move |_| {
                let Some(win) = win_weak.upgrade() else {
                    return;
                };
                #[allow(deprecated)]
                let dialog = gtk::FileChooserDialog::new(
                    Some("Select Music Folder"),
                    Some(&win),
                    gtk::FileChooserAction::SelectFolder,
                    &[
                        ("Cancel", gtk::ResponseType::Cancel),
                        ("Select", gtk::ResponseType::Accept),
                    ],
                );
                let st_inner = st.clone();
                let cb_inner = cb.clone();
                dialog.connect_response(move |dlg, resp| {
                    if resp == gtk::ResponseType::Accept {
                        #[allow(deprecated)]
                        if let Some(file) = dlg.file() {
                            if let Some(path) = file.path() {
                                let path_str = path.to_string_lossy().to_string();
                                let added = {
                                    let mut inner = st_inner.borrow_mut();
                                    if !inner.settings.music_folders.contains(&path_str) {
                                        inner.settings.music_folders.push(path_str.clone());
                                        let _ = inner.db.save_settings(&inner.settings);
                                        true
                                    } else {
                                        false
                                    }
                                };
                                if added {
                                    (cb_inner.show_toast)(format!("Added folder: {}", path_str));
                                    (cb_inner.refresh_views)();
                                    (cb_inner.start_scan)();
                                } else {
                                    (cb_inner.show_toast)("Folder already in library".to_string());
                                }
                            }
                        }
                    }
                    dlg.close();
                });
                dialog.present();
            });
        }
        folder_actions.append(&add_folder_btn);

        let rescan_btn = gtk::Button::with_label("Rescan Library");
        rescan_btn.add_css_class("muse-btn-mint");
        {
            let cb = callbacks.clone();
            rescan_btn.connect_clicked(move |_| (cb.start_scan)());
        }
        folder_actions.append(&rescan_btn);

        let scan_status_label = gtk::Label::new(Some("Idle"));
        scan_status_label.add_css_class("muse-muted");
        scan_status_label.set_valign(gtk::Align::Center);
        folder_actions.append(&scan_status_label);

        lib_card.append(&folder_actions);
        content.append(&lib_card);

        // === 2. Appearance (Theme & Neobrutalist Intensity) ===
        let ui_card = gtk::Box::new(gtk::Orientation::Vertical, 12);
        ui_card.add_css_class("muse-card");

        let ui_heading = gtk::Label::new(Some("APPEARANCE & NEOBRUTALIST STYLE"));
        ui_heading.set_halign(gtk::Align::Start);
        ui_heading.add_css_class("muse-section-title");
        ui_card.append(&ui_heading);

        // Theme row
        let theme_row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let theme_lbl = gtk::Label::new(Some("Theme Preference"));
        theme_lbl.set_hexpand(true);
        theme_lbl.set_halign(gtk::Align::Start);
        theme_row.append(&theme_lbl);

        let theme_dd = gtk::DropDown::from_strings(&["System", "Light", "Dark"]);
        theme_dd.add_css_class("muse-btn");
        let init_theme_idx = match state.borrow().settings.theme {
            ThemePreference::System => 0,
            ThemePreference::Light => 1,
            ThemePreference::Dark => 2,
        };
        theme_dd.set_selected(init_theme_idx);
        {
            let st = state.clone();
            let cb = callbacks.clone();
            theme_dd.connect_selected_notify(move |dd| {
                let pref = match dd.selected() {
                    1 => ThemePreference::Light,
                    2 => ThemePreference::Dark,
                    _ => ThemePreference::System,
                };
                {
                    let mut inner = st.borrow_mut();
                    inner.settings.theme = pref;
                    let _ = inner.db.save_settings(&inner.settings);
                }
                (cb.apply_theme)();
            });
        }
        theme_row.append(&theme_dd);
        ui_card.append(&theme_row);

        // Neobrutalist Intensity row
        let int_row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let int_lbl = gtk::Label::new(Some("Neobrutalist Border & Shadow Intensity"));
        int_lbl.set_hexpand(true);
        int_lbl.set_halign(gtk::Align::Start);
        int_row.append(&int_lbl);

        let int_dd = gtk::DropDown::from_strings(&["Subtle (2px)", "Standard (3px)", "Bold (4px)"]);
        int_dd.add_css_class("muse-btn");
        let init_int_idx = match state.borrow().settings.ui_intensity {
            UiIntensity::Subtle => 0,
            UiIntensity::Standard => 1,
            UiIntensity::Bold => 2,
        };
        int_dd.set_selected(init_int_idx);
        {
            let st = state.clone();
            let cb = callbacks.clone();
            int_dd.connect_selected_notify(move |dd| {
                let intensity = match dd.selected() {
                    0 => UiIntensity::Subtle,
                    2 => UiIntensity::Bold,
                    _ => UiIntensity::Standard,
                };
                {
                    let mut inner = st.borrow_mut();
                    inner.settings.ui_intensity = intensity;
                    let _ = inner.db.save_settings(&inner.settings);
                }
                (cb.apply_theme)();
            });
        }
        int_row.append(&int_dd);
        ui_card.append(&int_row);
        content.append(&ui_card);

        // === 3. Playback & Lyrics Preferences ===
        let pb_card = gtk::Box::new(gtk::Orientation::Vertical, 12);
        pb_card.add_css_class("muse-card");

        let pb_heading = gtk::Label::new(Some("PLAYBACK & LYRICS"));
        pb_heading.set_halign(gtk::Align::Start);
        pb_heading.add_css_class("muse-section-title");
        pb_card.append(&pb_heading);

        // Default Volume
        let vol_row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let vol_lbl = gtk::Label::new(Some("Default Volume"));
        vol_lbl.set_hexpand(true);
        vol_lbl.set_halign(gtk::Align::Start);
        vol_row.append(&vol_lbl);

        let vol_scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 1.0);
        vol_scale.set_size_request(180, -1);
        vol_scale.set_value(state.borrow().settings.default_volume * 100.0);
        vol_scale.add_css_class("muse-scale");
        {
            let st = state.clone();
            vol_scale.connect_value_changed(move |sc| {
                let v = (sc.value() / 100.0).clamp(0.0, 1.0);
                let mut inner = st.borrow_mut();
                inner.settings.default_volume = v;
                let _ = inner.db.save_settings(&inner.settings);
            });
        }
        vol_row.append(&vol_scale);
        pb_card.append(&vol_row);

        // Gapless playback
        let gap_row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let gap_lbl = gtk::Label::new(Some("Gapless Playback (GStreamer about-to-finish)"));
        gap_lbl.set_hexpand(true);
        gap_lbl.set_halign(gtk::Align::Start);
        gap_row.append(&gap_lbl);

        let gap_switch = gtk::Switch::new();
        gap_switch.set_active(state.borrow().settings.gapless_playback);
        {
            let st = state.clone();
            gap_switch.connect_state_set(move |_, active| {
                let mut inner = st.borrow_mut();
                inner.settings.gapless_playback = active;
                inner.audio.set_gapless_enabled(active);
                let _ = inner.db.save_settings(&inner.settings);
                gtk::glib::Propagation::Proceed
            });
        }
        gap_row.append(&gap_switch);
        pb_card.append(&gap_row);

        // Show LRC metadata
        let lrc_meta_row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let lrc_meta_lbl = gtk::Label::new(Some("Display LRC Metadata ([ti:], [ar:], [al:], [by:])"));
        lrc_meta_lbl.set_hexpand(true);
        lrc_meta_lbl.set_halign(gtk::Align::Start);
        lrc_meta_row.append(&lrc_meta_lbl);

        let lrc_meta_switch = gtk::Switch::new();
        lrc_meta_switch.set_active(state.borrow().settings.show_lrc_metadata);
        {
            let st = state.clone();
            let cb = callbacks.clone();
            lrc_meta_switch.connect_state_set(move |_, active| {
                {
                    let mut inner = st.borrow_mut();
                    inner.settings.show_lrc_metadata = active;
                    let _ = inner.db.save_settings(&inner.settings);
                }
                (cb.refresh_views)();
                gtk::glib::Propagation::Proceed
            });
        }
        lrc_meta_row.append(&lrc_meta_switch);
        pb_card.append(&lrc_meta_row);

        // Lyrics Offset SpinButton
        let off_row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let off_lbl = gtk::Label::new(Some("Global Lyrics Offset (ms)"));
        off_lbl.set_hexpand(true);
        off_lbl.set_halign(gtk::Align::Start);
        off_row.append(&off_lbl);

        let off_spin = gtk::SpinButton::with_range(-10_000.0, 10_000.0, 50.0);
        off_spin.set_value(state.borrow().settings.lyrics_offset_ms as f64);
        off_spin.add_css_class("muse-entry");
        {
            let st = state.clone();
            off_spin.connect_value_changed(move |sp| {
                let mut inner = st.borrow_mut();
                inner.settings.lyrics_offset_ms = sp.value() as i64;
                let _ = inner.db.save_settings(&inner.settings);
            });
        }
        off_row.append(&off_spin);
        pb_card.append(&off_row);

        content.append(&pb_card);

        // === 4. Detected GStreamer Audio Format Support (Honest runtime inspection) ===
        let fmt_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
        fmt_card.add_css_class("muse-card");

        let fmt_heading = gtk::Label::new(Some("AUDIO FORMAT & DECODER STATUS (GSTREAMER)"));
        fmt_heading.set_halign(gtk::Align::Start);
        fmt_heading.add_css_class("muse-section-title");
        fmt_card.append(&fmt_heading);

        for status in AudioEngine::probe_supported_formats() {
            let r = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            let name = gtk::Label::new(Some(status.format));
            name.set_width_chars(12);
            name.set_halign(gtk::Align::Start);
            name.add_css_class("muse-track-title");
            r.append(&name);

            let badge = gtk::Label::new(Some(if status.available {
                "AVAILABLE"
            } else {
                "MISSING"
            }));
            badge.add_css_class(if status.available {
                "muse-badge-ok"
            } else {
                "muse-badge-warn"
            });
            r.append(&badge);

            let detail = gtk::Label::new(Some(&status.detail));
            detail.add_css_class("muse-muted");
            detail.set_halign(gtk::Align::Start);
            r.append(&detail);

            fmt_card.append(&r);
        }
        content.append(&fmt_card);

        let root = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .hexpand(true)
            .child(&content)
            .build();

        Self {
            root,
            folders_box,
            scan_status_label,
        }
    }

    pub fn set_scan_status(&self, msg: &str) {
        self.scan_status_label.set_label(msg);
    }

    pub fn refresh(&self, state: &SharedState, callbacks: &UiCallbacks) {
        while let Some(child) = self.folders_box.first_child() {
            self.folders_box.remove(&child);
        }

        let folders = state.borrow().settings.music_folders.clone();
        if folders.is_empty() {
            let empty = gtk::Label::new(Some("No music folders added yet."));
            empty.set_halign(gtk::Align::Start);
            empty.add_css_class("muse-muted");
            self.folders_box.append(&empty);
            return;
        }

        for folder in folders {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            row.add_css_class("muse-track-row");

            let lbl = gtk::Label::new(Some(&folder));
            lbl.set_hexpand(true);
            lbl.set_halign(gtk::Align::Start);
            lbl.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
            row.append(&lbl);

            let rm_btn = gtk::Button::with_label("Remove");
            rm_btn.add_css_class("muse-btn-danger");
            {
                let st = state.clone();
                let cb = callbacks.clone();
                let f = folder.clone();
                rm_btn.connect_clicked(move |_| {
                    {
                        let mut inner = st.borrow_mut();
                        inner.settings.music_folders.retain(|x| x != &f);
                        let _ = inner.db.save_settings(&inner.settings);
                    }
                    (cb.show_toast)(format!("Removed folder: {}", f));
                    (cb.refresh_views)();
                });
            }
            row.append(&rm_btn);
            self.folders_box.append(&row);
        }
    }
}
