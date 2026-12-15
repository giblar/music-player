mod audio;
mod db;
mod library;
mod lyrics;
mod metadata;
mod models;
mod paths;
mod ui;

use libadwaita as adw;
use libadwaita::prelude::*;

const APP_ID: &str = "io.github.muse.MusicPlayer";

fn main() {
    let app = adw::Application::builder().application_id(APP_ID).build();

    app.connect_activate(|app| {
        ui::build_ui(app);
    });

    app.run();
}
