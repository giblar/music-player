use gtk4 as gtk;
use gtk::prelude::*;

use crate::models::Track;
use crate::ui::artwork_widget::create_artwork_widget;
use crate::ui::state::{SharedState, UiCallbacks};

pub struct HomeView {
    pub root: gtk::ScrolledWindow,
    content_box: gtk::Box,
}

impl HomeView {
    pub fn new() -> Self {
        let content_box = gtk::Box::new(gtk::Orientation::Vertical, 20);
        content_box.set_margin_top(20);
        content_box.set_margin_bottom(24);
        content_box.set_margin_start(24);
        content_box.set_margin_end(24);

        let root = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .hexpand(true)
            .child(&content_box)
            .build();

        Self { root, content_box }
    }

    pub fn refresh(&self, state: &SharedState, callbacks: &UiCallbacks) {
        clear_box(&self.content_box);

        let title = gtk::Label::new(Some("HOME"));
        title.set_halign(gtk::Align::Start);
        title.add_css_class("muse-page-title");
        self.content_box.append(&title);

        let (recently_played, recently_added, most_played, playlists, total_tracks) = {
            let st = state.borrow();
            (
                st.db.recently_played_tracks(8).unwrap_or_default(),
                st.db.recently_added_tracks(8).unwrap_or_default(),
                st.db.most_played_tracks(8).unwrap_or_default(),
                st.db.list_playlists().unwrap_or_default(),
                st.db.track_count().unwrap_or(0),
            )
        };

        if total_tracks == 0 {
            let empty_card = gtk::Box::new(gtk::Orientation::Vertical, 12);
            empty_card.add_css_class("muse-card-accent");

            let heading = gtk::Label::new(Some("WELCOME TO MUSE"));
            heading.set_halign(gtk::Align::Start);
            heading.add_css_class("muse-section-title");
            empty_card.append(&heading);

            let desc = gtk::Label::new(Some(
                "Your local music library is empty. Add a music folder in Settings or click below to scan your collection.",
            ));
            desc.set_halign(gtk::Align::Start);
            desc.set_wrap(true);
            empty_card.append(&desc);

            let scan_btn = gtk::Button::with_label("Scan Music Library");
            scan_btn.set_halign(gtk::Align::Start);
            scan_btn.add_css_class("muse-btn");
            let cb = callbacks.clone();
            scan_btn.connect_clicked(move |_| (cb.start_scan)());
            empty_card.append(&scan_btn);

            self.content_box.append(&empty_card);
            return;
        }

        // Quick Access to Playlists
        if !playlists.is_empty() {
            let section_lbl = gtk::Label::new(Some("QUICK ACCESS — PLAYLISTS"));
            section_lbl.set_halign(gtk::Align::Start);
            section_lbl.add_css_class("muse-section-title");
            self.content_box.append(&section_lbl);

            let flow = gtk::FlowBox::new();
            flow.set_selection_mode(gtk::SelectionMode::None);
            flow.set_column_spacing(12);
            flow.set_row_spacing(12);
            flow.set_homogeneous(true);
            flow.set_max_children_per_line(4);

            for pl in playlists.into_iter().take(8) {
                let btn = gtk::Button::new();
                btn.add_css_class("muse-btn");
                let b = gtk::Box::new(gtk::Orientation::Vertical, 4);
                b.set_margin_top(6);
                b.set_margin_bottom(6);
                b.set_margin_start(6);
                b.set_margin_end(6);

                let name = gtk::Label::new(Some(&pl.name));
                name.set_halign(gtk::Align::Start);
                name.set_ellipsize(gtk::pango::EllipsizeMode::End);
                name.add_css_class("muse-track-title");
                b.append(&name);

                let count = gtk::Label::new(Some(&format!("{} tracks", pl.track_count)));
                count.set_halign(gtk::Align::Start);
                count.add_css_class("muse-muted");
                b.append(&count);

                btn.set_child(Some(&b));
                let pl_id = pl.id;
                let cb = callbacks.clone();
                btn.connect_clicked(move |_| (cb.open_playlist)(pl_id));
                flow.insert(&btn, -1);
            }
            self.content_box.append(&flow);
        }

        self.append_track_section("RECENTLY PLAYED", &recently_played, state, callbacks);
        self.append_track_section("MOST PLAYED", &most_played, state, callbacks);
        self.append_track_section("RECENTLY ADDED", &recently_added, state, callbacks);
    }

    fn append_track_section(
        &self,
        heading: &str,
        tracks: &[Track],
        state: &SharedState,
        callbacks: &UiCallbacks,
    ) {
        if tracks.is_empty() {
            return;
        }
        let lbl = gtk::Label::new(Some(heading));
        lbl.set_halign(gtk::Align::Start);
        lbl.add_css_class("muse-section-title");
        self.content_box.append(&lbl);

        let flow = gtk::FlowBox::new();
        flow.set_selection_mode(gtk::SelectionMode::None);
        flow.set_column_spacing(12);
        flow.set_row_spacing(12);
        flow.set_max_children_per_line(4);
        flow.set_min_children_per_line(2);

        let tracks_vec = tracks.to_vec();
        for (idx, track) in tracks.iter().enumerate() {
            let card = gtk::Button::new();
            card.add_css_class("muse-card");

            let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            let art = {
                let mut st = state.borrow_mut();
                create_artwork_widget(track.artwork_path.as_deref(), 56, &mut st.artwork_cache)
            };
            hbox.append(&art);

            let meta = gtk::Box::new(gtk::Orientation::Vertical, 2);
            meta.set_valign(gtk::Align::Center);
            meta.set_hexpand(true);

            let t_lbl = gtk::Label::new(Some(track.display_title()));
            t_lbl.set_halign(gtk::Align::Start);
            t_lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);
            t_lbl.add_css_class("muse-track-title");
            meta.append(&t_lbl);

            let a_lbl = gtk::Label::new(Some(track.display_artist()));
            a_lbl.set_halign(gtk::Align::Start);
            a_lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);
            a_lbl.add_css_class("muse-muted");
            meta.append(&a_lbl);

            hbox.append(&meta);
            card.set_child(Some(&hbox));

            let list = tracks_vec.clone();
            let cb = callbacks.clone();
            card.connect_clicked(move |_| (cb.play_tracks)(list.clone(), idx));
            flow.insert(&card, -1);
        }

        self.content_box.append(&flow);
    }
}

fn clear_box(b: &gtk::Box) {
    while let Some(child) = b.first_child() {
        b.remove(&child);
    }
}
