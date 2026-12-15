use gtk4 as gtk;
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

use crate::ui::state::{SharedState, UiCallbacks};

pub struct ArtistsView {
    pub root: gtk::Stack,
    list_content: gtk::Box,
    detail_content: gtk::Box,
    selected_artist: Rc<RefCell<Option<String>>>,
}

impl ArtistsView {
    pub fn new() -> Self {
        let list_content = gtk::Box::new(gtk::Orientation::Vertical, 14);
        list_content.set_margin_top(20);
        list_content.set_margin_bottom(24);
        list_content.set_margin_start(24);
        list_content.set_margin_end(24);

        let list_scroll = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .hexpand(true)
            .child(&list_content)
            .build();

        let detail_content = gtk::Box::new(gtk::Orientation::Vertical, 14);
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
        root.add_named(&list_scroll, Some("list"));
        root.add_named(&detail_scroll, Some("detail"));
        root.set_visible_child_name("list");

        Self {
            root,
            list_content,
            detail_content,
            selected_artist: Rc::new(RefCell::new(None)),
        }
    }

    pub fn refresh(&self, state: &SharedState, callbacks: &UiCallbacks) {
        if let Some(artist) = self.selected_artist.borrow().clone() {
            self.render_artist_detail(&artist, state, callbacks);
            self.root
                .set_transition_type(gtk::StackTransitionType::SlideLeft);
            self.root.set_visible_child_name("detail");
            return;
        }

        self.render_artist_list(state, callbacks);
        self.root
            .set_transition_type(gtk::StackTransitionType::SlideRight);
        self.root.set_visible_child_name("list");
    }

    fn render_artist_list(&self, state: &SharedState, callbacks: &UiCallbacks) {
        while let Some(child) = self.list_content.first_child() {
            self.list_content.remove(&child);
        }

        let title = gtk::Label::new(Some("ARTISTS"));
        title.set_halign(gtk::Align::Start);
        title.add_css_class("muse-page-title");
        self.list_content.append(&title);

        let artists = state.borrow().db.list_artists().unwrap_or_default();
        if artists.is_empty() {
            let empty = gtk::Label::new(Some("No artists in your library yet."));
            empty.set_halign(gtk::Align::Start);
            empty.add_css_class("muse-muted");
            self.list_content.append(&empty);
            return;
        }

        for art in artists {
            let btn = gtk::Button::new();
            btn.add_css_class("muse-track-row");

            let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
            let name = gtk::Label::new(Some(&art.artist));
            name.set_halign(gtk::Align::Start);
            name.set_hexpand(true);
            name.add_css_class("muse-track-title");
            row.append(&name);

            let meta = gtk::Label::new(Some(&format!(
                "{} albums • {} tracks",
                art.album_count, art.track_count
            )));
            meta.add_css_class("muse-muted");
            row.append(&meta);

            btn.set_child(Some(&row));

            let artist_name = art.artist.clone();
            let sel = self.selected_artist.clone();
            let cb = callbacks.clone();
            btn.connect_clicked(move |_| {
                *sel.borrow_mut() = Some(artist_name.clone());
                (cb.refresh_views)();
            });
            self.list_content.append(&btn);
        }
    }

    fn render_artist_detail(
        &self,
        artist_name: &str,
        state: &SharedState,
        callbacks: &UiCallbacks,
    ) {
        while let Some(child) = self.detail_content.first_child() {
            self.detail_content.remove(&child);
        }

        let tracks = state
            .borrow()
            .db
            .list_tracks_by_artist(artist_name)
            .unwrap_or_default();

        let top_bar = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let back_btn = gtk::Button::with_label("← All Artists");
        back_btn.add_css_class("muse-btn");
        {
            let sel = self.selected_artist.clone();
            let cb = callbacks.clone();
            back_btn.connect_clicked(move |_| {
                *sel.borrow_mut() = None;
                (cb.refresh_views)();
            });
        }
        top_bar.append(&back_btn);

        let play_all = gtk::Button::with_label("▶ Play All");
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

        let heading = gtk::Label::new(Some(artist_name));
        heading.set_halign(gtk::Align::Start);
        heading.add_css_class("muse-page-title");
        self.detail_content.append(&heading);

        for (idx, track) in tracks.iter().enumerate() {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            row.add_css_class("muse-track-row");
            if idx < 18 {
                row.add_css_class("muse-row-enter");
            }

            let play_btn = gtk::Button::new();
            play_btn.set_has_frame(false);
            play_btn.set_hexpand(true);

            let info = gtk::Box::new(gtk::Orientation::Vertical, 2);
            let t_lbl = gtk::Label::new(Some(track.display_title()));
            t_lbl.set_halign(gtk::Align::Start);
            t_lbl.add_css_class("muse-track-title");
            info.append(&t_lbl);

            let alb_lbl = gtk::Label::new(Some(track.display_album()));
            alb_lbl.set_halign(gtk::Align::Start);
            alb_lbl.add_css_class("muse-muted");
            info.append(&alb_lbl);

            play_btn.set_child(Some(&info));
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
