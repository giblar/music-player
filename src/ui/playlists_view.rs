use gtk4 as gtk;
use gtk::prelude::*;

use crate::ui::state::{SharedState, UiCallbacks};

pub struct PlaylistsView {
    pub root: gtk::Box,
    playlists_list: gtk::Box,
    detail_box: gtk::Box,
}

impl PlaylistsView {
    pub fn new(state: SharedState, callbacks: UiCallbacks) -> Self {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 14);
        root.set_margin_top(20);
        root.set_margin_bottom(16);
        root.set_margin_start(24);
        root.set_margin_end(24);
        root.set_vexpand(true);
        root.set_hexpand(true);

        // Header + Create new playlist bar
        let header = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let title = gtk::Label::new(Some("PLAYLISTS"));
        title.set_halign(gtk::Align::Start);
        title.add_css_class("muse-page-title");
        header.append(&title);

        let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        spacer.set_hexpand(true);
        header.append(&spacer);

        let name_entry = gtk::Entry::new();
        name_entry.set_placeholder_text(Some("New playlist name..."));
        name_entry.set_width_chars(22);
        name_entry.add_css_class("muse-entry");
        header.append(&name_entry);

        let create_btn = gtk::Button::with_label("+ Create");
        create_btn.add_css_class("muse-btn-primary");
        {
            let st = state.clone();
            let cb = callbacks.clone();
            let entry = name_entry.clone();
            create_btn.connect_clicked(move |_| {
                let name = entry.text().to_string();
                let res = st.borrow().db.create_playlist(&name);
                match res {
                    Ok(new_id) => {
                        entry.set_text("");
                        st.borrow_mut().selected_playlist_id = Some(new_id);
                        (cb.show_toast)(format!("Created playlist '{}'", name.trim()));
                        (cb.refresh_views)();
                    }
                    Err(e) => (cb.show_toast)(format!("Error: {}", e)),
                }
            });
        }
        header.append(&create_btn);
        root.append(&header);

        // Split pane: left playlist list, right selected playlist tracks
        let split = gtk::Box::new(gtk::Orientation::Horizontal, 16);
        split.set_vexpand(true);
        split.set_hexpand(true);

        let playlists_list = gtk::Box::new(gtk::Orientation::Vertical, 8);
        let left_scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .width_request(240)
            .child(&playlists_list)
            .build();
        split.append(&left_scroll);

        let detail_box = gtk::Box::new(gtk::Orientation::Vertical, 10);
        let right_scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .hexpand(true)
            .child(&detail_box)
            .build();
        split.append(&right_scroll);

        root.append(&split);

