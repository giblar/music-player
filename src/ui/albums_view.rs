use gtk4 as gtk;
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

use crate::ui::anim;
use crate::ui::artwork_widget::create_artwork_widget;
use crate::ui::state::{SharedState, UiCallbacks};

pub struct AlbumsView {
    pub root: gtk::Stack,
    grid_content: gtk::Box,
    detail_content: gtk::Box,
    selected_album: Rc<RefCell<Option<String>>>,
}

impl AlbumsView {
    pub fn new() -> Self {
        let grid_content = gtk::Box::new(gtk::Orientation::Vertical, 16);
        grid_content.set_margin_top(20);
        grid_content.set_margin_bottom(24);
        grid_content.set_margin_start(24);
        grid_content.set_margin_end(24);

        let grid_scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .hexpand(true)
            .child(&grid_content)
            .build();

        let detail_content = gtk::Box::new(gtk::Orientation::Vertical, 16);
        detail_content.set_margin_top(20);
        detail_content.set_margin_bottom(24);
        detail_content.set_margin_start(24);
        detail_content.set_margin_end(24);

        let detail_scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .hexpand(true)
            .child(&detail_content)
            .build();

        let root = gtk::Stack::new();
        root.set_transition_duration(210);
        root.set_transition_type(gtk::StackTransitionType::SlideLeftRight);
        root.set_vexpand(true);
        root.set_hexpand(true);
        root.add_named(&grid_scroll, Some("grid"));
        root.add_named(&detail_scroll, Some("detail"));
        root.set_visible_child_name("grid");

        Self {
            root,
            grid_content,
            detail_content,
            selected_album: Rc::new(RefCell::new(None)),
        }
    }

    pub fn refresh(&self, state: &SharedState, callbacks: &UiCallbacks) {
        let selected = self.selected_album.borrow().clone();
        if let Some(album_name) = selected {
            self.render_album_detail(&album_name, state, callbacks);
            self.root
                .set_transition_type(gtk::StackTransitionType::SlideLeft);
            self.root.set_visible_child_name("detail");
            return;
        }

        self.render_album_grid(state, callbacks);
        self.root
            .set_transition_type(gtk::StackTransitionType::SlideRight);
        self.root.set_visible_child_name("grid");
    }

    fn render_album_grid(&self, state: &SharedState, callbacks: &UiCallbacks) {
        while let Some(child) = self.grid_content.first_child() {
            self.grid_content.remove(&child);
        }

        let title = gtk::Label::new(Some("ALBUMS"));
        title.set_halign(gtk::Align::Start);
        title.add_css_class("muse-page-title");
        self.grid_content.append(&title);

        let albums = state.borrow().db.list_albums().unwrap_or_default();
        if albums.is_empty() {
            let empty = gtk::Label::new(Some("No albums in your library yet."));
            empty.set_halign(gtk::Align::Start);
            empty.add_css_class("muse-muted");
            self.grid_content.append(&empty);
            return;
        }

        let flow = gtk::FlowBox::new();
        flow.set_selection_mode(gtk::SelectionMode::None);
        flow.set_column_spacing(16);
        flow.set_row_spacing(16);
        flow.set_max_children_per_line(5);
        flow.set_min_children_per_line(2);

        for alb in albums {
            let btn = gtk::Button::new();
            btn.add_css_class("muse-card");

            let card = gtk::Box::new(gtk::Orientation::Vertical, 8);
            card.set_size_request(156, -1);

            let art = {
                let mut st = state.borrow_mut();
                create_artwork_widget(alb.artwork_path.as_deref(), 136, &mut st.artwork_cache)
            };
            art.set_halign(gtk::Align::Center);
            card.append(&art);

            let name_lbl = gtk::Label::new(Some(&alb.album));
            name_lbl.set_halign(gtk::Align::Start);
            name_lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);
            name_lbl.set_max_width_chars(18);
            name_lbl.add_css_class("muse-track-title");
            card.append(&name_lbl);

            let sub = match alb.release_year {
                Some(y) => format!("{} • {} • {} tracks", alb.artist, y, alb.track_count),
                None => format!("{} • {} tracks", alb.artist, alb.track_count),
            };
            let sub_lbl = gtk::Label::new(Some(&sub));
            sub_lbl.set_halign(gtk::Align::Start);
            sub_lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);
            sub_lbl.set_max_width_chars(20);
            sub_lbl.add_css_class("muse-muted");
            card.append(&sub_lbl);

