use gtk4 as gtk;
use gtk::prelude::*;

use crate::models::{SortField, SortOrder, Track};
use crate::ui::artwork_widget::create_artwork_widget;
use crate::ui::state::{SharedState, UiCallbacks};

pub struct LibraryView {
    pub root: gtk::Box,
    tracks_container: gtk::Box,
    count_label: gtk::Label,
    view_toggle_btn: gtk::Button,
    order_btn: gtk::Button,
}

impl LibraryView {
    pub fn new(state: SharedState, callbacks: UiCallbacks) -> Self {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 12);
        root.set_margin_top(20);
        root.set_margin_bottom(12);
        root.set_margin_start(24);
        root.set_margin_end(24);
        root.set_vexpand(true);
        root.set_hexpand(true);

        // Header Row
        let header = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let title = gtk::Label::new(Some("LIBRARY"));
        title.set_halign(gtk::Align::Start);
        title.add_css_class("muse-page-title");
        header.append(&title);

        let count_label = gtk::Label::new(Some("0 tracks"));
        count_label.set_valign(gtk::Align::End);
        count_label.set_margin_bottom(4);
        count_label.add_css_class("muse-muted");
        header.append(&count_label);

        let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        spacer.set_hexpand(true);
        header.append(&spacer);

        let rescan_btn = gtk::Button::with_label("Rescan");
        rescan_btn.add_css_class("muse-btn");
        {
            let cb = callbacks.clone();
            rescan_btn.connect_clicked(move |_| (cb.start_scan)());
        }
        header.append(&rescan_btn);

        root.append(&header);