        Self {
            root,
            playlists_list,
            detail_box,
        }
    }

    pub fn refresh(&self, state: &SharedState, callbacks: &UiCallbacks) {
        clear_box(&self.playlists_list);
        clear_box(&self.detail_box);

        let playlists = state.borrow().db.list_playlists().unwrap_or_default();
        let selected_id = {
            let mut st = state.borrow_mut();
            if st.selected_playlist_id.is_none() {
                st.selected_playlist_id = playlists.first().map(|p| p.id);
            } else if let Some(sel) = st.selected_playlist_id {
                if !playlists.iter().any(|p| p.id == sel) {
                    st.selected_playlist_id = playlists.first().map(|p| p.id);
                }
            }
            st.selected_playlist_id
        };

        if playlists.is_empty() {
            let lbl = gtk::Label::new(Some("No playlists yet. Create one above!"));
            lbl.set_halign(gtk::Align::Start);
            lbl.add_css_class("muse-muted");
            self.playlists_list.append(&lbl);
            return;
        }

        for pl in &playlists {
            let btn = gtk::Button::new();
            btn.add_css_class("muse-nav-btn");
            if Some(pl.id) == selected_id {
                btn.add_css_class("muse-nav-active");
            }

            let b = gtk::Box::new(gtk::Orientation::Vertical, 2);
            let name_lbl = gtk::Label::new(Some(&pl.name));
            name_lbl.set_halign(gtk::Align::Start);
            name_lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);
            b.append(&name_lbl);

            let count_lbl = gtk::Label::new(Some(&format!("{} tracks", pl.track_count)));
            count_lbl.set_halign(gtk::Align::Start);
            count_lbl.add_css_class("muse-muted");
            b.append(&count_lbl);

            btn.set_child(Some(&b));

            let pl_id = pl.id;
            let st = state.clone();
            let cb = callbacks.clone();
            btn.connect_clicked(move |_| {
                st.borrow_mut().selected_playlist_id = Some(pl_id);
                (cb.refresh_views)();
            });
            self.playlists_list.append(&btn);
        }

        if let Some(sel_id) = selected_id {
            if let Some(pl) = playlists.iter().find(|p| p.id == sel_id) {
                self.render_playlist_detail(pl.id, &pl.name, state, callbacks);
            }
        }
    }

    fn render_playlist_detail(
        &self,
        playlist_id: i64,
        playlist_name: &str,
        state: &SharedState,
        callbacks: &UiCallbacks,
    ) {
        let tracks = state
            .borrow()
            .db
            .get_playlist_tracks(playlist_id)
            .unwrap_or_default();

        // Header card with Play All, Rename, Delete
        let card = gtk::Box::new(gtk::Orientation::Vertical, 10);
        card.add_css_class("muse-card");

        let top = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        let title_lbl = gtk::Label::new(Some(playlist_name));
        title_lbl.set_halign(gtk::Align::Start);
        title_lbl.set_hexpand(true);
        title_lbl.add_css_class("muse-section-title");
        top.append(&title_lbl);

        let play_btn = gtk::Button::with_label("▶ Play All");
        play_btn.add_css_class("muse-btn-primary");
        {
            let list = tracks.clone();
            let cb = callbacks.clone();
            play_btn.connect_clicked(move |_| {
                if list.is_empty() {
                    (cb.show_toast)("Playlist is empty".to_string());
                } else {
                    (cb.play_tracks)(list.clone(), 0);
                }
            });
        }
        top.append(&play_btn);

        let delete_btn = gtk::Button::with_label("Delete");
        delete_btn.add_css_class("muse-btn-danger");
        {
            let st = state.clone();
            let cb = callbacks.clone();
            let name = playlist_name.to_string();
            delete_btn.connect_clicked(move |_| {
                if let Err(e) = st.borrow().db.delete_playlist(playlist_id) {
                    (cb.show_toast)(format!("Delete failed: {}", e));
                } else {
                    st.borrow_mut().selected_playlist_id = None;
                    (cb.show_toast)(format!("Deleted playlist '{}'", name));
                    (cb.refresh_views)();
                }
            });
        }
        top.append(&delete_btn);
        card.append(&top);

        // Rename row
        let rename_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let rename_entry = gtk::Entry::new();
        rename_entry.set_text(playlist_name);
        rename_entry.set_hexpand(true);
        rename_entry.add_css_class("muse-entry");
        rename_row.append(&rename_entry);

        let rename_btn = gtk::Button::with_label("Rename");
        rename_btn.add_css_class("muse-btn");
        {
            let st = state.clone();
            let cb = callbacks.clone();
            let entry = rename_entry.clone();
            rename_btn.connect_clicked(move |_| {
                let new_name = entry.text().to_string();
                match st.borrow().db.rename_playlist(playlist_id, &new_name) {
                    Ok(()) => {
                        (cb.show_toast)(format!("Renamed playlist to '{}'", new_name.trim()));
                        (cb.refresh_views)();
                    }
                    Err(e) => (cb.show_toast)(format!("Rename error: {}", e)),
                }
            });
        }
        rename_row.append(&rename_btn);
        card.append(&rename_row);
        self.detail_box.append(&card);

        if tracks.is_empty() {
            let empty = gtk::Label::new(Some(
                "No songs in this playlist yet. Use '+PL' on any track in Library to add songs.",
            ));
            empty.set_halign(gtk::Align::Start);
            empty.set_margin_top(12);
            empty.add_css_class("muse-muted");
            self.detail_box.append(&empty);
            return;
        }

        let total = tracks.len();
        for (idx, track) in tracks.iter().enumerate() {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            row.add_css_class("muse-track-row");

            let num_lbl = gtk::Label::new(Some(&format!("{:02}", idx + 1)));
            num_lbl.add_css_class("muse-muted");
            num_lbl.set_width_chars(3);
            row.append(&num_lbl);

            let play_row_btn = gtk::Button::new();
            play_row_btn.set_has_frame(false);
            play_row_btn.set_hexpand(true);

            let info = gtk::Box::new(gtk::Orientation::Vertical, 2);
            let t_lbl = gtk::Label::new(Some(track.display_title()));
            t_lbl.set_halign(gtk::Align::Start);
            t_lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);
            t_lbl.add_css_class("muse-track-title");
            info.append(&t_lbl);

            let a_lbl = gtk::Label::new(Some(&format!(
                "{} — {}",
                track.display_artist(),
                track.display_album()
            )));
            a_lbl.set_halign(gtk::Align::Start);
            a_lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);
            a_lbl.add_css_class("muse-muted");
            info.append(&a_lbl);

            play_row_btn.set_child(Some(&info));
            {
                let list = tracks.clone();
                let cb = callbacks.clone();
                play_row_btn.connect_clicked(move |_| (cb.play_tracks)(list.clone(), idx));
            }
            row.append(&play_row_btn);

            // Reorder up
            let up_btn = gtk::Button::with_label("↑");
            up_btn.add_css_class("muse-btn");
            up_btn.set_sensitive(idx > 0);
            {
                let st = state.clone();
                let cb = callbacks.clone();
                up_btn.connect_clicked(move |_| {
                    if idx > 0 {
                        let _ = st
                            .borrow()
                            .db
                            .reorder_playlist_track(playlist_id, idx, idx - 1);
                        (cb.refresh_views)();
                    }
                });
            }
            row.append(&up_btn);

            // Reorder down
            let down_btn = gtk::Button::with_label("↓");
            down_btn.add_css_class("muse-btn");
            down_btn.set_sensitive(idx + 1 < total);
            {
                let st = state.clone();
                let cb = callbacks.clone();
                down_btn.connect_clicked(move |_| {
                    if idx + 1 < total {
                        let _ = st
                            .borrow()
                            .db
                            .reorder_playlist_track(playlist_id, idx, idx + 1);
                        (cb.refresh_views)();
                    }
                });
            }
            row.append(&down_btn);

            // Remove
            let rm_btn = gtk::Button::with_label("✕");
            rm_btn.add_css_class("muse-btn-danger");
            {
                let st = state.clone();
                let cb = callbacks.clone();
                rm_btn.connect_clicked(move |_| {
                    let _ = st
                        .borrow()
                        .db
                        .remove_track_from_playlist(playlist_id, idx);
                    (cb.refresh_views)();
                });
            }
            row.append(&rm_btn);

            self.detail_box.append(&row);
        }
    }
}

fn clear_box(b: &gtk::Box) {
    while let Some(child) = b.first_child() {
        b.remove(&child);
    }
}