            btn.set_child(Some(&card));

            let alb_name = alb.album.clone();
            let sel = self.selected_album.clone();
            let cb = callbacks.clone();
            btn.connect_clicked(move |_| {
                *sel.borrow_mut() = Some(alb_name.clone());
                (cb.refresh_views)();
            });
            flow.insert(&btn, -1);
        }

        self.grid_content.append(&flow);
    }

    fn render_album_detail(
        &self,
        album_name: &str,
        state: &SharedState,
        callbacks: &UiCallbacks,
    ) {
        while let Some(child) = self.detail_content.first_child() {
            self.detail_content.remove(&child);
        }

        let tracks = state
            .borrow()
            .db
            .list_tracks_by_album(album_name)
            .unwrap_or_default();

        let top_bar = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let back_btn = gtk::Button::with_label("← All Albums");
        back_btn.add_css_class("muse-btn");
        {
            let sel = self.selected_album.clone();
            let cb = callbacks.clone();
            back_btn.connect_clicked(move |_| {
                *sel.borrow_mut() = None;
                (cb.refresh_views)();
            });
        }
        top_bar.append(&back_btn);

        let play_all = gtk::Button::with_label("▶ Play Album");
        play_all.add_css_class("muse-btn-primary");
        {
            let list = tracks.clone();
            let cb = callbacks.clone();
            play_all.connect_clicked(move |_| {
                if !list.is_empty() {
                    (cb.play_tracks)(list.clone(), 0);
                }
            });
        }
        top_bar.append(&play_all);
        self.detail_content.append(&top_bar);

        // Album Hero Card with stamp-in pop animation on open
        let hero = gtk::Box::new(gtk::Orientation::Horizontal, 16);
        hero.add_css_class("muse-card");
        let art_path = tracks.first().and_then(|t| t.artwork_path.as_deref());
        let art = {
            let mut st = state.borrow_mut();
            create_artwork_widget(art_path, 128, &mut st.artwork_cache)
        };
        anim::trigger_temp_class(&art, "muse-art-pop", 280);
        hero.append(&art);

        let meta = gtk::Box::new(gtk::Orientation::Vertical, 6);
        meta.set_valign(gtk::Align::Center);
        let title_lbl = gtk::Label::new(Some(album_name));
        title_lbl.set_halign(gtk::Align::Start);
        title_lbl.add_css_class("muse-page-title");
        meta.append(&title_lbl);

        let artist_name = tracks
            .first()
            .map(|t| t.display_artist())
            .unwrap_or("Unknown Artist");
        let sub_lbl = gtk::Label::new(Some(&format!("{} • {} tracks", artist_name, tracks.len())));
        sub_lbl.set_halign(gtk::Align::Start);
        sub_lbl.add_css_class("muse-muted");
        meta.append(&sub_lbl);
        hero.append(&meta);
        self.detail_content.append(&hero);

        for (idx, track) in tracks.iter().enumerate() {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            row.add_css_class("muse-track-row");
            if idx < 18 {
                row.add_css_class("muse-row-enter");
            }

            let num = track
                .track_number
                .map(|n| format!("{:02}", n))
                .unwrap_or_else(|| format!("{:02}", idx + 1));
            let num_lbl = gtk::Label::new(Some(&num));
            num_lbl.add_css_class("muse-muted");
            num_lbl.set_width_chars(3);
            row.append(&num_lbl);

            let play_btn = gtk::Button::new();
            play_btn.set_has_frame(false);
            play_btn.set_hexpand(true);
            let t_lbl = gtk::Label::new(Some(track.display_title()));
            t_lbl.set_halign(gtk::Align::Start);
            t_lbl.add_css_class("muse-track-title");
            play_btn.set_child(Some(&t_lbl));
            {
                let list = tracks.clone();
                let cb = callbacks.clone();
                play_btn.connect_clicked(move |_| (cb.play_tracks)(list.clone(), idx));
            }
            row.append(&play_btn);

            let dur_lbl = gtk::Label::new(Some(&track.formatted_duration()));
            dur_lbl.add_css_class("muse-muted");
            row.append(&dur_lbl);

            self.detail_content.append(&row);
        }
    }
}
