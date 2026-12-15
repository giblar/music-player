use gtk4 as gtk;
use gtk::gdk;
use gtk::prelude::*;
use std::collections::HashMap;
use std::path::Path;

/// Builds a square Neobrutalist album artwork widget (cached `gdk::Texture` or placeholder).
pub fn create_artwork_widget(
    artwork_path: Option<&str>,
    size: i32,
    cache: &mut HashMap<String, gdk::Texture>,
) -> gtk::Widget {
    if let Some(path_str) = artwork_path {
        let texture = if let Some(tex) = cache.get(path_str) {
            Some(tex.clone())
        } else if Path::new(path_str).is_file() {
            match gdk::Texture::from_filename(path_str) {
                Ok(tex) => {
                    cache.insert(path_str.to_string(), tex.clone());
                    Some(tex)
                }
                Err(_) => None,
            }
        } else {
            None
        };

        if let Some(tex) = texture {
            let picture = gtk::Picture::for_paintable(&tex);
            picture.set_size_request(size, size);
            picture.set_can_shrink(true);
            picture.set_content_fit(gtk::ContentFit::Cover);
            picture.add_css_class("muse-artwork-frame");
            return picture.upcast();
        }
    }

    let placeholder = gtk::Box::new(gtk::Orientation::Vertical, 0);
    placeholder.set_size_request(size, size);
    placeholder.set_halign(gtk::Align::Center);
    placeholder.set_valign(gtk::Align::Center);
    placeholder.add_css_class("muse-artwork-placeholder");

    let icon_size = if size >= 160 {
        48
    } else if size >= 80 {
        28
    } else {
        18
    };
    let icon = gtk::Image::from_icon_name("audio-x-generic-symbolic");
    icon.set_pixel_size(icon_size);
    icon.set_halign(gtk::Align::Center);
    icon.set_valign(gtk::Align::Center);
    icon.set_hexpand(true);
    icon.set_vexpand(true);
    placeholder.append(&icon);

    placeholder.upcast()
}