        // Toolbar: Search + Sort + Asc/Desc + List/Grid toggle
        let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 10);

        let search_entry = gtk::SearchEntry::new();
        search_entry.set_placeholder_text(Some("Search title, artist, album, genre..."));
        search_entry.set_hexpand(true);
        search_entry.add_css_class("muse-entry");
        toolbar.append(&search_entry);

        let sort_labels: Vec<&str> = vec![
            SortField::Title.label(),
            SortField::Artist.label(),
            SortField::Album.label(),
            SortField::Duration.label(),
            SortField::DateAdded.label(),
        ];
        let sort_dropdown = gtk::DropDown::from_strings(&sort_labels);
        sort_dropdown.add_css_class("muse-btn");
        toolbar.append(&sort_dropdown);

        let order_btn = gtk::Button::with_label("ASC");
        order_btn.add_css_class("muse-btn");
        toolbar.append(&order_btn);

        let view_toggle_btn = gtk::Button::with_label("Grid View");
        view_toggle_btn.add_css_class("muse-btn");
        toolbar.append(&view_toggle_btn);

        root.append(&toolbar);

        // Scrollable tracks container
        let tracks_container = gtk::Box::new(gtk::Orientation::Vertical, 6);
        let scroller = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .hexpand(true)
            .child(&tracks_container)
            .build();
        root.append(&scroller);

        // Wire toolbar signals
        {
            let st = state.clone();
            let cb = callbacks.clone();
            search_entry.connect_search_changed(move |entry| {
                st.borrow_mut().search_query = entry.text().to_string();
                (cb.refresh_views)();
            });
        }

        {
            let st = state.clone();
            let cb = callbacks.clone();
            sort_dropdown.connect_selected_notify(move |dd| {
                let field = match dd.selected() {
                    0 => SortField::Title,
                    1 => SortField::Artist,
                    2 => SortField::Album,
                    3 => SortField::Duration,
                    4 => SortField::DateAdded,
                    _ => SortField::Title,
                };
                st.borrow_mut().sort_field = field;
                (cb.refresh_views)();
            });
        }

        {
            let st = state.clone();
            let cb = callbacks.clone();
            let btn = order_btn.clone();
            order_btn.connect_clicked(move |_| {
                let next = match st.borrow().sort_order {
                    SortOrder::Asc => SortOrder::Desc,
                    SortOrder::Desc => SortOrder::Asc,
                };
                st.borrow_mut().sort_order = next;
                btn.set_label(match next {
                    SortOrder::Asc => "ASC",
                    SortOrder::Desc => "DESC",
                });
                (cb.refresh_views)();
            });
        }

        {
            let st = state.clone();
            let cb = callbacks.clone();
            let btn = view_toggle_btn.clone();
            view_toggle_btn.connect_clicked(move |_| {
                let grid = {
                    let mut inner = st.borrow_mut();
                    inner.library_grid_mode = !inner.library_grid_mode;
                    inner.library_grid_mode
                };
                btn.set_label(if grid { "List View" } else { "Grid View" });
                (cb.refresh_views)();
            });
        }

        Self {
            root,
            tracks_container,
            count_label,
            view_toggle_btn,
            order_btn,
        }
    }

    pub fn refresh(&self, state: &SharedState, callbacks: &UiCallbacks) {
        while let Some(child) = self.tracks_container.first_child() {
            self.tracks_container.remove(&child);
        }

        let (tracks, grid_mode, sort_order) = {
            let st = state.borrow();
            let q = if st.search_query.trim().is_empty() {
                None
            } else {
                Some(st.search_query.as_str())
            };
            let list = st
                .db
                .list_tracks(st.sort_field, st.sort_order, q)
                .unwrap_or_default();
            (list, st.library_grid_mode, st.sort_order)
        };

        self.order_btn.set_label(match sort_order {
            SortOrder::Asc => "ASC",
            SortOrder::Desc => "DESC",
        });
        self.view_toggle_btn
            .set_label(if grid_mode { "List View" } else { "Grid View" });
        self.count_label
            .set_label(&format!("{} tracks", tracks.len()));

        if tracks.is_empty() {
            let empty = gtk::Label::new(Some(
                "No tracks found. Add a music folder in Settings or adjust your search.",
            ));
            empty.set_margin_top(40);
            empty.add_css_class("muse-muted");
            self.tracks_container.append(&empty);
            return;
        }

        if grid_mode {
            self.render_grid(&tracks, state, callbacks);
        } else {
            self.render_list(&tracks, state, callbacks);
        }
    }

    fn render_list(&self, tracks: &[Track], state: &SharedState, callbacks: &UiCallbacks) {
        let all_tracks = tracks.to_vec();
        for (idx, track) in tracks.iter().enumerate() {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
            row.add_css_class("muse-track-row");
            if !track.is_available {
                row.add_css_class("muse-track-row-unavailable");
            }

            let art = {
                let mut st = state.borrow_mut();
                create_artwork_widget(track.artwork_path.as_deref(), 44, &mut st.artwork_cache)
            };
            row.append(&art);

            // Clickable track info area to play
            let play_btn = gtk::Button::new();
            play_btn.set_has_frame(false);
            play_btn.set_hexpand(true);

            let info = gtk::Box::new(gtk::Orientation::Vertical, 2);
            let title_lbl = gtk::Label::new(Some(track.display_title()));
            title_lbl.set_halign(gtk::Align::Start);
            title_lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);
            title_lbl.add_css_class("muse-track-title");
            info.append(&title_lbl);

            let sub_text = format!("{} — {}", track.display_artist(), track.display_album());
            let sub_lbl = gtk::Label::new(Some(&sub_text));
            sub_lbl.set_halign(gtk::Align::Start);
            sub_lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);
            sub_lbl.add_css_class("muse-muted");
            info.append(&sub_lbl);

            play_btn.set_child(Some(&info));
            {
                let list = all_tracks.clone();
                let cb = callbacks.clone();
                play_btn.connect_clicked(move |_| (cb.play_tracks)(list.clone(), idx));
            }
            row.append(&play_btn);

            if !track.is_available {
                let unavail = gtk::Label::new(Some("MISSING"));
                unavail.add_css_class("muse-badge-warn");
                unavail.set_valign(gtk::Align::Center);
                row.append(&unavail);
            } else {
                let fmt_badge = gtk::Label::new(Some(&track.format));
                fmt_badge.add_css_class("muse-badge");
                fmt_badge.set_valign(gtk::Align::Center);
                row.append(&fmt_badge);
            }

            let dur_lbl = gtk::Label::new(Some(&track.formatted_duration()));
            dur_lbl.add_css_class("muse-muted");
            dur_lbl.set_valign(gtk::Align::Center);
            dur_lbl.set_width_chars(6);
            row.append(&dur_lbl);

            let add_pl_btn = gtk::Button::with_label("+PL");
            add_pl_btn.set_tooltip_text(Some("Add to Playlist"));
            add_pl_btn.add_css_class("muse-btn");
            add_pl_btn.set_valign(gtk::Align::Center);
            {
                let tr = track.clone();
                let cb = callbacks.clone();
                add_pl_btn.connect_clicked(move |_| (cb.add_to_playlist)(tr.clone()));
            }
            row.append(&add_pl_btn);

            self.tracks_container.append(&row);
        }
    }

    fn render_grid(&self, tracks: &[Track], state: &SharedState, callbacks: &UiCallbacks) {
        let flow = gtk::FlowBox::new();
        flow.set_selection_mode(gtk::SelectionMode::None);
        flow.set_column_spacing(14);
        flow.set_row_spacing(14);
        flow.set_max_children_per_line(5);
        flow.set_min_children_per_line(2);

        let all_tracks = tracks.to_vec();
        for (idx, track) in tracks.iter().enumerate() {
            let card = gtk::Box::new(gtk::Orientation::Vertical, 8);
            card.add_css_class("muse-card");
            card.set_size_request(160, -1);

            let art = {
                let mut st = state.borrow_mut();
                create_artwork_widget(track.artwork_path.as_deref(), 132, &mut st.artwork_cache)
            };
            art.set_halign(gtk::Align::Center);
            card.append(&art);

            let title_lbl = gtk::Label::new(Some(track.display_title()));
            title_lbl.set_halign(gtk::Align::Start);
            title_lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);
            title_lbl.set_max_width_chars(18);
            title_lbl.add_css_class("muse-track-title");
            card.append(&title_lbl);

            let artist_lbl = gtk::Label::new(Some(track.display_artist()));
            artist_lbl.set_halign(gtk::Align::Start);
            artist_lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);
            artist_lbl.set_max_width_chars(18);
            artist_lbl.add_css_class("muse-muted");
            card.append(&artist_lbl);

            let actions = gtk::Box::new(gtk::Orientation::Horizontal, 6);
            let play_btn = gtk::Button::with_label("Play");
            play_btn.add_css_class("muse-btn-primary");
            play_btn.set_hexpand(true);
            {
                let list = all_tracks.clone();
                let cb = callbacks.clone();
                play_btn.connect_clicked(move |_| (cb.play_tracks)(list.clone(), idx));
            }
            actions.append(&play_btn);

            let add_btn = gtk::Button::with_label("+PL");
            add_btn.add_css_class("muse-btn");
            {
                let tr = track.clone();
                let cb = callbacks.clone();
                add_btn.connect_clicked(move |_| (cb.add_to_playlist)(tr.clone()));
            }
            actions.append(&add_btn);

            card.append(&actions);
            flow.insert(&card, -1);
        }

        self.tracks_container.append(&flow);
    }
}
